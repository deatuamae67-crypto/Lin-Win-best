use crate::Error;
pub fn check(mode:u16,owner:u32,group:u32,uid:u32,groups:&[u32],requested:u8)->Result<(),Error>{if requested==0||requested&!7!=0{return Err(Error::Invalid)}let bits=if uid==owner{(mode>>6)&7}else if groups.contains(&group){(mode>>3)&7}else{mode&7};if bits&u16::from(requested)==u16::from(requested){Ok(())}else{Err(Error::Denied)}}
