use crate::Error;
#[derive(Clone,Copy,PartialEq,Eq)]
pub enum State{Ready,Running,Blocked,Terminated}
#[derive(Clone,Copy)]
pub struct Thread{pub id:u64,pub state:State}
pub struct RoundRobin<const N:usize>{slots:[Option<Thread>;N],current:Option<usize>}
impl<const N:usize> RoundRobin<N>{
 pub const fn new()->Self{Self{slots:[None;N],current:None}}
 pub fn add(&mut self,id:u64)->Result<(),Error>{
 if id==0||self.slots.iter().flatten().any(|t|t.id==id){return Err(Error::Invalid)}
 let slot=self.slots.iter_mut().find(|s|s.is_none()).ok_or(Error::Full)?;
 *slot=Some(Thread{id,state:State::Ready});Ok(())
 }
 pub fn next(&mut self)->Option<u64>{
 if N==0{return None}
 let start=self.current.map_or(0,|i|(i+1)%N);
 if let Some(i)=self.current.take(){if let Some(t)=self.slots[i].as_mut(){if t.state==State::Running{t.state=State::Ready}}}
 for step in 0..N{let i=(start+step)%N;if let Some(t)=self.slots[i].as_mut(){if t.state==State::Ready{t.state=State::Running;self.current=Some(i);return Some(t.id)}}}None
 }
}
