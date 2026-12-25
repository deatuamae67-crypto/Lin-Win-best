use crate::{Error,drivers::BlockDriver};
pub struct RamDisk<const N:usize>{blocks:[[u8;512];N]}
impl<const N:usize> RamDisk<N>{pub const fn new()->Self{Self{blocks:[[0;512];N]}}}
impl<const N:usize> BlockDriver for RamDisk<N>{
 fn read_sector(&self,lba:u64,out:&mut[u8;512])->Result<(),Error>{let i=usize::try_from(lba).map_err(|_|Error::Invalid)?;*out=*self.blocks.get(i).ok_or(Error::Invalid)?;Ok(())}
 fn write_sector(&mut self,lba:u64,data:&[u8;512])->Result<(),Error>{let i=usize::try_from(lba).map_err(|_|Error::Invalid)?;*self.blocks.get_mut(i).ok_or(Error::Invalid)?=*data;Ok(())}
}
