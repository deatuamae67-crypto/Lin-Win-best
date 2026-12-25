//! Short-name FAT directory entry decoding, not directory traversal.
use crate::Error;
pub struct Entry{pub name:[u8;11],pub attributes:u8,pub cluster:u32,pub size:u32}
pub fn parse(b:&[u8;32])->Result<Option<Entry>,Error>{
 if b[0]==0||b[0]==0xe5||b[11]==15||b[11]&8!=0{return Ok(None)}
 let cluster=(u32::from(u16::from_le_bytes([b[20],b[21]]))<<16)|u32::from(u16::from_le_bytes([b[26],b[27]]));
 let size=u32::from_le_bytes(b[28..32].try_into().unwrap());
 if cluster>=0x0ffffff0||(size>0&&cluster<2){return Err(Error::Invalid)}
 Ok(Some(Entry{name:b[..11].try_into().unwrap(),attributes:b[11],cluster,size}))
}
