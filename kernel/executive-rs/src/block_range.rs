use crate::Error;
pub fn translate(start:u64,length:u64,offset:u64,count:u64)->Result<u64,Error>{if count==0||offset.checked_add(count).map_or(true,|e|e>length)||start.checked_add(length).is_none(){return Err(Error::Invalid)}start.checked_add(offset).ok_or(Error::Invalid)}
