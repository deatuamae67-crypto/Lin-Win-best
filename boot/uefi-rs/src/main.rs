#![no_std]
#![no_main]
use core::ffi::c_void;
use linwin_executive::{
    boot::{acpi_range, map_capacity, AcpiInfo, BootInfo, BOOT_MAGIC},
    Table, READ,
};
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
    before_exit: [usize; 19],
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
    serial_init();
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
    unsafe { handoff(boot, image, info, rsdp) }
}

// Never return to the firmware after attempting ExitBootServices. Only memory
// services and ExitBootServices may be repeated after an invalid map key.
unsafe fn handoff(boot: *mut BootServices, image: *mut c_void, mut info: BootInfo, rsdp: u64) -> ! {
    const ERROR: usize = 1usize << (usize::BITS - 1);
    const LOADER_DATA: u32 = 2;
    let mut map = core::ptr::null_mut::<u8>();
    let mut capacity = 0usize;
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
        // No firmware calls between obtaining the key and using it.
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
        kernel_entry(&info, map, acpi.as_ref())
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
    fn hal_cpu_relax();
    fn hal_ata_read_sector(lba: u32, dst: *mut u8) -> u32;
    fn hal_pci_read(address: u32) -> u32;
}
fn serial_init() {
    unsafe { hal_serial_init() }
}
fn serial(bytes: &[u8]) {
    unsafe { hal_serial_write_bytes(bytes.as_ptr(), bytes.len()) }
}
fn halt() -> ! {
    unsafe { hal_halt_forever() }
}

fn paint(info: &BootInfo) {
    if info.framebuffer == 0
        || info.framebuffer > usize::MAX as u64
        || info.framebuffer_bytes > usize::MAX as u64
        || info
            .framebuffer
            .checked_add(info.framebuffer_bytes)
            .map_or(true, |e| e > usize::MAX as u64)
    {
        return;
    }
    for y in 0..core::cmp::min(info.height, 32) {
        for x in 0..info.width {
            let offset = (y as u64 * info.stride as u64 + x as u64) * 4;
            // SAFETY: validated GOP framebuffer extent and pixel stride; firmware mapping retained.
            unsafe {
                core::ptr::write_volatile((info.framebuffer + offset) as *mut u32, 0x00408040)
            }
        }
    }
}

fn kernel_entry(info: &BootInfo, map: &[u8], acpi: Option<&AcpiInfo>) -> ! {
    use linwin_executive::{
        memfs::MemFs, pmm::Pmm, sched::RoundRobin, vfs::NeutralFs, Mailbox, Message,
    };
    // Keep firmware mappings and stack; only conventional memory is considered.
    if acpi.is_some() {
        serial(b"INFO ACPI 2 RSDP validated\n");
    }
    serial(b"INFO memory map descriptors: ");
    decimal(info.memory_map_bytes / info.descriptor_bytes as u64);
    serial(b"\n");
    let mut pages = 0u64;
    let mut candidate = None;
    for d in map.chunks_exact(info.descriptor_bytes as usize) {
        let kind = u32::from_le_bytes(d[0..4].try_into().unwrap());
        let base = u64::from_le_bytes(d[8..16].try_into().unwrap());
        let count = u64::from_le_bytes(d[24..32].try_into().unwrap());
        if kind == 7
            && base >= 4096
            && base % 4096 == 0
            && count > 0
            && count
                .checked_mul(4096)
                .and_then(|n| base.checked_add(n))
                .is_some()
        {
            pages = pages.saturating_add(count);
            if candidate.is_none() {
                candidate = Some((base, count));
            }
        }
    }
    if let Some((base, count)) = candidate {
        if let Ok(mut p) = Pmm::<128>::new(base) {
            if p.admit(0, count.min(128) as usize).is_ok() && p.alloc().is_ok() {
                serial(b"INFO PMM metadata initialized\n");
            }
        }
    }
    let mut fs = MemFs::<4, 256>::new();
    if let Ok(node) = fs.create(b"boot.log") {
        if fs.write(node, 0, b"Lin-Win executive online").is_ok() {
            serial(b"INFO RAM filesystem initialized\n");
        }
    }
    let mut scheduler = RoundRobin::<4>::new();
    if scheduler.add(1).is_ok() && scheduler.next() == Some(1) {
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
    if pages > 0 {
        paint(info);
    }
    serial(b"INFO executive monitor ready; press ? for commands\n");
    loop {
        let key = unsafe { hal_serial_read_byte() };
        match key {
 63=>serial(b"? help | m memory | l boot log | s scheduler | a ACPI | v video | p PCI inventory | d disk probe | q halt\n"),
 109=>{serial(b"Conventional pages: ");decimal(pages);serial(b"\n");},
 108=>{let mut buf=[0u8;256];if let Ok(node)=fs.lookup(linwin_executive::vfs::InodeId(1),b"boot.log"){if let Ok(n)=fs.read(node,0,&mut buf){serial(&buf[..n]);serial(b"\n");}}},
 115=>{if let Some(id)=scheduler.next(){serial(b"Selected thread: ");decimal(id);serial(b"\n");}},
 97=>if let Some(a)=acpi {serial(b"ACPI XSDT: ");decimal(a.xsdt);serial(b"\n");}else{serial(b"ACPI unavailable\n");},
 118=>{serial(b"GOP: ");decimal(info.width as u64);serial(b"x");decimal(info.height as u64);serial(b" stride=");decimal(info.stride as u64);serial(b"\n");},
 112=>pci_inventory(),
 100=>{let mut sector=[0u8;512];let status=unsafe{hal_ata_read_sector(0,sector.as_mut_ptr())};if status==0{serial(b"ATA sector 0 read; boot signature: ");hex(u16::from_le_bytes([sector[510],sector[511]]) as u32);serial(b"\n");match linwin_executive::partition::mbr(&sector){Ok(parts)=>{for part in parts.iter().flatten(){serial(b"Partition type=");hex(part.kind as u32);serial(b" first=");decimal(part.first as u64);serial(b" sectors=");decimal(part.sectors as u64);serial(b"\n");}},Err(_)=>serial(b"Invalid or unsupported MBR\n")}}else{serial(b"ATA probe error: ");decimal(status as u64);serial(b"\n");}},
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
