#![no_std]
#![no_main]
mod clock;
mod display;
mod preempt;
mod user;
mod exceptions;
mod protect;
mod stack;
use core::ffi::c_void;
use linwin_executive::{
    boot::{acpi_range, map_capacity, AcpiInfo, BootInfo, BOOT_MAGIC},
    Table, READ,
};
mod heap_boot;
type Status = usize;
#[repr(C)]
struct Header {
    signature: u64,
    revision: u32,
    size: u32,
    crc: u32,
    reserved: u32,
}
#[repr(C)]
struct Console {
    reset: usize,
    output: unsafe extern "efiapi" fn(*mut Console, *const u16) -> Status,
}
#[repr(C)]
pub struct SystemTable {
    header: Header,
    vendor: *const u16,
    revision: u32,
    input_handle: *mut c_void,
    input: *mut c_void,
    output_handle: *mut c_void,
    output: *mut Console,
    error_handle: *mut c_void,
    error: *mut Console,
    runtime: *mut c_void,
    boot: *mut BootServices,
    config_count: usize,
    config: *const Config,
}
#[repr(C)]
#[derive(PartialEq, Eq)]
struct Guid(u32, u16, u16, [u8; 8]);
#[repr(C)]
struct Config {
    guid: Guid,
    table: *const c_void,
}
#[repr(C)]
struct Gop {
    query: usize,
    set: usize,
    blt: usize,
    mode: *const Mode,
}
#[repr(C)]
struct Mode {
    max: u32,
    current: u32,
    info: *const ModeInfo,
    size: usize,
    base: u64,
    bytes: usize,
}
#[repr(C)]
struct ModeInfo {
    version: u32,
    width: u32,
    height: u32,
    format: u32,
    masks: [u32; 4],
    stride: u32,
}
#[repr(C)]
struct BootServices {
    header: Header,
    raise_tpl: usize,
    restore_tpl: usize,
    allocate_pages: usize,
    free_pages: usize,
    get_memory_map:
        unsafe extern "efiapi" fn(*mut usize, *mut u8, *mut usize, *mut usize, *mut u32) -> Status,
    allocate_pool: unsafe extern "efiapi" fn(u32, usize, *mut *mut u8) -> Status,
    free_pool: unsafe extern "efiapi" fn(*mut u8) -> Status,
    before_handle: [usize; 9],
    handle_protocol:
        unsafe extern "efiapi" fn(*mut c_void, *const Guid, *mut *mut c_void) -> Status,
    before_exit: [usize; 9],
    exit_boot_services: unsafe extern "efiapi" fn(*mut c_void, usize) -> Status,
    after_exit: [usize; 10],
    locate_protocol:
        unsafe extern "efiapi" fn(*const Guid, *mut c_void, *mut *mut c_void) -> Status,
}
// Guard against a missing slot shifting a firmware method to the wrong offset.
const _: () = {
    use core::mem::offset_of;
    assert!(offset_of!(BootServices, get_memory_map) == 56);
    assert!(offset_of!(BootServices, allocate_pool) == 64);
    assert!(offset_of!(BootServices, handle_protocol) == 152);
    assert!(offset_of!(BootServices, exit_boot_services) == 232);
    assert!(offset_of!(BootServices, locate_protocol) == 320);
};

