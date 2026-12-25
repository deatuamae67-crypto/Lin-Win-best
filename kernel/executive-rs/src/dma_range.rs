use crate::Error;
pub fn validate(base:u64,len:u64,mask:u64)->Result<(),Error>{if len==0||base.checked_add(len-1).map_or(true,|end|end>mask)||base>mask{return Err(Error::Invalid)}Ok(())}
#[test]fn boundary(){assert_eq!(validate(0xffff,2,0xffff),Err(Error::Invalid));}