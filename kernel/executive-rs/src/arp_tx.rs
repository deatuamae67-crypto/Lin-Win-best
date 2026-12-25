use crate::{Error,arp,ethernet,ethernet_tx};
pub fn reply(frame:&[u8],mac:[u8;6],ip:[u8;4],out:&mut[u8])->Result<usize,Error>{
 let e=ethernet::parse(frame)?;if e.protocol!=0x0806||e.vlan.is_some()||(e.destination!=mac&&e.destination!=[255;6]){return Err(Error::Invalid)}
 let a=arp::parse(e.payload)?;if a.operation!=1||a.target_ip!=ip||a.sender_mac!=e.source{return Err(Error::Invalid)}
 let mut b=[0u8;28];b[..8].copy_from_slice(&[0,1,8,0,6,4,0,2]);b[8..14].copy_from_slice(&mac);b[14..18].copy_from_slice(&ip);b[18..24].copy_from_slice(&a.sender_mac);b[24..28].copy_from_slice(&a.sender_ip);ethernet_tx::encode(mac,a.sender_mac,0x0806,&b,out)
}