#[no_mangle]
pub extern "efiapi" fn efi_main(image: *mut c_void, system: *mut SystemTable) -> Status {
    const ERROR: usize = 1usize << (usize::BITS - 1);
    if image.is_null() || system.is_null() {
        return ERROR | 2;
    }
    // Firmware owns the system table and console for the lifetime of this application.
    let console = unsafe { (*system).output };

    let mut table = Table::<8>::new();
    let h = match table.insert(1, READ) {
        Ok(h) => h,
        Err(_) => return ERROR | 7,
    };
    if table.resolve(h, READ) != Ok(1) {
        return ERROR | 7;
    }
    // SAFETY: firmware provides the boot services table until ExitBootServices.
    let boot = unsafe { (*system).boot };
    if boot.is_null() {
        return ERROR | 2;
    }
    use linwin_executive::wx::Text;
    serial_init();
    // EFI_LOADED_IMAGE_PROTOCOL through the ImageSize field on x64.
    #[repr(C)]
    struct LoadedImage {
        revision: u32,
        parent: usize,
        table: usize,
        device: usize,
        path: usize,
        reserved: usize,
        options_size: u32,
        options: usize,
        base: u64,
        size: u64,
    }
    const _: () = assert!(core::mem::offset_of!(LoadedImage, base) == 64);
    let loaded_guid = Guid(0x5b1b31a1, 0x9562, 0x11d2, [0x8e, 0x3f, 0, 0xa0, 0xc9, 0x69, 0x72, 0x3b]);
    let mut loaded = core::ptr::null_mut();
    // SAFETY: query only our own live image while firmware services are active.
    if unsafe { ((*boot).handle_protocol)(image, &loaded_guid, &mut loaded) } != 0
        || loaded.is_null() {
        serial(b"ERROR loaded image protocol\n");
        return ERROR | 3;
    }
    // SAFETY: successful protocol lookup returns the loaded image descriptor.
    let image_info = unsafe { &*loaded.cast::<LoadedImage>() };
    if image_info.base == 0 || image_info.base >= (1 << 47) || image_info.size < 4096 {
        return ERROR | 3;
    }
    // SAFETY: borrow only the immutable first header page, never writable data.
    let header = unsafe { core::slice::from_raw_parts(image_info.base as *const u8, 4096) };
    let Ok(text) = Text::from_efi(header, image_info.base, image_info.size, efi_main as usize as u64) else {
        serial(b"ERROR unsupported EFI code layout\n");
        return ERROR | 3;
    };
    let mut info = BootInfo {
        magic: BOOT_MAGIC,
        version: 1,
        size: core::mem::size_of::<BootInfo>() as u32,
        memory_map: 0,
        memory_map_bytes: 0,
        descriptor_bytes: 0,
        descriptor_version: 0,
        framebuffer: 0,
        framebuffer_bytes: 0,
        width: 0,
        height: 0,
        stride: 0,
        pixel_format: 0,
    };
    // SAFETY: firmware protocol lookup and mode metadata are valid before exit.
    let mut gop = core::ptr::null_mut();
    let guid = Guid(
        0x9042a9de,
        0x23dc,
        0x4a38,
        [0x96, 0xfb, 0x7a, 0xde, 0xd0, 0x80, 0x51, 0x6a],
    );
    if unsafe { ((*boot).locate_protocol)(&guid, core::ptr::null_mut(), &mut gop) } == 0
        && !gop.is_null()
    {
        let mode = unsafe { (*(gop as *const Gop)).mode };
        if !mode.is_null() {
            let m = unsafe { &*mode };
            if !m.info.is_null() && m.size >= core::mem::size_of::<ModeInfo>() {
                let v = unsafe { &*m.info };
                if v.format <= 1 {
                    info.framebuffer = m.base;
                    info.framebuffer_bytes = m.bytes as u64;
                    info.width = v.width;
                    info.height = v.height;
                    info.stride = v.stride;
                    info.pixel_format = v.format;
                }
            }
        }
    }

    let acpi = Guid(
        0x8868e871,
        0xe4f1,
        0x11d3,
        [0xbc, 0x22, 0x00, 0x80, 0xc7, 0x3c, 0x88, 0x81],
    );
    // SAFETY: configuration table array belongs to firmware; bound iteration.
    let count = unsafe { (*system).config_count };
    let config = unsafe { (*system).config };
    let mut rsdp = 0u64;
    if !config.is_null() && count <= 4096 {
        for i in 0..count {
            let c = unsafe { &*config.add(i) };
            if c.guid == acpi {
                rsdp = c.table as u64;
                break;
            }
        }
    }
    if !console.is_null() {
        let mut message = [0u16; 96];
        for (i, b) in b"Lin-Win: preparing executive handoff.\r\n"
            .iter()
            .enumerate()
        {
            message[i] = *b as u16;
        }
        // SAFETY: pre-exit synchronous OutputString on a terminated buffer.
        unsafe { ((*console).output)(console, message.as_ptr()) };
    }
    // SAFETY: only the firmware entry passes the live system table and image.
    unsafe { handoff(boot, image, info, rsdp, text) }
}

