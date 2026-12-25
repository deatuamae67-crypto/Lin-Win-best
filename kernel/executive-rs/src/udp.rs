use crate::Error;
pub struct Datagram<'a>{pub source:u16,pub destination:u16,pub payload:&'a[u8]}
pub fn parse(b:&[u8])->Result<Datagram<'_>,Error>{
 if b.len()<8{return Err(Error::Invalid)}let n=u16::from_be_bytes([b[4],b[5]]) as usize;
 if n<8||n!=b.len(){return Err(Error::Invalid)}
 Ok(Datagram{source:u16::from_be_bytes([b[0],b[1]]),destination:u16::from_be_bytes([b[2],b[3]]),payload:&b[8..]})
}
