//! Ethernet II and single VLAN tag parsing.
use crate::Error;
pub struct Frame<'a>{pub destination:[u8;6],pub source:[u8;6],pub protocol:u16,pub vlan:Option<u16>,pub payload:&'a[u8]}
pub fn parse(b:&[u8])->Result<Frame<'_>,Error>{
 if b.len()<14{return Err(Error::Invalid)}
 let mut protocol=u16::from_be_bytes([b[12],b[13]]);let mut h=14;let mut vlan=None;
 if protocol==0x8100{if b.len()<18{return Err(Error::Invalid)}vlan=Some(u16::from_be_bytes([b[14],b[15]])&4095);protocol=u16::from_be_bytes([b[16],b[17]]);h=18;}
 if protocol<1536{return Err(Error::Invalid)}
 Ok(Frame{destination:b[..6].try_into().unwrap(),source:b[6..12].try_into().unwrap(),protocol,vlan,payload:&b[h..]})
}
