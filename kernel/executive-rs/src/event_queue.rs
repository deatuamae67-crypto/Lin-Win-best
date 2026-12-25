use crate::Error;
pub struct Queue<T:Copy,const N:usize>{slots:[Option<T>;N],head:usize,len:usize}
impl<T:Copy,const N:usize> Queue<T,N>{pub const fn new()->Self{Self{slots:[None;N],head:0,len:0}}pub fn push(&mut self,v:T)->Result<(),Error>{if self.len==N{return Err(Error::Full)}self.slots[(self.head+self.len)%N]=Some(v);self.len+=1;Ok(())}pub fn pop(&mut self)->Option<T>{if self.len==0{return None}let v=self.slots[self.head].take();self.head=(self.head+1)%N;self.len-=1;v}}
