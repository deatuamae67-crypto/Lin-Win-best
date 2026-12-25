use crate::Error;
pub fn pages(start:u64,len:u64)->Result<u64,Error>{if len==0{return Err(Error::Invalid)}let end=start.checked_add(len-1).ok_or(Error::Invalid)?;Ok((end>>12)-(start>>12)+1)}
#[test]fn crossing(){assert_eq!(pages(4095,2),Ok(2));assert_eq!(pages(u64::MAX,2),Err(Error::Invalid));}