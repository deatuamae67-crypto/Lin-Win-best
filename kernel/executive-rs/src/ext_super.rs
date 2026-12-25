use crate::Error;
pub struct Geometry{pub block_bytes:u32,pub inodes:u32,pub incompat:u32}
pub fn parse(b:&[u8])->Result<Geometry,Error>{if b.len()<1024||b[56..58]!=[0x53,0xef]{return Err(Error::Invalid)}let d=|i:usize|u32::from_le_bytes(b[i..i+4].try_into().unwrap());let shift=d(24);if shift>6||d(0)==0{return Err(Error::Invalid)}Ok(Geometry{block_bytes:1024<<shift,inodes:d(0),incompat:d(96)})}
