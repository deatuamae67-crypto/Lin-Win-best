//! Single-CPU transition from the x64 UEFI identity map to a private PML4.
//! Only a checked identity subtree, guarded stacks and a data probe are mapped.
use core::{arch::asm, ptr};
use linwin_executive::{
    boot::{AcpiInfo, BootInfo},
    frames::Frames,
    stack_map::{StackLayout, FRAME_COUNT, ROOT_SLOT, STACK_PAGES, TABLES, TOP},
};

const MASK: u64 = 0x000f_ffff_ffff_f000;
const NXE: u64 = 1 << 11;
const EFER: u32 = 0xc000_0080;

struct Context<'a> {
    info: &'a BootInfo,
    acpi: Option<&'a AcpiInfo>,
    pool: Frames<'a, 256>,
    layout: StackLayout,
    text: linwin_executive::wx::Text,
}

fn stop(reason: &[u8]) -> ! {
    super::serial(reason);
    super::halt()
}

pub(super) fn firmware_table(map: &[u8], stride: usize, root: u64) -> bool {
    if root == 0 || root >= (1 << 47) || stride < 40 || map.len() % stride != 0 {
        return false;
    }
    map.chunks_exact(stride).any(|d| {
        let kind = u32::from_le_bytes(d[0..4].try_into().unwrap());
        let addr = u64::from_le_bytes(d[8..16].try_into().unwrap());
        let count = u64::from_le_bytes(d[24..32].try_into().unwrap());
        matches!(kind, 1..=6 | 9 | 10)
            && addr <= root
            && count
                .checked_mul(4096)
                .and_then(|bytes| addr.checked_add(bytes))
                .is_some_and(|end| root + 4096 <= end)
    })
}

unsafe fn enable_nx() {
    // SAFETY: x86-64 supplies CPUID. Only read an extended leaf if it exists.
    if unsafe { core::arch::x86_64::__cpuid(0x8000_0000) }.eax < 0x8000_0001
        || unsafe { core::arch::x86_64::__cpuid(0x8000_0001) }.edx & (1 << 20) == 0
    {
        stop(b"ERROR stack mapping requires NX\n");
    }
    let low: u32;
    let high: u32;
    // SAFETY: supervisor mode, NX support checked. Preserve every other EFER bit.
    unsafe {
        asm!("rdmsr", in("ecx") EFER, out("eax") low, out("edx") high, options(nostack));
        if low & NXE as u32 == 0 {
            asm!("wrmsr", in("ecx") EFER, in("eax") low | NXE as u32, in("edx") high, options(nostack));
        }
    }
}

/// # Safety
/// Call exactly once on the bootstrap CPU after ExitBootServices with the
/// final firmware identity map and exclusive ownership of all pool frames.
pub unsafe fn enter<'a>(
    info: &'a BootInfo,
    map: &[u8],
    acpi: Option<&'a AcpiInfo>,
    mut pool: Frames<'a, 256>,
    text: linwin_executive::wx::Text,
) -> ! {
    let old: u64;
    let cr4: u64;
    // SAFETY: no other CPU uses our new tables and no interrupts are enabled
    // during the transition. Do not interpret LA57 or PCID as four-level CR3.
    unsafe {
        asm!("cli", "mov {}, cr3", "mov {}, cr4", out(reg) old, out(reg) cr4, options(nostack));
    }
    let root = old & MASK;
    if cr4 & ((1 << 12) | (1 << 17)) != 0
        || !firmware_table(map, info.descriptor_bytes as usize, root)
    {
        stop(b"ERROR unsupported firmware paging mode or root\n");
    }
    let original = root as *const u64;
    // SAFETY: the aligned old PML4 is in a firmware RAM descriptor and still
    // identity mapped. Read it without borrowing hardware-mutated table entries.
    let slot = unsafe { ptr::read_volatile(original.add(ROOT_SLOT)) };
    let Ok(layout) = StackLayout::reserve(&mut pool, slot) else {
        stop(b"ERROR cannot reserve guarded stack\n");
    };
    let new_root = layout.root().unwrap();
    // SAFETY: all returned frames belong exclusively to this bootstrap CPU.
    // They were admitted as conventional RAM and retain UEFI identity mappings.
    // No new table is reachable through CR3 until every entry has been written.
    unsafe {
        enable_nx();
        for i in 0..FRAME_COUNT {
            ptr::write_bytes(layout.physical(i) as *mut u8, 0, 4096);
        }
        if super::protect::rebuild(
            &mut pool,
            map,
            info.descriptor_bytes as usize,
            root,
            new_root,
            text,
        )
        .is_err()
        {
            stop(b"ERROR cannot enforce identity W^X\n");
        }
        for depth in 0..TABLES - 1 {
            let parent = layout.physical(depth) as *mut u64;
            let index = if depth == 0 { ROOT_SLOT } else { 0 };
            ptr::write_volatile(parent.add(index), layout.branch(depth).unwrap());
        }
        let leaf = layout.physical(TABLES - 1) as *mut u64;
        for i in 1..512 {
            ptr::write_volatile(leaf.add(i), layout.leaf(i).unwrap());
        }
    }
    let mut context = Context {
        info,
        acpi,
        pool,
        layout,
        text,
    };
    // SAFETY: the new root preserves the current instruction stream and
    // the old stack holding context. The new aligned RSP points just above
    // sixteen mapped pages. Reserve 32 bytes of Win64 home space before CALL.
    // The continuation never returns or unwinds through the old frame.
    unsafe {
        asm!(
            // Flush global translations as well, even when firmware used PGE.
            "mov rax, cr4",
            "and rax, -129",
            "mov cr4, rax",
            "mov cr3, r10",
            "mov cr4, r9",
            "mov rax, cr0",
            "or rax, 65536",
            "mov cr0, rax",
            "mov rsp, r11",
            "sub rsp, 32",
            "cld",
            "call {start}",
            "ud2",
            start = sym start,
            in("rcx") &mut context,
            in("r9") cr4,
            in("r10") new_root,
            in("r11") TOP,
            options(noreturn)
        );
    }
}

extern "efiapi" fn start(context: &mut Context<'_>) -> ! {
    let root: u64;
    let sp: u64;
    let cr0: u64;
    let layout = &context.layout;
    let leaf = layout.physical(TABLES - 1) as *const u64;
    // SAFETY: the private leaf table remains allocated and identity mapped.
    // Confirm the actual CPU registers and the guard entries before continuing.
    let live = unsafe {
        asm!("mov {}, cr3", "mov {}, rsp", out(reg) root, out(reg) sp, options(nostack, preserves_flags));
        asm!("mov {}, cr0", out(reg) cr0, options(nostack, preserves_flags));
        cr0 & (1 << 16) != 0
            && layout.live(
                root,
                sp,
                ptr::read_volatile(leaf),
                ptr::read_volatile(leaf.add(STACK_PAGES + 1)),
                ptr::read_volatile(leaf.add(1)),
                ptr::read_volatile(leaf.add(STACK_PAGES)),
            )
    };
    if !live {
        stop(b"ERROR stack transition mismatch\n");
    }
    super::serial(b"INFO private CR3 and guarded NX stack active\n");
    super::serial(b"INFO supervisor W^X and CR0.WP active\n");
    super::monitor(
        context.info,
        context.acpi,
        &mut context.pool,
        root,
        sp,
        layout.probe_alias(),
        context.text,
    )
}
