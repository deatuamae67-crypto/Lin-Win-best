use crate::Error;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct InodeId(pub u64);
pub trait NeutralFs{
 fn lookup(&self,parent:InodeId,name:&[u8])->Result<InodeId,Error>;
 fn read(&self,node:InodeId,offset:u64,out:&mut[u8])->Result<usize,Error>;
 fn write(&mut self,node:InodeId,offset:u64,data:&[u8])->Result<usize,Error>;
}
pub fn valid_component(name:&[u8])->bool{
 !name.is_empty()&&name.len()<=255&&name!=b"."&&name!=b".."&&!name.iter().any(|b|matches!(*b,0|b'/'|b'\\'))
}
