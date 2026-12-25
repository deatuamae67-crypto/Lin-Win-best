use crate::{Error,vfs::{NeutralFs,InodeId,valid_component}};
#[derive(Clone,Copy)]
struct File<const B:usize>{used:bool,name:[u8;255],len:usize,data:[u8;B],size:usize}
pub struct MemFs<const N:usize,const B:usize>{files:[File<B>;N]}
impl<const N:usize,const B:usize> MemFs<N,B>{
 pub const fn new()->Self{Self{files:[File{used:false,name:[0;255],len:0,data:[0;B],size:0};N]}}
 pub fn create(&mut self,name:&[u8])->Result<InodeId,Error>{
 if !valid_component(name)||self.lookup(InodeId(1),name).is_ok(){return Err(Error::Invalid)}
 let (i,f)=self.files.iter_mut().enumerate().find(|(_,f)|!f.used).ok_or(Error::Full)?;
 f.name[..name.len()].copy_from_slice(name);f.len=name.len();f.used=true;Ok(InodeId(i as u64+2))
 }
 fn index(&self,node:InodeId)->Result<usize,Error>{
 let i=usize::try_from(node.0.checked_sub(2).ok_or(Error::Invalid)?).map_err(|_|Error::Invalid)?;
 if self.files.get(i).map_or(false,|f|f.used){Ok(i)}else{Err(Error::Invalid)}
 }
}
impl<const N:usize,const B:usize> NeutralFs for MemFs<N,B>{
 fn lookup(&self,parent:InodeId,name:&[u8])->Result<InodeId,Error>{
 if parent!=InodeId(1)||!valid_component(name){return Err(Error::Invalid)}
 self.files.iter().position(|f|f.used&& &f.name[..f.len]==name).map(|i|InodeId(i as u64+2)).ok_or(Error::Empty)
 }
 fn read(&self,node:InodeId,offset:u64,out:&mut[u8])->Result<usize,Error>{
 let f=&self.files[self.index(node)?];let start=usize::try_from(offset).map_err(|_|Error::Invalid)?;
 if start>=f.size{return Ok(0)}
 let n=out.len().min(f.size-start);out[..n].copy_from_slice(&f.data[start..start+n]);Ok(n)
 }
 fn write(&mut self,node:InodeId,offset:u64,data:&[u8])->Result<usize,Error>{
 let i=self.index(node)?;let start=usize::try_from(offset).map_err(|_|Error::Invalid)?;
 let end=start.checked_add(data.len()).filter(|e|*e<=B).ok_or(Error::Full)?;
 if data.is_empty(){return Ok(0)}
 let f=&mut self.files[i];f.data[start..end].copy_from_slice(data);f.size=f.size.max(end);Ok(data.len())
 }
}
