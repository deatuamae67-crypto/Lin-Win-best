//! Firmware-independent boot contract. Physical addresses are not dereferenced here.
pub const BOOT_MAGIC:u64=0x4c494e57494e3031;
#[repr(C)]
#[derive(Clone,Copy)]
pub struct BootInfo {
 pub magic:u64,pub version:u32,pub size:u32,
 pub memory_map:u64,pub memory_map_bytes:u64,pub descriptor_bytes:u32,pub descriptor_version:u32,
 pub framebuffer:u64,pub framebuffer_bytes:u64,pub width:u32,pub height:u32,pub stride:u32,pub pixel_format:u32,
}
impl BootInfo {
 pub fn valid(&self)->bool {
  self.magic==BOOT_MAGIC && self.version==1 &&
  self.size as usize==core::mem::size_of::<Self>() &&
  self.memory_map!=0 && self.descriptor_bytes>=40 &&
  self.memory_map_bytes!=0 && self.memory_map_bytes%u64::from(self.descriptor_bytes)==0 &&
  self.memory_map.checked_add(self.memory_map_bytes).is_some() &&
  (if self.framebuffer==0 {self.framebuffer_bytes==0 && self.width==0 && self.height==0 && self.stride==0}
   else {self.width>0 && self.height>0 && self.stride>=self.width && self.pixel_format<=1 &&
    u64::from(self.stride).checked_mul(u64::from(self.height)).and_then(|n|n.checked_mul(4)).map_or(false,|n|n<=self.framebuffer_bytes) &&
    self.framebuffer.checked_add(self.framebuffer_bytes).is_some()})
 }
}
