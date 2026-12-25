use crate::Error;
pub fn validate(b:&[u8])->Result<&[u8],Error>{if b.len()<36{return Err(Error::Invalid)}let n=u32::from_le_bytes(b[4..8].try_into().unwrap()) as usize;if n<36{return Err(Error::Invalid)}let t=b.get(..n).ok_or(Error::Invalid)?;if t.iter().fold(0u8,|a,v|a.wrapping_add(*v))!=0{return Err(Error::Invalid)}Ok(t)}
