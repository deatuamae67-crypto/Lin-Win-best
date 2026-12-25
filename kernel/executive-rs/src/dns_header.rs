use crate::Error;
pub struct Header{pub id:u16,pub flags:u16,pub questions:u16,pub answers:u16}
pub fn parse(b:&[u8])->Result<Header,Error>{if b.len()<12{return Err(Error::Invalid)}let w=|i:usize|u16::from_be_bytes([b[i],b[i+1]]);Ok(Header{id:w(0),flags:w(2),questions:w(4),answers:w(6)})}
