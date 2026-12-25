use crate::Error;
#[derive(Clone,Copy)]
pub struct Window{pub id:u64,pub x:u32,pub y:u32,pub width:u32,pub height:u32}
pub struct Desktop<const N:usize>{slots:[Option<Window>;N]}
impl<const N:usize> Desktop<N>{
 pub const fn new()->Self{Self{slots:[None;N]}}
 pub fn add(&mut self,w:Window)->Result<(),Error>{
 if w.id==0||w.width==0||w.height==0||w.x.checked_add(w.width).is_none()||w.y.checked_add(w.height).is_none()||self.slots.iter().flatten().any(|v|v.id==w.id){return Err(Error::Invalid)}
 *self.slots.iter_mut().find(|v|v.is_none()).ok_or(Error::Full)?=Some(w);Ok(())
 }
 pub fn hit(&self,x:u32,y:u32)->Option<u64>{self.slots.iter().rev().flatten().find(|w|x>=w.x&&y>=w.y&&x-w.x<w.width&&y-w.y<w.height).map(|w|w.id)}
 pub fn close(&mut self,id:u64)->Result<(),Error>{*self.slots.iter_mut().find(|v|v.map_or(false,|w|w.id==id)).ok_or(Error::Invalid)?=None;Ok(())}
}
