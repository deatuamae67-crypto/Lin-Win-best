#![no_std]
#![no_main]
use core::ffi::c_void;
use linwin_executive::{Table,READ};
type Status=usize;
#[repr(C)]
struct Header { signature:u64,revision:u32,size:u32,crc:u32,reserved:u32 }
#[repr(C)]
struct Console { reset:usize, output:unsafe extern "efiapi" fn(*mut Console,*const u16)->Status }
#[repr(C)]
pub struct SystemTable { header:Header, vendor:*const u16, revision:u32, input_handle:*mut c_void,input:*mut c_void,output_handle:*mut c_void,output:*mut Console }
#[no_mangle]
pub extern "efiapi" fn efi_main(_image:*mut c_void, system:*mut SystemTable)->Status {
 const ERROR:usize=1usize<<(usize::BITS-1);
 if system.is_null(){return ERROR|2}
 // Firmware owns the system table and console for the lifetime of this application.
 let console=unsafe{(*system).output};
 if console.is_null(){return ERROR|2}
 let mut table=Table::<8>::new();
 let h=match table.insert(1,READ){Ok(h)=>h,Err(_)=>return ERROR|7};
 if table.resolve(h,READ)!=Ok(1){return ERROR|7}
 let mut message=[0u16;96];
 for (i,b) in b"Lin-Win v0.1 development: Rust executive initialized.\r\n".iter().enumerate(){message[i]=*b as u16;}
 // OutputString consumes a NUL-terminated UTF-16 buffer synchronously.
 unsafe{((*console).output)(console,message.as_ptr())}
}
#[panic_handler]
fn panic(_: &core::panic::PanicInfo)->!{loop{core::hint::spin_loop()}}
