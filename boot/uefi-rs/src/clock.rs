//! Bootstrap clock for PC-compatible guests with the dual 8259 and PIT.
//! Only IRQ0 is unmasked. Inactive IRQs take the register-only fast path.
use super::{decimal, serial};
use core::{
    arch::{asm, global_asm},
    ptr,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
use linwin_executive::{
    deadline_ticks::{wait_for, Outcome},
    idt_gate, pit_divisor,
};

static TICKS: AtomicU64 = AtomicU64::new(0);
static ONLINE: AtomicBool = AtomicBool::new(false);
const LIMIT: usize = 2_000_000;

global_asm!(r#"
    .text
    .globl lw_irq0
lw_irq0:
    push rax
    mov al, 0x0b
    out 0x20, al
    in al, 0x20
    test al, 1
    jz 2f
    lock inc qword ptr [rip + {ticks}]
    mov al, 0x20
    out 0x20, al
    cmp qword ptr [rip + {active}], 0
    je 2f
    pop rax
    jmp lw_interrupt_switch
2:
    pop rax
    iretq

    .globl lw_spurious7
lw_spurious7:
    iretq

    .globl lw_spurious15
lw_spurious15:
    push rax
    mov al, 0x20
    out 0x20, al
    pop rax
    iretq
"#,ticks=sym TICKS,active=sym super::preempt::ACTIVE);

extern "efiapi" {
    fn lw_irq0();
    fn lw_spurious7();
    fn lw_spurious15();
}

/// # Safety
/// The caller owns a zeroed IDT with at least 48 slots. IF is clear.
pub unsafe fn gates(idt: u64) {
    // IRQ7 on the master needs no EOI when spurious. For a phantom IRQ15
    // acknowledge only the cascade on the master. Both lines stay masked.
    for (vector, handler) in [
        (32, lw_irq0 as usize),
        (39, lw_spurious7 as usize),
        (47, lw_spurious15 as usize),
    ] {
        let gate = idt_gate::interrupt(handler as u64, 8, 0, false).unwrap();
        // SAFETY: all three indices fit the supplied private IDT.
        unsafe { ptr::write((idt + vector * 16) as *mut [u8; 16], gate) }
    }
}

pub(super) fn online() -> bool {
    ONLINE.load(Ordering::Acquire)
}

pub(super) fn now() -> u64 {
    TICKS.load(Ordering::Acquire)
}

unsafe fn out(port: u16, byte: u8) {
    // SAFETY: only called for PC timer and interrupt controller ports by init.
    unsafe { asm!("out dx, al",in("dx") port,in("al") byte,options(nostack,preserves_flags)) }
}

/// # Safety
/// Called once on the BSP after firmware exit with the exception table and
/// IRQ gates active. This monitor takes exclusive ownership of the PC PIC/PIT.
pub unsafe fn init() {
    // SAFETY: the legacy controllers are programmed with IF clear. Map
    // master and slave away from CPU exceptions. Keep all other IRQs masked.
    unsafe {
        asm!("cli", options(nostack));
        for (port, byte) in [
            (0x21, 0xff),
            (0xa1, 0xff),
            (0x20, 0x11),
            (0xa0, 0x11),
            (0x21, 0x20),
            (0xa1, 0x28),
            (0x21, 4),
            (0xa1, 2),
            (0x21, 1),
            (0xa1, 1),
            (0x21, 0xff),
            (0xa1, 0xff),
        ] {
            out(port, byte);
            out(0x80, 0);
        }
        rate(100);
        out(0x21, 0xfe);
        asm!("sti", "nop", options(nostack));
    }
    let proof = wait_for(3, LIMIT, now, || false).unwrap();
    if proof.outcome != Outcome::TimedOut {
        // SAFETY: no IRQ source is needed for polled serial operation.
        unsafe {
            asm!("cli", options(nostack));
            out(0x21, 0xff);
        }
        serial(b"WARN PIT interrupt clock unavailable\n");
        return;
    }
    ONLINE.store(true, Ordering::Release);
    serial(b"INFO PIT IRQ0 active at 100 Hz\n");
}

/// # Safety
/// Caller owns PIT channel zero and has disabled interrupts on the only CPU.
pub(super) unsafe fn rate(hz: u32) {
    let count = pit_divisor::divisor(hz).unwrap();
    // SAFETY: program the mode and both bytes as one masked transaction.
    unsafe {
        out(0x43, 0x34);
        out(0x40, count as u8);
        out(0x40, (count >> 8) as u8);
    }
}

pub fn sample(receive: bool) {
    if !ONLINE.load(Ordering::Acquire) {
        serial(b"Clock offline\n");
        return;
    }
    let bit = if receive { 1 } else { 0x20 };
    // Reading the line status does not consume any input queued by the user.
    let wait = wait_for(3, LIMIT, now, || {
        let status: u8;
        // SAFETY: serial_init already established the COM1 base at 0x3f8.
        unsafe {
            asm!("in al, dx",in("dx") 0x3fdu16,out("al") status,options(nostack,preserves_flags))
        }
        status != 0xff && status & bit != 0
    })
    .unwrap();
    serial(if receive {
        b"UART RX start="
    } else {
        b"UART TX start="
    });
    decimal(wait.start);
    serial(b" end=");
    decimal(wait.end);
    serial(match wait.outcome {
        Outcome::Ready => b" ready\n",
        Outcome::TimedOut => b" timeout\n",
        Outcome::PollLimit => b" poll-limit\n",
    });
}