// Never return to the firmware after attempting ExitBootServices. Only memory
// services and ExitBootServices may be repeated after an invalid map key.
unsafe fn handoff(boot: *mut BootServices, image: *mut c_void, mut info: BootInfo, rsdp: u64, text: linwin_executive::wx::Text) -> ! {
    const ERROR: usize = 1usize << (usize::BITS - 1);
    const LOADER_DATA: u32 = 2;
    let mut map = core::ptr::null_mut::<u8>();
    let mut capacity = 0usize;
    let mut bitmap = core::ptr::null_mut::<u8>();
    let mut bitmap_len = 0usize;
    let mut stale = 0;
    for _ in 0..12 {
        let (mut bytes, mut key, mut stride, mut version) = (capacity, 0, 0, 0);
        // SAFETY: the first call uses a null pointer and size zero. Subsequent
        // calls provide exactly the buffer length returned by the pool allocator.
        let status = unsafe {
            ((*boot).get_memory_map)(&mut bytes, map, &mut key, &mut stride, &mut version)
        };
        if status == ERROR | 5 {
            let Some(next) = map_capacity(bytes, stride) else {
                break;
            };
            if next <= capacity {
                break;
            }
            let mut larger = core::ptr::null_mut();
            if unsafe { ((*boot).allocate_pool)(LOADER_DATA, next, &mut larger) } != 0
                || larger.is_null()
            {
                break;
            }
            if !map.is_null() && unsafe { ((*boot).free_pool)(map) } != 0 {
                break;
            }
            // Initialize padding before presenting the final map as bytes in Rust.
            unsafe { core::ptr::write_bytes(larger, 0, next) };
            map = larger;
            capacity = next;
            continue;
        }
        if status != 0 || bytes > capacity || stride > u32::MAX as usize {
            break;
        }
        info.memory_map = map as u64;
        info.memory_map_bytes = bytes as u64;
        info.descriptor_bytes = stride as u32;
        info.descriptor_version = version;
        if !info.valid() {
            serial(b"ERROR invalid boot data\n");
            halt()
        }
        // SAFETY: the successful call populated bytes <= capacity, including
        // padding zeroed at allocation. This borrow ends before changing the map.
        let preview = unsafe { core::slice::from_raw_parts(map, bytes) };
        let Ok(needed) = linwin_executive::frames::bitmap_bytes(preview, stride) else {
            serial(b"ERROR unusable frame layout\n");
            halt()
        };
        if needed > bitmap_len {
            let mut larger = core::ptr::null_mut();
            // SAFETY: AllocatePool returns private loader data. Re-read the map
            // after every allocation or release, even if the buffer still fits.
            if unsafe { ((*boot).allocate_pool)(LOADER_DATA, needed, &mut larger) } != 0
                || larger.is_null()
            {
                break;
            }
            if !bitmap.is_null() && unsafe { ((*boot).free_pool)(bitmap) } != 0 {
                break;
            }
            // SAFETY: initialize every byte before creating a Rust slice.
            unsafe { core::ptr::write_bytes(larger, 0, needed) };
            bitmap = larger;
            bitmap_len = needed;
            continue;
        }
        // No firmware calls after accepting the final key until exit.
        let status = unsafe { ((*boot).exit_boot_services)(image, key) };
        if status == ERROR | 2 && stale < 3 {
            stale += 1;
            continue;
        }
        if status != 0 {
            break;
        }
        // SAFETY: loader data remains allocated. The executive never admits
        // that memory into its conventional-page allocator.
        let map = unsafe { core::slice::from_raw_parts(map, bytes) };
        serial(b"INFO Lin-Win: ExitBootServices complete\n");
        let acpi = if acpi_range(map, stride, rsdp, 36) {
            // SAFETY: the ACPI 2.0 RSDP comes from the firmware config table,
            // stays mapped, and all 36 bytes are in an ACPI memory descriptor.
            let data = unsafe { core::slice::from_raw_parts(rsdp as *const u8, 36) };
            AcpiInfo::from_rsdp(rsdp, data)
        } else {
            None
        };
        // SAFETY: the bitmap is a separate, nonempty LoaderData allocation.
        // Firmware ownership ended. Pass the only mutable reference onward.
        let bits = unsafe { core::slice::from_raw_parts_mut(bitmap, bitmap_len) };
        kernel_entry(&info, map, acpi.as_ref(), bits, text)
    }
    serial(b"ERROR UEFI map or exit\n");
    halt()
}
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    serial(b"PANIC\n");
    halt()
}

