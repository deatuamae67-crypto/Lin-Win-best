use crate::Error;
#[derive(Clone,Copy)]pub struct Route{pub network:u32,pub prefix:u8,pub gateway:u32}
pub fn lookup(routes:&[Route],ip:u32)->Result<Route,Error>{let mut best:Option<Route>=None;for &r in routes{if r.prefix>32{return Err(Error::Invalid)}let mask=if r.prefix==0{0}else{u32::MAX<<(32-r.prefix)};if r.network&!mask!=0{return Err(Error::Invalid)}if ip&mask==r.network&&best.map_or(true,|v|r.prefix>v.prefix){best=Some(r)}}best.ok_or(Error::Empty)}
