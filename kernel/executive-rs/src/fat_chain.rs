use crate::Error;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Link{Next(u32),End}
pub fn decode(raw:u32,clusters:u32)->Result<Link,Error>{
 let v=raw&0x0fffffff;if v>=0x0ffffff8{return Ok(Link::End)}
 if v<2||v>=0x0ffffff0||v-2>=clusters{return Err(Error::Invalid)}Ok(Link::Next(v))
}
pub fn walk(start:u32,clusters:u32,mut read:impl FnMut(u32)->Result<u32,Error>,mut visit:impl FnMut(u32)->Result<(),Error>)->Result<(),Error>{
 let mut c=start;for _ in 0..clusters{if c<2||c-2>=clusters{return Err(Error::Invalid)}visit(c)?;match decode(read(c)?,clusters)?{Link::End=>return Ok(()),Link::Next(n)=>c=n}}Err(Error::Invalid)
}
