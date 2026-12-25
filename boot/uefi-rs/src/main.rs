#![no_std]
#![no_main]
use core::ffi::c_void;
use linwin_executive::{Table,READ,boot::{BootInfo,BOOT_MAGIC}};
type Status=usize;
#[repr(C)]
struct Header { signature:u64,revision:u32,size:u32,crc:u32,reserved:u32 }
#[repr(C)]
struct Console { reset:usize, output:unsafe extern "efiapi" fn(*mut Console,*const u16)->Status }
#[repr(C)]
pub struct SystemTable { header:Header, vendor:*const u16, revision:u32, input_handle:*mut c_void,input:*mut c_void,output_handle:*mut c_void,output:*mut Console, error_handle:*mut c_void,error:*mut Console,runtime:*mut c_void,boot:*mut BootServices }
#[repr(C)]
struct BootServices { header:Header, raise_tpl:usize,restore_tpl:usize,allocate_pages:usize,free_pages:usize,get_memory_map:unsafe extern "efiapi" fn(*mut usize,*mut u8,*mut usize,*mut usize,*mut u32)->Status, before_exit:[usize;21], exit_boot_services:unsafe extern "efiapi" fn(*mut c_void,usize)->Status }
#[repr(align(8))]
struct Map([u8;65536]);
#[no_mangle]
pub extern "efiapi" fn efi_main(image:*mut c_void, system:*mut SystemTable)->Status {
 const ERROR:usize=1usize<<(usize::BITS-1);
 if system.is_null(){return ERROR|2}
 // Firmware owns the system table and console for the lifetime of this application.
 let console=unsafe{(*system).output};
 if console.is_null(){return ERROR|2}
 let mut table=Table::<8>::new();
 let h=match table.insert(1,READ){Ok(h)=>h,Err(_)=>return ERROR|7};
 if table.resolve(h,READ)!=Ok(1){return ERROR|7}
 // SAFETY: firmware provides the boot services table until ExitBootServices.
 let boot=unsafe{(*system).boot};
 if boot.is_null(){return ERROR|2}
 serial_init();
 let mut map=Map([0;65536]);let mut bytes=map.0.len();let mut key=0;let mut stride=0;let mut version=0;
 // SAFETY: buffer is aligned and writable for bytes; output arguments are valid.
 let status=unsafe{((*boot).get_memory_map)(&mut bytes,map.0.as_mut_ptr(),&mut key,&mut stride,&mut version)};
 if status!=0{return status}
 if bytes>map.0.len()||stride>u32::MAX as usize{return ERROR|2}
 let info=BootInfo{magic:BOOT_MAGIC,version:1,size:core::mem::size_of::<BootInfo>() as u32,memory_map:map.0.as_ptr() as u64,memory_map_bytes:bytes as u64,descriptor_bytes:stride as u32,descriptor_version:version,framebuffer:0,framebuffer_bytes:0,width:0,height:0,stride:0,pixel_format:0};
 if !info.valid(){return ERROR|2}
 let mut message=[0u16;96];
 for (i,b) in b"Lin-Win v0.1 development: Executive and memory map validated.\r\n".iter().enumerate(){message[i]=*b as u16;}
 // OutputString consumes a NUL-terminated UTF-16 buffer synchronously.
 unsafe{((*console).output)(console,message.as_ptr())};
 for _ in 0..4 {
 bytes=map.0.len();
 // SAFETY: firmware table and aligned map buffer remain valid during handover.
 let status=unsafe{((*boot).get_memory_map)(&mut bytes,map.0.as_mut_ptr(),&mut key,&mut stride,&mut version)};
 if status!=0 {serial(b"ERROR memory map\n");halt()}
 if bytes>map.0.len()||stride<40||bytes%stride!=0 {halt()}
 // SAFETY: no intervening firmware calls; key belongs to the current map.
 let status=unsafe{((*boot).exit_boot_services)(image,key)};
 if status==0 {serial(b"INFO Lin-Win: ExitBootServices complete\n");halt()}
 if status!=(ERROR|2) {halt()}
 }
 halt()
}
#[panic_handler]
fn panic(_: &core::panic::PanicInfo)->!{serial(b"PANIC\n");halt()}

fn out(port:u16,value:u8){ // SAFETY: privileged x86 UEFI execution; legacy UART ports only.
 unsafe{core::arch::asm!("out dx, al",in("dx")port,in("al")value,options(nomem,nostack,preserves_flags))}
}
fn serial_init(){out(0x3f9,0);out(0x3fb,128);out(0x3f8,3);out(0x3f9,0);out(0x3fb,3);out(0x3fa,199);out(0x3fc,3);}
fn serial(bytes:&[u8]){for &b in bytes{for _ in 0..100000{let v:u8;
 // SAFETY: read UART line status at fixed legacy port.
 unsafe{core::arch::asm!("in al, dx",in("dx")0x3fdu16,out("al")v,options(nomem,nostack,preserves_flags))}
 if v&32!=0{out(0x3f8,b);break}
}}}
fn halt()->!{loop{
 // SAFETY: terminal privileged boot state; no firmware calls after exit.
 unsafe{core::arch::asm!("cli; hlt",options(nomem,nostack))}
}}
