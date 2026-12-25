use crate::Error;
pub fn divisor(hz:u32)->Result<u16,Error>{if hz==0{return Err(Error::Invalid)}let d=(1193182u64+u64::from(hz)/2)/u64::from(hz);if d==0||d>65536{return Err(Error::Invalid)}Ok(d as u16)}
#[test]fn timer(){assert_eq!(divisor(100),Ok(11932));assert_eq!(divisor(0),Err(Error::Invalid));}