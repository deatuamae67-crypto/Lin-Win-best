use crate::Error;
pub fn encode(base:u64,limit:u32)->Result<[u64;2],Error>{if !(103..=0xfffff).contains(&limit){return Err(Error::Invalid)}Ok([u64::from(limit&0xffff)|((base&0xffffff)<<16)|(0x89<<40)|(u64::from(limit&0xf0000)<<32)|((base&0xff000000)<<32),base>>32])}
#[test]fn minimum(){assert_eq!(encode(0,103).unwrap()[0],0x890000000067);}