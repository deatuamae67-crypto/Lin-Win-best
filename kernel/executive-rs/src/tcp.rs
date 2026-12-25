//! Structural TCP segment parsing; no connection state or checksum verification.
use crate::Error;
pub struct Segment<'a>{pub source:u16,pub destination:u16,pub sequence:u32,pub acknowledgement:u32,pub flags:u8,pub window:u16,pub payload:&'a[u8]}
pub fn parse(b:&[u8])->Result<Segment<'_>,Error>{
 if b.len()<20{return Err(Error::Invalid)}
 let h=(b[12]>>4) as usize*4;if h<20||h>b.len(){return Err(Error::Invalid)}
 Ok(Segment{source:u16::from_be_bytes([b[0],b[1]]),destination:u16::from_be_bytes([b[2],b[3]]),sequence:u32::from_be_bytes(b[4..8].try_into().unwrap()),acknowledgement:u32::from_be_bytes(b[8..12].try_into().unwrap()),flags:b[13],window:u16::from_be_bytes([b[14],b[15]]),payload:&b[h..]})
}
