use crate::Error;
pub struct Packet<'a>{pub source:[u8;16],pub destination:[u8;16],pub next:u8,pub payload:&'a[u8]}
pub fn parse(b:&[u8])->Result<Packet<'_>,Error>{if b.len()<40||b[0]>>4!=6{return Err(Error::Invalid)}let n=u16::from_be_bytes([b[4],b[5]]) as usize;Ok(Packet{source:b[8..24].try_into().unwrap(),destination:b[24..40].try_into().unwrap(),next:b[6],payload:b.get(40..40+n).ok_or(Error::Invalid)?})}
