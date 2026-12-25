use crate::Error;
pub fn indices(address:u64)->Result<[usize;4],Error>{let high=address>>47;if high!=0&&high!=0x1ffff{return Err(Error::Invalid)}Ok([((address>>39)&511) as usize,((address>>30)&511) as usize,((address>>21)&511) as usize,((address>>12)&511) as usize])}
