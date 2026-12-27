//! Bounded single-CPU interrupt dispatch. The monitor sleeps while the two
//! kernel workers run on guarded stacks. Neither worker calls the scheduler.
use super::{clock, decimal, exceptions, halt, serial};
use core::{
    arch::{asm, global_asm},
    cell::UnsafeCell,
    mem::{offset_of, size_of},
    ptr,
    sync::atomic::{AtomicPtr, Ordering},
};
use linwin_executive::{
    sched::RoundRobin,
    stack_map::{BOTTOM, TASK_TOP, TOP},
};

const SLICES: u64 = 10_000;
pub(super) static ACTIVE: AtomicPtr<Run> = AtomicPtr::new(ptr::null_mut());

// Long-mode IRQ entry pushes RIP, CS, flags, RSP and SS onto an aligned
// stack. Fifteen pushes make RSP 16-byte aligned again. Save legacy FP
// and SSE before calling Rust. No AVX state is used by this target.
#[repr(C, align(16))]
struct Frame {
    fx: [u8; 512],
    // r15..r8, rdi, rsi, rbp, rdx, rcx, rbx, rax
    regs: [u64; 15],
    rip: u64,
    cs: u64,
    flags: u64,
    rsp: u64,
    ss: u64,
}

const _: () = {
    assert!(size_of::<Frame>() == 672);
    assert!(offset_of!(Frame, regs) == 512);
    assert!(offset_of!(Frame, rip) == 632);
    assert!(offset_of!(Frame, rsp) == 656);
};

