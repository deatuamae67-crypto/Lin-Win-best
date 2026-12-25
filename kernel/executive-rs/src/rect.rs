#[derive(Clone,Copy)]pub struct Rect{pub x:u32,pub y:u32,pub w:u32,pub h:u32}
impl Rect{pub fn intersect(self,b:Self)->Option<Self>{let x=self.x.max(b.x);let y=self.y.max(b.y);let r=self.x.checked_add(self.w)?.min(b.x.checked_add(b.w)?);let t=self.y.checked_add(self.h)?.min(b.y.checked_add(b.h)?);if r<=x||t<=y{return None}Some(Self{x,y,w:r-x,h:t-y})}}
