use crate::{Error,packet::checksum};
pub fn encode(src:[u8;4],dst:[u8;4],protocol:u8,payload:&[u8],out:&mut[u8])->Result<usize,Error>{
 let n=20usize.checked_add(payload.len()).filter(|n|*n<=65535).ok_or(Error::Invalid)?;
 let b=out.get_mut(..n).ok_or(Error::Full)?;b[..20].fill(0);b[0]=0x45;b[2..4].copy_from_slice(&(n as u16).to_be_bytes());b[6]=0x40;b[8]=64;b[9]=protocol;b[12..16].copy_from_slice(&src);b[16..20].copy_from_slice(&dst);let c=checksum(&b[..20]);b[10..12].copy_from_slice(&c.to_be_bytes());b[20..].copy_from_slice(payload);Ok(n)
}
