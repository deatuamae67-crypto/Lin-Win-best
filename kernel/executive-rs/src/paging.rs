use crate::Error;
pub fn page_entry(physical:u64,writable:bool,executable:bool,user:bool)->Result<u64,Error>{
 const MASK:u64=0x000f_ffff_ffff_f000;
 if physical & !MASK!=0 || writable&&executable{return Err(Error::Invalid)}
 Ok(physical|1|if writable{2}else{0}|if user{4}else{0}|if executable{0}else{1u64<<63})
}
