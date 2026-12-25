use crate::Error;
pub fn mix(a:&[i16],b:&[i16],out:&mut[i16])->Result<(),Error>{if a.len()!=b.len()||a.len()!=out.len(){return Err(Error::Invalid)}for ((x,y),z) in a.iter().zip(b).zip(out){*z=x.saturating_add(*y)}Ok(())}
