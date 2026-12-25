use crate::Error;
pub fn command(cid:u16,ns:u32,lba:u64,count:u16,prp:u64)->Result<[u32;16],Error>{if ns==0||count==0||prp==0||prp%4096!=0||lba.checked_add(u64::from(count)).is_none(){return Err(Error::Invalid)}let mut c=[0;16];c[0]=2|(u32::from(cid)<<16);c[1]=ns;c[6]=prp as u32;c[7]=(prp>>32) as u32;c[10]=lba as u32;c[11]=(lba>>32) as u32;c[12]=u32::from(count-1);Ok(c)}
