use crate::Error;
#[repr(C)]
pub struct BlockDeviceGrant{pub mmio_base:u64,pub mmio_size:u64,pub irq_line:u32,pub reserved:u32}
impl BlockDeviceGrant{pub fn permits(&self,addr:u64,len:u64)->bool{
 len>0&&addr>=self.mmio_base&&addr.checked_add(len).zip(self.mmio_base.checked_add(self.mmio_size)).map_or(false,|(a,b)|a<=b)
}}
pub trait BlockDriver{
 fn read_sector(&self,lba:u64,out:&mut[u8;512])->Result<(),Error>;
 fn write_sector(&mut self,lba:u64,data:&[u8;512])->Result<(),Error>;
}