global_asm!(r#"
    .text
    .globl lw_interrupt_switch
lw_interrupt_switch:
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
    sub rsp, 512
    fxsave64 [rsp]
    cld
    mov rcx, rsp
    sub rsp, 32
    call {choose}
    mov rsp, rax
    fxrstor64 [rsp]
    add rsp, 512
    pop r15
    pop r14
    pop r13
    pop r12
    pop r11
    pop r10
    pop r9
    pop r8
    pop rdi
    pop rsi
    pop rbp
    pop rdx
    pop rcx
    pop rbx
    pop rax
    iretq

    .globl lw_worker
lw_worker:
    inc r14
    jmp lw_worker
    .globl lw_worker_end
lw_worker_end:
    ud2
"#, choose=sym choose);

extern "efiapi" {
    fn lw_worker() -> !;
    fn lw_worker_end() -> !;
}

pub(super) struct Run {
    queue: RoundRobin<2>,
    monitor: *mut Frame,
    contexts: [*mut Frame; 2],
    current: Option<usize>,
    started: u64,
    elapsed: u64,
    slices: [u64; 2],
    counters: [u64; 2],
    advances: [u64; 2],
    woke: u64,
}

fn stop() -> ! {
    serial(b"ERROR preemption context\n");
    halt()
}

fn tag(task: usize, reg: usize) -> u64 {
    0x5a17_0000_0000_0000 | ((task as u64 + 1) << 32) | reg as u64
}

unsafe fn initial(task: usize) -> *mut Frame {
    let sp = TASK_TOP[task];
    let frame = (sp - size_of::<Frame>() as u64) as *mut Frame;
    // SAFETY: this task is inactive and its private stack is mapped. Install a
    // complete IRETQ frame with a default FP environment and distinct canaries.
    unsafe {
        ptr::write_bytes(frame, 0, 1);
        let f = &mut *frame;
        f.fx[..2].copy_from_slice(&0x037fu16.to_le_bytes());
        f.fx[24..28].copy_from_slice(&0x1f80u32.to_le_bytes());
        for i in 0..15 {
            f.regs[i] = tag(task, i);
        }
        f.regs[1] = 0;
        for i in 0..16 {
            f.fx[160 + 16 * i..176 + 16 * i].fill((task * 32 + i + 1) as u8);
        }
        f.rip = lw_worker as usize as u64;
        f.cs = 8;
        f.flags = 0x202;
        f.rsp = sp;
        f.ss = 16;
    }
    frame
}

impl Run {
    fn record(&mut self, task: usize, saved: *mut Frame) {
        if saved != self.contexts[task] {
            stop();
        }
        // SAFETY: the two assembly workers never move RSP. The saved frame
        // lies at the verified address, initialized before the first dispatch.
        let f = unsafe { &*saved };
        if !(lw_worker as usize as u64..lw_worker_end as usize as u64).contains(&f.rip)
            || f.cs != 8
            || f.ss != 16
            || f.flags & 0x202 != 0x202
            || f.rsp != TASK_TOP[task]
            || f.regs
                .iter()
                .enumerate()
                .any(|(i, r)| i != 1 && *r != tag(task, i))
            || (0..16).any(|i| {
                f.fx[160 + i * 16..176 + i * 16]
                    .iter()
                    .any(|b| *b != (task * 32 + i + 1) as u8)
            })
        {
            stop();
        }
        let count = f.regs[1];
        if count < self.counters[task] {
            stop();
        }
        self.advances[task] += u64::from(count > self.counters[task]);
        self.counters[task] = count;
        self.slices[task] += 1;
        self.elapsed += 1;
        if clock::now().wrapping_sub(self.started) != self.elapsed {
            stop();
        }
    }
}

// This runs only on a real, acknowledged IRQ0 with IF clear. The monitor
// and both interrupted workers are suspended while we select a saved frame.
extern "efiapi" fn choose(saved: *mut Frame) -> *mut Frame {
    let active = ACTIVE.load(Ordering::Acquire);
    if active.is_null() {
        stop();
    }
    // SAFETY: run() published the sole pointer to its UnsafeCell. No nested
    // timer can enter through the interrupt gate. No references escape.
    let run = unsafe { &mut *active };
    if let Some(task) = run.current {
        run.record(task, saved);
        if run.elapsed == SLICES {
            exceptions::select_task(1);
            ACTIVE.store(ptr::null_mut(), Ordering::Release);
            return run.monitor;
        }
    } else {
        if !(BOTTOM..=TOP - size_of::<Frame>() as u64).contains(&(saved as u64))
            || saved as u64 & 15 != 0
        {
            stop();
        }
        run.monitor = saved;
        run.started = clock::now();
    }
    let tick = run.elapsed + 1;
    if tick == 201 {
        run.queue.sleep(2, tick, 100).unwrap_or_else(|_| stop());
    }
    let id = run.queue.on_tick(tick).unwrap_or_else(|| stop());
    if id == 2 && (201..301).contains(&tick) {
        stop();
    }
    if id == 2 && tick >= 301 && run.woke == 0 {
        run.woke = tick;
    }
    let task = (id - 2) as usize;
    run.current = Some(task);
    exceptions::select_task(id);
    run.contexts[task]
}

pub fn exercise() {
    if !clock::online() {
        serial(b"Clock offline\n");
        return;
    }
    let (cr0, cr4): (u64, u64);
    // SAFETY: monitor command executes on the bootstrap CPU in supervisor mode.
    unsafe {
        asm!("mov {}, cr0","mov {}, cr4",out(reg) cr0,out(reg) cr4,options(nostack,preserves_flags))
    }
    if cr0 & 12 != 0 || cr4 & (1 << 9) == 0 {
        serial(b"ERROR FX state unavailable\n");
        return;
    }
    let mut queue = RoundRobin::new();
    queue.add(2).unwrap();
    queue.add(3).unwrap();
    // SAFETY: this is the only monitor. The two worker stacks are inactive.
    let contexts = unsafe { [initial(0), initial(1)] };
    let state = UnsafeCell::new(Run {
        queue,
        monitor: ptr::null_mut(),
        contexts,
        current: None,
        started: 0,
        elapsed: 0,
        slices: [0; 2],
        counters: [0; 2],
        advances: [0; 2],
        woke: 0,
    });
    // SAFETY: interrupts stay masked across publication and rate changes.
    // STI and HLT are adjacent. We resume at CLI only after a wakeup.
    // A non-timer wakeup leaves ACTIVE set and the monitor goes back to sleep.
    unsafe {
        asm!("cli", options(nostack));
        clock::rate(1000);
        ACTIVE.store(state.get(), Ordering::Release);
        while !ACTIVE.load(Ordering::Acquire).is_null() {
            asm!("sti", "hlt", "cli", options(nostack));
        }
        clock::rate(100);
        asm!("sti", "nop", options(nostack));
    }
    let result = state.into_inner();
    if result.elapsed != SLICES
        || result.slices != [4950, 5050]
        || result.woke != 301
        || result
            .advances
            .iter()
            .zip(result.slices)
            .any(|(&n, total)| n <= total / 2)
    {
        stop();
    }
    serial(b"Preempt irq=");
    decimal(result.elapsed);
    serial(b" slices=");
    pair(result.slices);
    serial(b" progress=");
    pair(result.counters);
    serial(b" advances=");
    pair(result.advances);
    serial(b" wake=");
    decimal(result.woke);
    serial(b" GPR+XMM ok\n");
}

fn pair(values: [u64; 2]) {
    decimal(values[0]);
    serial(b",");
    decimal(values[1]);
}
