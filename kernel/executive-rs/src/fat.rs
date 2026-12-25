use crate::Error;
pub struct Fat32{pub sectors_per_cluster:u32,pub fat_start:u32,pub data_start:u32,pub root:u32,pub clusters:u32}
pub fn parse(b:&[u8;512],limit:u32)->Result<Fat32,Error>{
 let w=|i|u16::from_le_bytes([b[i],b[i+1]]);
 let d=|i|u32::from_le_bytes([b[i],b[i+1],b[i+2],b[i+3]]);
 let spc=b[13] as u32;let reserved=w(14) as u32;let fats=b[16] as u32;let fat=d(36);let total=d(32);let root=d(44);
 if b[510]!=85||b[511]!=170||w(11)!=512||!spc.is_power_of_two()||spc>128||reserved==0||!(1..=2).contains(&fats)||w(17)!=0||w(19)!=0||w(22)!=0||fat==0||total>limit{return Err(Error::Invalid)}
 let data=reserved.checked_add(fats.checked_mul(fat).ok_or(Error::Invalid)?).ok_or(Error::Invalid)?;
 let clusters=total.checked_sub(data).ok_or(Error::Invalid)?/spc;
 if !(65525..0x0ffffff5).contains(&clusters)||root<2||root>=clusters+2||u64::from(fat)*128<u64::from(clusters)+2{return Err(Error::Invalid)}
 Ok(Fat32{sectors_per_cluster:spc,fat_start:reserved,data_start:data,root,clusters})
}
impl Fat32{pub fn cluster_sector(&self,c:u32)->Result<u32,Error>{if c<2||c>=self.clusters+2{return Err(Error::Invalid)}self.data_start.checked_add((c-2).checked_mul(self.sectors_per_cluster).ok_or(Error::Invalid)?).ok_or(Error::Invalid)}}
