//! Connect Ethernet, IPv4 and transport validation; no physical NIC required.
use crate::{Error,ethernet,packet,tcp,udp};
pub enum Transport<'a>{Tcp(tcp::Segment<'a>),Udp(udp::Datagram<'a>),Other(u8,&'a[u8])}
fn valid_checksum(src:[u8;4],dst:[u8;4],proto:u8,b:&[u8])->bool{
 if b.len()>65535{return false}
 let mut sum=0u32;
 for c in src.chunks_exact(2).chain(dst.chunks_exact(2)){sum+=u16::from_be_bytes([c[0],c[1]]) as u32;}
 sum+=proto as u32+b.len() as u32;
 for c in b.chunks(2){sum+=u16::from_be_bytes([c[0],*c.get(1).unwrap_or(&0)]) as u32;sum=(sum&65535)+(sum>>16);}
 while sum>>16!=0{sum=(sum&65535)+(sum>>16)}sum==65535
}
pub fn receive(frame:&[u8])->Result<Transport<'_>,Error>{
 let eth=ethernet::parse(frame)?;if eth.protocol!=0x0800{return Err(Error::Invalid)}
 let ip=packet::ipv4(eth.payload)?;
 match ip.protocol{
 6=>{let s=tcp::parse(ip.payload)?;if !valid_checksum(ip.source,ip.destination,6,ip.payload){return Err(Error::Invalid)}Ok(Transport::Tcp(s))},
 17=>{let d=udp::parse(ip.payload)?;if ip.payload[6..8]!=[0,0]&&!valid_checksum(ip.source,ip.destination,17,ip.payload){return Err(Error::Invalid)}Ok(Transport::Udp(d))},
 n=>Ok(Transport::Other(n,ip.payload))
 }
}
