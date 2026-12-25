use crate::Error;
#[derive(Clone,Copy)]pub struct Entry{pub ip:[u8;4],pub mac:[u8;6],pub expires:u64}
pub struct Cache<const N:usize>{entries:[Option<Entry>;N]}
impl<const N:usize> Cache<N>{pub const fn new()->Self{Self{entries:[None;N]}}pub fn lookup(&self,ip:[u8;4],now:u64)->Option<[u8;6]>{self.entries.iter().flatten().find(|e|e.ip==ip&&e.expires>now).map(|e|e.mac)}pub fn insert(&mut self,e:Entry,now:u64)->Result<(),Error>{if e.expires<=now||e.mac[0]&1!=0||e.mac==[0;6]{return Err(Error::Invalid)}let i=self.entries.iter().position(|v|v.map_or(false,|v|v.ip==e.ip)).or_else(||self.entries.iter().position(|v|v.map_or(true,|v|v.expires<=now))).ok_or(Error::Full)?;self.entries[i]=Some(e);Ok(())}}
