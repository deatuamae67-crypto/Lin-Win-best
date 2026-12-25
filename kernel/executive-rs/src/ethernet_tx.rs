use crate::Error;
pub fn encode(src:[u8;6],dst:[u8;6],protocol:u16,payload:&[u8],out:&mut[u8])->Result<usize,Error>{
 if protocol<1536||payload.len()>1500{return Err(Error::Invalid)}
 let n=(14+payload.len()).max(60);let b=out.get_mut(..n).ok_or(Error::Full)?;b.fill(0);b[..6].copy_from_slice(&dst);b[6..12].copy_from_slice(&src);b[12..14].copy_from_slice(&protocol.to_be_bytes());b[14..14+payload.len()].copy_from_slice(payload);Ok(n)
}
