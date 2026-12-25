use crate::Error;
pub fn read_header(sector:u64,bytes:usize)->Result<[u8;16],Error>{if bytes==0||bytes%512!=0||sector.checked_add((bytes/512) as u64).is_none(){return Err(Error::Invalid)}let mut h=[0;16];h[8..].copy_from_slice(&sector.to_le_bytes());Ok(h)}
