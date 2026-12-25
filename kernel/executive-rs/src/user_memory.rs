use crate::Error;
#[derive(Clone,Copy)]
pub struct Region{pub start:u64,pub len:u64,pub writable:bool}
pub fn validate(regions:&[Region],address:u64,len:u64,write:bool)->Result<(),Error>{
 if len==0{return Ok(())}
 let end=address.checked_add(len).ok_or(Error::Invalid)?;
 if address<4096||end>0x0000_8000_0000_0000{return Err(Error::Denied)}
 if regions.iter().any(|r|address>=r.start&&r.start.checked_add(r.len).map_or(false,|e|end<=e)&&(!write||r.writable)){Ok(())}else{Err(Error::Denied)}
}
