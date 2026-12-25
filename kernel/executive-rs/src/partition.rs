use crate::Error;
#[derive(Clone,Copy,Debug)]
pub struct Partition{pub kind:u8,pub first:u32,pub sectors:u32}
pub fn mbr(b:&[u8;512])->Result<[Option<Partition>;4],Error>{
 if b[510]!=0x55||b[511]!=0xaa{return Err(Error::Invalid)}
 let mut result:[Option<Partition>;4]=[None;4];
 for i in 0..4{let e=&b[446+i*16..462+i*16];
 let first=u32::from_le_bytes(e[8..12].try_into().map_err(|_|Error::Invalid)?);
 let sectors=u32::from_le_bytes(e[12..16].try_into().map_err(|_|Error::Invalid)?);
 if e[4]==0{if first!=0||sectors!=0{return Err(Error::Invalid)}continue}
 if !matches!(e[0],0|128)||first==0||sectors==0||first.checked_add(sectors).is_none(){return Err(Error::Invalid)}
 for old in result.iter().flatten(){if first<old.first+old.sectors&&old.first<first+sectors{return Err(Error::Invalid)}}
 result[i]=Some(Partition{kind:e[4],first,sectors});
 }Ok(result)
}
