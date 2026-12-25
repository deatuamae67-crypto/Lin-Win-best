use crate::Error;
pub struct Surface<'a>{pixels:&'a mut[u32],width:usize,height:usize,stride:usize}
impl<'a> Surface<'a>{
 pub fn new(pixels:&'a mut[u32],width:usize,height:usize,stride:usize)->Result<Self,Error>{
 if width==0||height==0||stride<width||stride.checked_mul(height).map_or(true,|n|n>pixels.len()){return Err(Error::Invalid)}
 Ok(Self{pixels,width,height,stride})
 }
 pub fn fill_rect(&mut self,x:usize,y:usize,w:usize,h:usize,color:u32){
 let x0=x.min(self.width);let x1=x.saturating_add(w).min(self.width);
 for row in y.min(self.height)..y.saturating_add(h).min(self.height){
 let start=row*self.stride;self.pixels[start+x0..start+x1].fill(color);
 }
 }
}
