//! Only the built-in, page-aligned diagnostic is eligible for execution.
//! The monitor and user task run synchronously on the bootstrap CPU.
use super::{decimal, exceptions, halt, serial};
use core::{
    arch::{asm, global_asm},
    cell::UnsafeCell,
    ptr,
    sync::atomic::{AtomicPtr, AtomicU64, Ordering},
};
use linwin_executive::{
    channel::{Channel, Endpoint},
    frames::Frames,
    idt_gate,
    stack_map::PROBE,
    user_task::{copy_reply, copy_write, Pages, CODE, MAX_WRITE, SIZE, SLOT, STACK, TOP},
    wx::Text,
    Error,
};

static ACTIVE: AtomicPtr<Run> = AtomicPtr::new(ptr::null_mut());
static RETURN_SP: AtomicU64 = AtomicU64::new(0);
static RETURN_ROOT: AtomicU64 = AtomicU64::new(0);

#[repr(C, align(16))]
struct Legacy {
    _image: [u8; 512],
}
static CLEAN: Legacy = {
    let mut fx = [0; 512];
    fx[0] = 0x7f;
    fx[1] = 3;
    fx[24] = 0x80;
    fx[25] = 0x1f;
    Legacy { _image: fx }
};

// Win64 supplies root, user PC, stack top and the R9 endpoint token. Retain the exact
// kernel continuation and FP state outside all user-accessible mappings.
// On exit or a user exception only the kernel stack and root are resumed.
global_asm!(r#"
    .text
    .globl lw_enter_user
lw_enter_user:
    pushfq
    cli
    push rbx
    push rbp
    push rsi
    push rdi
    push r12
    push r13
    push r14
    push r15
    sub rsp, 512
    fxsave64 [rsp]
    mov [rip + {saved_sp}], rsp
    mov rax, cr3
    mov [rip + {saved_root}], rax
    mov cr3, rcx
    fxrstor64 [rip + {clean}]
    mov ax, 0x33
    mov ds, ax
    mov es, ax
    push 0x33
    push r8
    push 0x202
    push 0x2b
    push rdx
    xor eax, eax
    xor ebx, ebx
    xor ecx, ecx
    xor edx, edx
    xor esi, esi
    xor edi, edi
    xor ebp, ebp
    xor r8d, r8d
    # R9 carries a restricted endpoint or zero.
    xor r10d, r10d
    xor r11d, r11d
    xor r12d, r12d
    xor r13d, r13d
    xor r14d, r14d
    xor r15d, r15d
    iretq

    .globl lw_leave_user
lw_leave_user:
    cli
    cld
    mov rax, [rip + {saved_root}]
    mov cr3, rax
    mov rsp, [rip + {saved_sp}]
    mov ax, 16
    mov ss, ax
    mov ds, ax
    mov es, ax
    fxrstor64 [rsp]
    add rsp, 512
    pop r15
    pop r14
    pop r13
    pop r12
    pop rdi
    pop rsi
    pop rbp
    pop rbx
    popfq
    ret

    .globl lw_user_gate
lw_user_gate:
    push r15
    push r14
    push r13
    push r12
    push r11
    push r10
    push r9
    push r8
    push rdi
    push rsi
    push rbp
    push rbx
    push rdx
    push rcx
    push rax
    cld
    mov rcx, rsp
    sub rsp, 512
    fxsave64 [rsp]
    sub rsp, 32
    call {syscall}
    add rsp, 32
    fxrstor64 [rsp]
    add rsp, 512
    mov [rsp], rax
    pop rax
    pop rcx
    pop rdx
    pop rbx
    pop rbp
    pop rsi
    pop rdi
    pop r8
    pop r9
    pop r10
    pop r11
    pop r12
    pop r13
    pop r14
    pop r15
    iretq

    .p2align 12, 0xcc
    .globl lw_user_page
lw_user_page:
    mov rax, 0x33676e6952
    mov [rsp - 16], rax
    mov eax, 1
    lea rcx, [rsp - 16]
    mov edx, 5
    int 0x80
    cmp rax, 5
    jne 8f
    mov eax, 1
    xor ecx, ecx
    mov edx, 1
    int 0x80
    cmp rax, -1
    jne 8f
    mov eax, 1
    lea rcx, [rsp - 1]
    mov edx, 2
    int 0x80
    cmp rax, -1
    jne 8f
    mov eax, 1
    mov rcx, -2
    mov edx, 4
    int 0x80
    cmp rax, -1
    jne 8f
    mov eax, 2
    mov ecx, 7
    int 0x80
8:
    ud2
    .globl lw_user_guard
lw_user_guard:
    mov rax, [rsp - 4104]
    ud2
    .globl lw_user_protected
lw_user_protected:
    mov rax, {probe}
    mov rax, [rax]
    ud2
    .globl lw_user_send
lw_user_send:
    mov r8, r9
    lea rcx, [rsp - 16]
    mov edx, 4
    mov dword ptr [rcx], 0x474e4950
    mov eax, 4
    int 0x80
    cmp rax, -1
    jne 9f
    mov eax, 3
    int 0x80
    cmp rax, 4
    jne 9f
    mov byte ptr [rcx + 1], 0x4f
    mov eax, 3
    int 0x80
    cmp rax, 4
    jne 9f
    mov eax, 3
    int 0x80
    cmp rax, -2
    jne 9f
    mov eax, 2
    xor ecx, ecx
    int 0x80
9:
    ud2

    .globl lw_user_receive
lw_user_receive:
    mov r8, r9
    mov rbx, 0x800000004
    lea rcx, [rsp - 16]
    mov edx, 4
    mov eax, 3
    int 0x80
    cmp rax, -1
    jne 9f
    lea rcx, [rsp - 1]
    mov eax, 4
    int 0x80
    cmp rax, -1
    jne 9f
    lea rcx, [rsp - 16]
    mov eax, 4
    int 0x80
    cmp rax, rbx
    jne 9f
    cmp dword ptr [rcx], 0x474e4950
    jne 9f
    add rcx, 4
    mov eax, 4
    int 0x80
    cmp rax, rbx
    jne 9f
    cmp dword ptr [rcx], 0x474e4f50
    jne 9f
    mov eax, 4
    int 0x80
    cmp rax, -3
    jne 9f
    lea rcx, [rsp - 16]
    mov edx, 8
    mov eax, 1
    int 0x80
    cmp rax, 8
    jne 9f
    mov eax, 2
    xor ecx, ecx
    int 0x80
9:
    ud2
    .p2align 12, 0xcc
    .globl lw_user_end
lw_user_end:
    ud2
"#,saved_sp=sym RETURN_SP, saved_root=sym RETURN_ROOT, clean=sym CLEAN,
    syscall=sym syscall,probe=const PROBE);

