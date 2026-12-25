use crate::Error;
pub struct Ipv4<'a>{pub source:[u8;4],pub destination:[u8;4],pub protocol:u8,pub payload:&'a[u8]}
pub fn checksum(b:&[u8])->u16{let mut sum=0u32;for c in b.chunks(2){sum+=u16::from_be_bytes([c[0],*c.get(1).unwrap_or(&0)]) as u32;sum=(sum&65535)+(sum>>16);}!(sum as u16)}
pub fn ipv4(b:&[u8])->Result<Ipv4<'_>,Error>{
 if b.len()<20||b[0]>>4!=4{return Err(Error::Invalid)}
 let h=(b[0]&15) as usize*4;let n=u16::from_be_bytes([b[2],b[3]]) as usize;
 if h<20||n<h||n>b.len()||checksum(&b[..h])!=0||u16::from_be_bytes([b[6],b[7]])&0x3fff!=0{return Err(Error::Invalid)}
 Ok(Ipv4{source:b[12..16].try_into().map_err(|_|Error::Invalid)?,destination:b[16..20].try_into().map_err(|_|Error::Invalid)?,protocol:b[9],payload:&b[h..n]})
}
