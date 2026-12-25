use crate::Error;
pub fn config(bus:u8,device:u8,function:u8,offset:u8)->Result<u32,Error>{if device>=32||function>=8||offset&3!=0{return Err(Error::Invalid)}Ok(0x80000000|(u32::from(bus)<<16)|(u32::from(device)<<11)|(u32::from(function)<<8)|u32::from(offset))}
#[test]fn address(){assert_eq!(config(1,2,3,4),Ok(0x80011304));}