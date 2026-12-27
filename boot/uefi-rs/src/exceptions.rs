//! Terminal processor exceptions on the bootstrap CPU. IRQ0 is handled separately.
use super::{decimal, halt, serial};
use core::{
    arch::{asm, global_asm},
    mem::size_of,
    ptr,
    sync::atomic::{AtomicU64, Ordering},
};
use linwin_executive::{
    exception_vector,
    frames::Frames,
    gdt, idt_gate,
    stack_map::{BASE, BOTTOM, IST1_TOP, IST2_TOP, IST_BYTES, PROBE, TOP},
    tss_descriptor,
};

static CURRENT: AtomicU64 = AtomicU64::new(0);
static ALIAS_LOW: AtomicU64 = AtomicU64::new(0);
static ARMED: AtomicU64 = AtomicU64::new(0);

pub fn select_task(id: u64) {
    CURRENT.store(id, Ordering::Relaxed);
}

// Reuse the executive's list of vectors with hardware-supplied error codes.
const fn error_mask() -> u32 {
    let mut mask = 0;
    let mut v = 0;
    while v < 32 {
        if exception_vector::error_code(v) {
            mask |= 1 << v;
        }
        v += 1;
    }
    mask
}

// Each entry fits one 16-byte slot. Supply a synthetic zero when the processor
// does not push an error. All gates switch stacks, including CPL0 -> CPL0.
// The Rust continuation uses Win64 register arguments and 32 bytes of home space.
global_asm!(
    r#"
    .text
    .p2align 4
    .globl lw_vectors
lw_vectors:
    .irp v,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31
    .if (({mask} >> \v) & 1) == 0
        push 0
    .endif
        push \v
        jmp lw_trap
        .p2align 4
    .endr
    .globl lw_trap
lw_trap:
    push rax
    push rbx
    push rcx
    push rdx
    push rbp
    push rsi
    push rdi
    push r8
    push r9
    push r10
    push r11
    push r12
    push r13
    push r14
    push r15
    cld
    mov rcx, rsp
    mov rdx, cr2
    and rsp, -16
    sub rsp, 32
    call {report}
    ud2
    .globl lw_guard_read
lw_guard_read:
    mov rax, [rcx]
    ud2
    .globl lw_invalid_opcode
lw_invalid_opcode:
    ud2
    .globl lw_probe_write
lw_probe_write:
    mov al, [rcx]
    .globl lw_write_site
lw_write_site:
    mov [rcx], al
    ud2
    .globl lw_probe_execute
lw_probe_execute:
    jmp rcx
"#,
    mask = const error_mask(),
    report = sym report,
);

extern "efiapi" {
    fn lw_vectors();
    fn lw_trap();
    fn lw_guard_read(address: u64) -> !;
    fn lw_invalid_opcode() -> !;
    fn lw_probe_write(address: u64) -> !;
    fn lw_write_site();
    fn lw_probe_execute(address: u64) -> !;
}

#[repr(C)]
struct Saved {
    // r15..r8, rdi, rsi, rbp, rdx, rcx, rbx, rax in ascending memory order.
    registers: [u64; 15],
    vector: u64,
    error: u64,
    rip: u64,
    cs: u64,
    flags: u64,
    rsp: u64,
    ss: u64,
}

const _: () = assert!(size_of::<Saved>() == 22 * 8);

extern "efiapi" fn report(frame: &Saved, cr2: u64) -> ! {
    if frame.cs & 3 == 3 {
        super::user::fault(frame.vector, frame.error, cr2);
    }
    let at = frame as *const Saved as u64;
    let on_ist = at >= IST1_TOP - IST_BYTES && at <= IST1_TOP - size_of::<Saved>() as u64;
    let guard = frame.vector == 14
        && frame.rip == lw_guard_read as usize as u64
        && cr2 == BASE
        && frame.registers[12] == BASE;
    let opcode = frame.vector == 6 && frame.rip == lw_invalid_opcode as usize as u64;
    let armed = ARMED.load(Ordering::Relaxed);
    // Present page + supervisor write, or present page + instruction fetch.
    // The address, fault site and saved first argument must all agree.
    let protected = frame.vector == 14
        && frame.rip == cr2
        && cr2 == armed
        && frame.registers[12] == armed
        && armed != 0
        && ((frame.error == 3 && armed == lw_write_site as usize as u64)
            || (frame.error == 17
                && (armed == PROBE || armed == ALIAS_LOW.load(Ordering::Relaxed))));
    if on_ist
        && frame.cs == 8
        && (BOTTOM..TOP).contains(&frame.rsp)
        && ((armed == 0 && frame.error == 0 && (guard || opcode)) || protected)
    {
        serial(b"Probe fault");
    } else {
        serial(b"ERROR exception");
    }
    serial(b" vector=");
    decimal(frame.vector);
    serial(b" code=");
    decimal(frame.error);
    serial(b" task=");
    decimal(CURRENT.load(Ordering::Relaxed));
    serial(b" rip=");
    decimal(frame.rip);
    serial(b" cr2=");
    decimal(cr2);
    serial(b" rsp=");
    decimal(frame.rsp);
    serial(b" ist=");
    decimal(at);
    serial(b" flags=");
    decimal(frame.flags);
    serial(b"\n");
    halt()
}

pub fn probe_guard() -> ! {
    // SAFETY: invoked only after installing the gates. The guard must be
    // absent. A successful read would reach a different, unexpected UD2.
    unsafe { lw_guard_read(BASE) }
}

pub fn probe_opcode() -> ! {
    // SAFETY: the invalid opcode handler is live and cannot return.
    unsafe { lw_invalid_opcode() }
}

