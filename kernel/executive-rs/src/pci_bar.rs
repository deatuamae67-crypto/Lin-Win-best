use crate::Error;
pub enum Bar{Io(u32),Memory(u64)}
pub fn decode(low:u32,high:Option<u32>)->Result<Bar,Error>{if low==0||low==u32::MAX{return Err(Error::Invalid)}if low&1!=0{return Ok(Bar::Io(low&!3))}match (low>>1)&3{0=>Ok(Bar::Memory(u64::from(low&!15))),2=>Ok(Bar::Memory((u64::from(high.ok_or(Error::Invalid)?)<<32)|u64::from(low&!15))),_=>Err(Error::Invalid)}}
