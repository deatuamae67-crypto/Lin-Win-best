use crate::Error;
pub const PAGE_SIZE:u64=4096;
// All frames begin unavailable. Only trusted, verified usable ranges may be admitted.
pub struct Pmm<const N:usize>{usable:[bool;N],allocated:[bool;N],base:u64}
impl<const N:usize>Pmm<N>{
 pub fn new(base:u64)->Result<Self,Error>{
 if base==0||base%PAGE_SIZE!=0|| (N as u64).checked_mul(PAGE_SIZE).and_then(|n|base.checked_add(n)).is_none(){return Err(Error::Invalid)}
 Ok(Self{usable:[false;N],allocated:[false;N],base})
 }
 pub fn admit(&mut self,start:usize,count:usize)->Result<(),Error>{
 let end=start.checked_add(count).filter(|e|*e<=N).ok_or(Error::Invalid)?;
 if self.usable[start..end].iter().any(|v|*v){return Err(Error::Invalid)}
 self.usable[start..end].fill(true);Ok(())
 }
 pub fn alloc(&mut self)->Result<u64,Error>{
 for i in 0..N{if self.usable[i]&&!self.allocated[i]{self.allocated[i]=true;return Ok(self.base+i as u64*PAGE_SIZE)}}Err(Error::Full)
 }
 pub fn free(&mut self,addr:u64)->Result<(),Error>{
 let delta=addr.checked_sub(self.base).ok_or(Error::Invalid)?;
 if delta%PAGE_SIZE!=0||delta/PAGE_SIZE>=N as u64{return Err(Error::Invalid)}
 let i=(delta/PAGE_SIZE) as usize;
 if !self.allocated[i]{return Err(Error::Invalid)}self.allocated[i]=false;Ok(())
 }
}
