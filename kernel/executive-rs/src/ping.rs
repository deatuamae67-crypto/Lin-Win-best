use crate::{Error,ethernet,packet,icmp,ipv4_tx,ethernet_tx};
pub fn reply(frame:&[u8],local_mac:[u8;6],local_ip:[u8;4],scratch:&mut[u8],packet_out:&mut[u8],out:&mut[u8])->Result<usize,Error>{
 let eth=ethernet::parse(frame)?;if eth.protocol!=0x0800||eth.destination!=local_mac||eth.vlan.is_some(){return Err(Error::Invalid)}
 let ip=packet::ipv4(eth.payload)?;if ip.destination!=local_ip||ip.protocol!=1||ip.source==[0;4]||ip.source[0]>=224{return Err(Error::Invalid)}
 let n=icmp::echo_reply(ip.payload,scratch)?;let m=ipv4_tx::encode(local_ip,ip.source,1,&scratch[..n],packet_out)?;
 ethernet_tx::encode(local_mac,eth.source,0x0800,&packet_out[..m],out)
}
