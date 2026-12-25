use crate::Error;
pub struct Arp{pub operation:u16,pub sender_mac:[u8;6],pub sender_ip:[u8;4],pub target_mac:[u8;6],pub target_ip:[u8;4]}
pub fn parse(b:&[u8])->Result<Arp,Error>{
 if b.len()<28||b[..6]!=[0,1,8,0,6,4]{return Err(Error::Invalid)}
 let operation=u16::from_be_bytes([b[6],b[7]]);if !matches!(operation,1|2){return Err(Error::Invalid)}
 Ok(Arp{operation,sender_mac:b[8..14].try_into().unwrap(),sender_ip:b[14..18].try_into().unwrap(),target_mac:b[18..24].try_into().unwrap(),target_ip:b[24..28].try_into().unwrap()})
}