/// # Safety
/// Both addresses name one reserved RAM frame. There must be no live Rust
/// references to that page and no other CPU touching it.
pub unsafe fn verify_alias(low: u64) {
    if low < 0x100000 || low >= 1 << 47 || low & 4095 != 0 {
        stop();
    }
    let identity = low as *mut u16;
    let high = PROBE as *mut u16;
    // SAFETY: check both directions without borrowing aliased memory. Leave
    // UD2 in the data frame so a missed NX fault yields a rejected vector.
    unsafe {
        ptr::write_volatile(identity, 0x51ad);
        if ptr::read_volatile(high) != 0x51ad {
            stop();
        }
        ptr::write_volatile(high, 0x0b0f);
        if ptr::read_volatile(identity) != 0x0b0f {
            stop();
        }
    }
    ALIAS_LOW.store(low, Ordering::Relaxed);
}

pub fn targets() {
    serial(b"Protection targets: write=");
    decimal(lw_write_site as usize as u64);
    serial(b" high=");
    decimal(PROBE);
    serial(b" low=");
    decimal(ALIAS_LOW.load(Ordering::Relaxed));
    serial(b"\n");
}

pub fn probe_write() -> ! {
    let code = lw_write_site as usize as u64;
    ARMED.store(code, Ordering::SeqCst);
    // SAFETY: the target is exactly the write instruction. Attempt to store
    // the same byte. If the CPU allows the store, UD2 fails the probe.
    unsafe { lw_probe_write(code) }
}

pub fn probe_execute(high: bool) -> ! {
    let target = if high {
        PROBE
    } else {
        ALIAS_LOW.load(Ordering::Relaxed)
    };
    if target == 0 {
        stop();
    }
    ARMED.store(target, Ordering::SeqCst);
    // SAFETY: the only two targets are the verified aliases of a dedicated
    // page containing UD2. Neither the expected fault nor the fallback returns.
    unsafe { lw_probe_execute(target) }
}

#[repr(C, packed)]
struct TablePointer {
    limit: u16,
    base: u64,
}

fn stop() -> ! {
    serial(b"ERROR exception table setup\n");
    halt()
}

/// # Safety
/// Run once on the bootstrap CPU with interrupts disabled, the guarded IST
/// mappings live and the low identity mapping of pool RAM still intact.
pub unsafe fn install(pool: &mut Frames<'_, 256>) {
    let frame = pool.allocate().unwrap_or_else(|_| stop());
    if frame == 0 || frame >= 1 << 47 {
        stop();
    }
    // A single reserved page holds the 7 descriptors, the 104-byte TSS and
    // 129 IDT slots. The hardware sets the busy bit in the GDT.
    let gdt_base = frame;
    let tss = frame + 64;
    let idt = frame + 256;
    let [low, high] = tss_descriptor::encode(tss, 103).unwrap_or_else(|_| stop());
    let descriptors = [
        0,
        gdt::code64(false),
        gdt::data(false),
        low,
        high,
        gdt::code64(true),
        gdt::data(true),
    ];
    let entries = lw_vectors as usize as u64;
    if lw_trap as usize as u64 != entries + 32 * 16 {
        stop();
    }
    // SAFETY: frame is exclusive, aligned, and never returned to the pool.
    // The packed x64 TSS contains unaligned 64-bit stack pointers.
    unsafe {
        ptr::write_bytes(frame as *mut u8, 0, 4096);
        ptr::copy_nonoverlapping(
            descriptors.as_ptr(),
            gdt_base as *mut u64,
            descriptors.len(),
        );
        // The monitor's active stack must never be reused as RSP0. The
        // preemption exercise and this user transition are mutually exclusive.
        ptr::write_unaligned(
            (tss + 4) as *mut u64,
            linwin_executive::stack_map::TASK_TOP[0],
        );
        ptr::write_unaligned((tss + 36) as *mut u64, IST1_TOP);
        ptr::write_unaligned((tss + 44) as *mut u64, IST2_TOP);
        ptr::write_unaligned((tss + 102) as *mut u16, 104);
        for v in 0..32 {
            let ist = if v == 8 { 2 } else { 1 };
            let gate =
                idt_gate::interrupt(entries + v * 16, 8, ist, false).unwrap_or_else(|_| stop());
            ptr::write((idt + v * 16) as *mut [u8; 16], gate);
        }
        super::clock::gates(idt);
        ptr::write((idt + 0x80 * 16) as *mut [u8; 16], super::user::gate());
    }
    let gdtr = TablePointer {
        limit: 55,
        base: gdt_base,
    };
    let idtr = TablePointer {
        limit: 129 * 16 - 1,
        base: idt,
    };
    let cs: u16;
    let tr: u16;
    // SAFETY: LGDT/LIDT copy their operands. The far return balances the
    // two pushes and refreshes CS before reloading data segments and TR.
    unsafe {
        asm!(
            "cli", "lgdt [{gd}]",
            "push 8", "lea rax, [rip + 2f]", "push rax", "retfq", "2:",
            "mov ax, 16", "mov ss, ax", "mov ds, ax", "mov es, ax",
            "mov ax, 24", "ltr ax", "lidt [{id}]",
            "mov {cs:x}, cs", "str {tr:x}",
            gd = in(reg) &gdtr, id = in(reg) &idtr,
            out("rax") _, cs = lateout(reg) cs, tr = lateout(reg) tr
        );
    }
    if cs != 8 || tr != 24 {
        stop();
    }
    serial(b"INFO GDT TSS and exception gates active\n");
}
