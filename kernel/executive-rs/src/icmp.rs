use crate::{Error,packet::checksum};
pub fn echo_reply(request:&[u8],out:&mut[u8])->Result<usize,Error>{
 if request.len()<8||request[0]!=8||request[1]!=0||checksum(request)!=0{return Err(Error::Invalid)}
 let n=request.len();let b=out.get_mut(..n).ok_or(Error::Full)?;b.copy_from_slice(request);b[0]=0;b[2]=0;b[3]=0;let c=checksum(b).to_be_bytes();b[2..4].copy_from_slice(&c);Ok(n)
}