extern "efiapi" {
    fn lw_enter_user(root: u64, pc: u64, sp: u64, endpoint: u64);
    fn lw_leave_user() -> !;
    fn lw_user_gate();
    fn lw_user_page();
    fn lw_user_guard();
    fn lw_user_protected();
    fn lw_user_send();
    fn lw_user_receive();
    fn lw_user_end();
}

#[repr(C)]
struct Call {
    number: u64,
    arg: u64,
    len: u64,
    saved: [u64; 4],
    endpoint: u64,
    other: [u64; 7],
    rip: u64,
    cs: u64,
    flags: u64,
    rsp: u64,
    ss: u64,
}
const _: () = assert!(core::mem::size_of::<Call>() == 160);

#[derive(Clone, Copy, PartialEq, Eq)]
enum End {
    Running,
    Exit(u64),
    Fault(u64, u64, u64),
}
struct Run {
    pid: u32,
    channel: *mut Channel<2>,
    root: u64,
    data: u64,
    out: [u8; MAX_WRITE],
    written: usize,
    rejected: u64,
    end: End,
}

fn stop() -> ! {
    serial(b"ERROR user task contract\n");
    halt()
}

fn root() -> u64 {
    let cr3: u64;
    // SAFETY: supervisor code on the bootstrap CPU.
    unsafe { asm!("mov {}, cr3",out(reg) cr3,options(nostack,preserves_flags)) }
    cr3
}

fn active() -> *mut Run {
    let run = ACTIVE.load(Ordering::Acquire);
    // SAFETY: the single user invocation keeps the UnsafeCell live until
    // the kernel continuation returns. Entry gates clear IF before dispatch.
    if run.is_null() || unsafe { (*run).root } != root() {
        stop();
    }
    run
}

