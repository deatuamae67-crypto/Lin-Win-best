use crate::{Error,dns_name};
pub fn encode(id:u16,name:&str,out:&mut[u8])->Result<usize,Error>{let h=out.get_mut(..12).ok_or(Error::Full)?;h.fill(0);h[..2].copy_from_slice(&id.to_be_bytes());h[2]=1;h[5]=1;let n=12+dns_name::encode(name,&mut out[12..])?;out.get_mut(n..n+4).ok_or(Error::Full)?.copy_from_slice(&[0,1,0,1]);Ok(n+4)}
