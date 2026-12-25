use crate::Error;
pub struct Geometry{pub cluster_bytes:u32,pub sectors:u64,pub mft_cluster:u64}
pub fn parse(b:&[u8;512])->Result<Geometry,Error>{if &b[3..11]!=b"NTFS    "||b[510..]!=[85,170]{return Err(Error::Invalid)}let s=u16::from_le_bytes([b[11],b[12]]) as u32;let c=b[13] as u32;let sectors=u64::from_le_bytes(b[40..48].try_into().unwrap());let mft=u64::from_le_bytes(b[48..56].try_into().unwrap());if !matches!(s,512|1024|2048|4096)||!c.is_power_of_two()||c>128||mft>=sectors/u64::from(c){return Err(Error::Invalid)}Ok(Geometry{cluster_bytes:s*c,sectors,mft_cluster:mft})}