extern "C" {
    fn hal_serial_init();
    fn hal_serial_write_bytes(p: *const u8, n: usize);
    fn hal_halt_forever() -> !;
    fn hal_serial_read_byte() -> i32;
    fn hal_serial_present() -> i32;
    fn hal_ps2_init() -> i32;
    fn hal_ps2_read_byte() -> i32;
    fn hal_cpu_relax();
    fn hal_ata_read_sector(lba: u32, dst: *mut u8) -> u32;
    fn hal_pci_read(address: u32) -> u32;
}
fn serial_init() {
    unsafe { hal_serial_init() }
}
fn serial(bytes: &[u8]) {
    unsafe { hal_serial_write_bytes(bytes.as_ptr(), bytes.len()) }
    display::write(bytes);
}
fn halt() -> ! {
    unsafe { hal_halt_forever() }
}

fn kernel_entry(info: &BootInfo, map: &[u8], acpi: Option<&AcpiInfo>, bits: &mut [u8], text: linwin_executive::wx::Text) -> ! {
    use linwin_executive::frames::Frames;
    // Keep firmware mappings and stack; only conventional memory is considered.
    if acpi.is_some() {
        serial(b"INFO ACPI 2 RSDP validated\n");
    }
    serial(b"INFO memory map descriptors: ");
    decimal(info.memory_map_bytes / info.descriptor_bytes as u64);
    serial(b"\n");
    // Only ConventionalMemory is eligible. LoaderCode/Data, BootServices,
    // ACPI, MMIO and firmware page-table storage remain reserved. Explicitly
    // fence off the low MiB, boot buffers, video and live CPU roots as well.
    let cr3: u64;
    let rsp: u64;
    // SAFETY: this is x86_64 supervisor code. Read only the current registers.
    unsafe {
        core::arch::asm!("mov {}, cr3", out(reg) cr3, options(nomem, nostack, preserves_flags));
        core::arch::asm!("mov {}, rsp", out(reg) rsp, options(nomem, nostack, preserves_flags));
    }
    let reserved = [
        (0, 1024 * 1024),
        (info.memory_map, info.memory_map_bytes),
        (info.framebuffer, info.framebuffer_bytes),
        (bits.as_ptr() as u64, bits.len() as u64),
        (cr3 & 0x000f_ffff_ffff_f000, 4096),
        (rsp.saturating_sub(65536), 65536 + 4096),
        (text.start, text.end - text.start),
        (acpi.map_or(0, |a| a.rsdp), if acpi.is_some() { 36 } else { 0 }),
        (acpi.map_or(0, |a| a.xsdt), if acpi.is_some() { 36 } else { 0 }),
    ];
    let Ok(pool) = Frames::<256>::from_uefi(map, info.descriptor_bytes as usize, &reserved, bits) else {
        serial(b"ERROR unsafe or exhausted physical memory map\n");
        halt()
    };
    serial(b"INFO PMM metadata initialized\n");
    // SAFETY: this is the only entry after a successful firmware handoff.
    // The map and bitmap have unique live allocations and their frames are excluded.
    unsafe { stack::enter(info, map, acpi, pool, text) }
}

