use crate::Error;
pub fn negotiate(offered:u64,required:u64,supported:u64)->Result<u64,Error>{if required&!offered!=0||required&!supported!=0{return Err(Error::Denied)}Ok(offered&supported)}