extern "efiapi" fn syscall(frame: &Call) -> u64 {
    if frame.cs != 0x2b || frame.ss != 0x33 || !(CODE..CODE + 4096).contains(&frame.rip) {
        stop();
    }
    let p = active();
    // SAFETY: the task is stopped, with only this dispatcher accessing the
    // run and its pinned stack page through the supervisor identity address.
    unsafe {
        match frame.number {
            1 => {
                let run = &mut *p;
                let data = &*(run.data as *const [u8; 4096]);
                if let Ok(n) = copy_write(data, frame.arg, frame.len, &mut run.out) {
                    run.written = n;
                    n as u64
                } else {
                    run.rejected += 1;
                    u64::MAX
                }
            }
            2 => {
                (*p).end = End::Exit(frame.arg);
                lw_leave_user()
            }
            3 | 4 => {
                let run = &mut *p;
                // The caller supplies only the token. Identity comes from
                // the active kernel record and cannot be set by the task.
                let Some(channel) = run.channel.as_mut() else {
                    return u64::MAX;
                };
                let key = Endpoint::from_raw(frame.endpoint);
                let page = &mut *(run.data as *mut [u8; 4096]);
                let result = if frame.number == 3 {
                    let mut data = [0; MAX_WRITE];
                    copy_write(page, frame.arg, frame.len, &mut data).and_then(|n| {
                        channel.send(run.pid, key, &data[..n])?;
                        Ok(n as u64)
                    })
                } else {
                    channel
                        .receive(run.pid, key, |payload| {
                            copy_reply(page, frame.arg, frame.len, payload)
                        })
                        .map(|(from, n)| (u64::from(from) << 32) | n as u64)
                };
                match result {
                    Ok(value) => value,
                    Err(Error::Full) => u64::MAX - 1,
                    Err(Error::Empty) => u64::MAX - 2,
                    Err(_) => u64::MAX,
                }
            }
            _ => u64::MAX,
        }
    }
}

pub fn fault(vector: u64, error: u64, address: u64) -> ! {
    let p = active();
    // SAFETY: reached only from a CPL3 exception with the user's private
    // root still active. Do not retry the instruction or return to its stack.
    unsafe {
        (*p).end = End::Fault(vector, error, address);
        lw_leave_user()
    }
}

pub fn gate() -> [u8; 16] {
    idt_gate::interrupt(lw_user_gate as usize as u64, 8, 0, true).unwrap()
}

/// # Safety
/// Caller owns all five reserved frames. The original root is a private,
/// identity-mapped kernel PML4. The selected low canonical slot is empty.
unsafe fn prepare(pages: &Pages, kernel: u64) {
    // SAFETY: every table is private, aligned and inactive. No user bit
    // is added to any inherited supervisor entry. Set it only along the new
    // path, where leaf permissions enforce RX and RW/NX respectively.
    unsafe {
        for i in 0..SIZE {
            ptr::write_bytes(pages.frame(i) as *mut u8, 0, 4096);
        }
        let dst = pages.frame(0) as *mut u64;
        for i in 0..512 {
            let item = ptr::read_volatile((kernel as *const u64).add(i));
            if item & 5 == 5 {
                stop();
            }
            ptr::write_volatile(dst.add(i), item);
        }
        for i in 0..3 {
            let parent = pages.frame(i) as *mut u64;
            ptr::write_volatile(
                parent.add(if i == 0 { SLOT } else { 0 }),
                pages.frame(i + 1) | 7,
            );
        }
        let pt = pages.frame(3) as *mut u64;
        for slot in [1, 3] {
            ptr::write_volatile(pt.add(slot), pages.leaf(slot).unwrap());
        }
    }
}

fn one(
    pool: &mut Frames<'_, 256>,
    text: Text,
    entry: u64,
    task: u32,
    endpoint: Option<(&mut Channel<2>, Endpoint)>,
) -> Run {
    let (channel, token) = match endpoint {
        Some((q, cap)) => (q as *mut Channel<2>, cap.raw()),
        None => (ptr::null_mut(), 0),
    };
    let code = lw_user_page as usize as u64;
    let kernel = root();
    if lw_user_end as usize as u64 != code + 4096 || !(code..code + 4096).contains(&entry) {
        stop();
    }
    // SAFETY: the active root is a 4 KiB identity-mapped PML4, with PCID off.
    let slot = unsafe { ptr::read_volatile((kernel as *const u64).add(SLOT)) };
    let pages = Pages::reserve(pool, slot, text, code).unwrap_or_else(|_| stop());
    let state = UnsafeCell::new(Run {
        pid: task,
        channel,
        root: pages.frame(0),
        data: pages.frame(4),
        out: [0; MAX_WRITE],
        written: 0,
        rejected: 0,
        end: End::Running,
    });
    // SAFETY: frames remain pinned across the transition. User execution
    // can return only through the saved supervisor continuation. Neither
    // the monitor nor any other task accesses state while the task runs.
    unsafe {
        prepare(&pages, kernel);
        exceptions::select_task(u64::from(task));
        ACTIVE.store(state.get(), Ordering::Release);
        lw_enter_user(pages.frame(0), CODE + (entry - code), TOP, token);
        ACTIVE.store(ptr::null_mut(), Ordering::Release);
        exceptions::select_task(1);
        if root() != kernel {
            stop();
        }
        for i in 0..SIZE {
            ptr::write_bytes(pages.frame(i) as *mut u8, 0, 4096);
        }
    }
    pages.release(pool).unwrap_or_else(|_| stop());
    let mut result = state.into_inner();
    result.channel = ptr::null_mut();
    result
}