fn monitor(
    info: &BootInfo,
    acpi: Option<&AcpiInfo>,
    pool: &mut linwin_executive::frames::Frames<'_, 256>,
    root: u64,
    sp: u64,
    probe_alias: u64,
    text: linwin_executive::wx::Text,
) -> ! {
    use linwin_executive::{memfs::MemFs, sched::RoundRobin, vfs::NeutralFs, Mailbox, Message};
    // SAFETY: single-CPU entry from the validated private stack with IF clear.
    unsafe { exceptions::install(pool) }
    // SAFETY: this exclusive frame has both mappings for the lifetime of the monitor.
    unsafe { exceptions::verify_alias(probe_alias) }
    // SAFETY: bootstrap CPU, private IDT and IRQ0 gate installed, IF clear.
    unsafe { clock::init() }
    let mut held = [0u64; 16];
    let mut depth = 0usize;
    let mut fs = MemFs::<4, 256>::new();
    if let Ok(node) = fs.create(b"boot.log") {
        if fs.write(node, 0, b"Lin-Win executive online").is_ok() {
            serial(b"INFO RAM filesystem initialized\n");
        }
    }
    let mut scheduler = RoundRobin::<4>::new();
    if scheduler.add(1).is_ok() && scheduler.next() == Some(1) {
        exceptions::select_task(1);
        serial(b"INFO scheduler selection initialized\n");
    }
    let mut ipc = Mailbox::<4>::new();
    if ipc
        .send(Message {
            opcode: 1,
            length: 0,
            payload: [0; 64],
        })
        .is_ok()
        && ipc.receive().is_ok()
    {
        serial(b"INFO IPC initialized\n");
    }
    // SAFETY: firmware services have exited and the PIC masks IRQ1.
    let keyboard = unsafe { hal_ps2_init() } != 0;
    let mut keys = linwin_executive::ps2_keys::Keyboard::<32>::new();
    let mut line = linwin_executive::ps2_keys::Line::new();
    let mut heap = heap_boot::init(&mut scheduler);
    // SAFETY: the bootstrap CPU initialized the legacy serial port above.
    let uart = unsafe { hal_serial_present() } != 0;
    display::init(info, keyboard, uart);
    let mut channel = linwin_executive::channel::Channel::<2>::new();
    serial(b"INFO executive monitor ready; press ? for commands\n");
    if keyboard {
        display::write(b"Type a command and press Enter. HELP lists keyboard commands.\n\n");
    }
    loop {
        // Bound each drain to keep serial responsive during keyboard activity.
        if keyboard {
            for _ in 0..16 {
                // SAFETY: PS/2 polling was initialized on this CPU above.
                let raw = unsafe { hal_ps2_read_byte() };
                if raw < 0 { break; }
                keys.feed(raw as u8);
            }
        }
        let mut key = if uart { unsafe { hal_serial_read_byte() } } else { -1 };
        let from_keyboard = key < 0;
        if from_keyboard {
            while let Some(event) = keys.pop() {
                if event.ascii.is_none() { continue; }
                if event.ascii == Some(b'\n') && !line.text().is_empty()
                    && event.action == linwin_executive::ps2_keys::Action::Down
                {
                    display::write(b"> ");
                    display::write(line.text());
                    display::write(b"\n");
                }
                if let Some(command) = line.apply(event) {
                    key = i32::from(command);
                    display::prompt(b"");
                    break;
                }
                display::prompt(line.text());
            }
        }
        match key {
 63 if from_keyboard => serial(
    b"MEM    free pages     HEAP   allocation stats     LOG    boot log\n\
      TASKS  select thread  TIME   sample timer         VIDEO  display mode\n\
      KEYS   input counts   PCI    list devices         CLEAR  clear screen\n\
      USER   run user task  IPC    run message test     HELP   this list\n"
 ),
 63=>serial(b"? help | m memory | l boot log | s scheduler | b allocate | f release | r stack | a ACPI | v video | p PCI inventory | d disk probe | g guard fault (halts) | u invalid opcode (halts) | t permissions | w write code (halts) | x high NX (halts) | y low NX (halts) | i TX clock | j RX wait | h heap | k preemption test | z user task | n IPC | o keys | c clear | q halt\n"),
 109=>{serial(b"Free pages: ");decimal(pool.available() as u64);serial(b"\n");},
 114=>{serial(b"Private CR3: ");decimal(root);serial(b" stack entry=");decimal(sp);serial(b"\n");},
 98 => {
    if depth == held.len() {
        serial(b"Hold limit reached\n");
    } else if let Ok(frame) = pool.allocate() {
        held[depth] = frame;
        depth += 1;
        serial(b"Allocated frame: ");
        decimal(frame);
        serial(b" free=");
        decimal(pool.available() as u64);
        serial(b"\n");
    } else {
        serial(b"No free frames\n");
    }
 },
 102 => {
    if depth == 0 {
        serial(b"No held frames\n");
    } else {
        let frame = held[depth - 1];
        if pool.release(frame).is_err() {
            serial(b"ERROR PMM release\n");
            halt()
        }
        depth -= 1;
        serial(b"Released frame: ");
        decimal(frame);
        serial(b" free=");
        decimal(pool.available() as u64);
        serial(b"\n");
    }
 },
 104=>heap_boot::stats(&heap),
 108=>heap_boot::read_log(&mut heap, &fs),
 115=>{if let Some(id)=scheduler.next(){serial(b"Selected thread: ");decimal(id);serial(b"\n");}},
 97=>if let Some(a)=acpi {serial(b"ACPI XSDT: ");decimal(a.xsdt);serial(b"\n");}else{serial(b"ACPI unavailable\n");},
 118=>{serial(b"GOP: ");decimal(info.width as u64);serial(b"x");decimal(info.height as u64);serial(b" stride=");decimal(info.stride as u64);serial(b"\n");},
 112=>pci_inventory(),
 100=>{let mut sector=[0u8;512];let status=unsafe{hal_ata_read_sector(0,sector.as_mut_ptr())};if status==0{serial(b"ATA sector 0 read; boot signature: ");hex(u16::from_le_bytes([sector[510],sector[511]]) as u32);serial(b"\n");match linwin_executive::partition::mbr(&sector){Ok(parts)=>{for part in parts.iter().flatten(){serial(b"Partition type=");hex(part.kind as u32);serial(b" first=");decimal(part.first as u64);serial(b" sectors=");decimal(part.sectors as u64);serial(b"\n");}},Err(_)=>serial(b"Invalid or unsupported MBR\n")}}else{serial(b"ATA probe error: ");decimal(status as u64);serial(b"\n");}},
 103=>exceptions::probe_guard(),
 117=>exceptions::probe_opcode(),
 107=>preempt::exercise(),
 122=>user::exercise(pool,text),
 110=>user::messages(pool,text,&mut channel),
 105=>clock::sample(false),
 106=>clock::sample(true),
 116=>exceptions::targets(),
 119=>exceptions::probe_write(),
 120=>exceptions::probe_execute(true),
 121=>exceptions::probe_execute(false),
 0=>serial(b"Unknown command. Type HELP or CLEAR.\n"),
 99=>display::clear(),
 111=>{
    if keyboard {
        serial(b"PS2 down=");decimal(keys.downs);
        serial(b" up=");decimal(keys.ups);
        serial(b" repeat=");decimal(keys.repeats);
        serial(b" lost=");decimal(keys.lost);
        serial(b"\n");
    } else {serial(b"PS2 offline\n");}
 },
 113=>halt(),
 _=>unsafe{hal_cpu_relax()},
 }
    }
}

