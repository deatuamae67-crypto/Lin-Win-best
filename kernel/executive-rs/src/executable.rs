use crate::Error;
fn u16at(b:&[u8],i:usize)->Result<u16,Error>{Ok(u16::from_le_bytes(b.get(i..i.checked_add(2).ok_or(Error::Invalid)?).ok_or(Error::Invalid)?.try_into().map_err(|_|Error::Invalid)?))}
fn u32at(b:&[u8],i:usize)->Result<u32,Error>{Ok(u32::from_le_bytes(b.get(i..i.checked_add(4).ok_or(Error::Invalid)?).ok_or(Error::Invalid)?.try_into().map_err(|_|Error::Invalid)?))}
#[derive(Debug,PartialEq,Eq)]
pub enum Format{Pe32,Pe64,Elf32,Elf64}
pub fn identify(b:&[u8])->Result<Format,Error>{
 if b.starts_with(b"MZ"){
 let p=u32at(b,60)? as usize;
 let h=b.get(p..).ok_or(Error::Invalid)?;
 if !h.starts_with(b"PE\0\0"){return Err(Error::Invalid)}
 let n=u16at(h,20)? as usize;
 if n<2||h.len()<24+n{return Err(Error::Invalid)}
 match (u16at(h,4)?,u16at(h,24)?){(0x14c,0x10b)=>Ok(Format::Pe32),(0x8664,0x20b)=>Ok(Format::Pe64),_=>Err(Error::Invalid)}
 }else if b.starts_with(b"\x7fELF")&&b.get(5)==Some(&1)&&b.get(6)==Some(&1){
 match (b.get(4),u16at(b,18)?){(Some(1),3) if b.len()>=52=>Ok(Format::Elf32),(Some(2),62) if b.len()>=64=>Ok(Format::Elf64),_=>Err(Error::Invalid)}
 }else{Err(Error::Invalid)}
}