fn supported(pool: &Frames<'_, 256>) -> bool {
    let (cr0, cr4): (u64, u64);
    // SAFETY: supervisor mode, require the same FP support as the IRQ test.
    unsafe {
        asm!("mov {}, cr0","mov {}, cr4",out(reg) cr0,out(reg) cr4,options(nostack,preserves_flags))
    }
    if cr0 & 12 != 0 || cr4 & (1 << 9) == 0 || pool.available() < SIZE {
        serial(b"ERROR insufficient user task resources\n");
        return false;
    }
    true
}

pub fn exercise(pool: &mut Frames<'_, 256>, text: Text) {
    if !supported(pool) {
        return;
    }
    let before = pool.available();
    let good = lw_user_page as usize as u64;
    let a = one(pool, text, good, 4, None);
    let b = one(pool, text, lw_user_guard as usize as u64, 5, None);
    let c = one(pool, text, lw_user_protected as usize as u64, 6, None);
    let d = one(pool, text, good, 7, None);
    for run in [&a, &d] {
        if run.end != End::Exit(7)
            || run.written != 5
            || &run.out[..5] != b"Ring3"
            || run.rejected != 3
        {
            stop();
        }
    }
    if b.end != End::Fault(14, 4, STACK - 8)
        || c.end != End::Fault(14, 5, PROBE)
        || before != pool.available()
    {
        stop();
    }
    serial(b"User CPL3 write=");
    serial(&a.out[..a.written]);
    serial(b" rejected=");
    decimal(a.rejected);
    serial(b" exit=7 fault=14/4 protected=14/5 resumed=");
    serial(&d.out[..d.written]);
    serial(b" free=");
    decimal(before as u64);
    serial(b"/");
    decimal(pool.available() as u64);
    serial(b"\n");
}

pub fn messages(pool: &mut Frames<'_, 256>, text: Text, queue: &mut Channel<2>) {
    if !supported(pool) {
        return;
    }
    let before = pool.available();
    let mut prior = None;
    let mut report = [0; 8];
    let mut cycles = 0;
    for _ in 0..16 {
        let (tx, rx) = queue.bind(8, 9).unwrap_or_else(|_| stop());
        if let Some((a, b)) = prior {
            if queue.send(8, a, b"stale") != Err(Error::Invalid)
                || queue.receive(9, b, |_| Err(Error::Denied)) != Err(Error::Invalid)
            {
                stop();
            }
        }
        let sender = one(
            pool,
            text,
            lw_user_send as usize as u64,
            8,
            Some((queue, tx)),
        );
        queue.finish_sender(8).unwrap_or_else(|_| stop());
        if sender.end != End::Exit(0) || queue.send(8, tx, b"late") != Err(Error::Invalid) {
            stop();
        }
        let receiver = one(
            pool,
            text,
            lw_user_receive as usize as u64,
            9,
            Some((queue, rx)),
        );
        queue.close().unwrap_or_else(|_| stop());
        if receiver.end != End::Exit(0)
            || receiver.written != 8
            || &receiver.out[..8] != b"PINGPONG"
            || !queue.idle()
            || pool.available() != before
        {
            stop();
        }
        report.copy_from_slice(&receiver.out[..8]);
        prior = Some((tx, rx));
        cycles += 1;
    }
    serial(b"IPC CPL3 cycles=");
    decimal(cycles);
    serial(b" sender=8 receiver=9 data=");
    serial(&report);
    serial(b" free=");
    decimal(before as u64);
    serial(b"/");
    decimal(pool.available() as u64);
    serial(b"\n");
}