fn decimal(mut value: u64) {
    let mut b = [0u8; 20];
    let mut i = b.len();
    loop {
        i -= 1;
        b[i] = b'0' + (value % 10) as u8;
        value /= 10;
        if value == 0 {
            break;
        }
    }
    serial(&b[i..]);
}

fn pci_inventory() {
    // Legacy configuration mechanism #1, read-only, single boot CPU.
    for bus in 0..256u32 {
        for device in 0..32u32 {
            for function in 0..8u32 {
                let address = 0x80000000 | (bus << 16) | (device << 11) | (function << 8);
                let id = unsafe { hal_pci_read(address) };
                if id & 65535 == 65535 {
                    if function == 0 {
                        break;
                    }
                    continue;
                }
                let class = unsafe { hal_pci_read(address | 8) };
                serial(b"PCI ");
                decimal(bus as u64);
                serial(b":");
                decimal(device as u64);
                serial(b".");
                decimal(function as u64);
                serial(b" vendor=");
                hex(id & 65535);
                serial(b" device=");
                hex(id >> 16);
                serial(b" class=");
                hex(class >> 8);
                serial(b"\n");
                if function == 0 && unsafe { hal_pci_read(address | 12) } & 0x00800000 == 0 {
                    break;
                }
            }
        }
    }
}
fn hex(value: u32) {
    let digits = b"0123456789abcdef";
    let mut b = [0u8; 8];
    for i in 0..8 {
        b[i] = digits[((value >> (28 - i * 4)) & 15) as usize];
    }
    serial(&b);
}
