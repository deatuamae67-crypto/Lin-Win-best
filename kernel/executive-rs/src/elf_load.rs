//! Validate static ELF64 load segments before a trusted mapper consumes them.
use crate::Error;
fn read<const N:usize>(b:&[u8],i:usize)->Result<[u8;N],Error>{b.get(i..i.checked_add(N).ok_or(Error::Invalid)?).ok_or(Error::Invalid)?.try_into().map_err(|_|Error::Invalid)}
fn u16at(b:&[u8],i:usize)->Result<u16,Error>{Ok(u16::from_le_bytes(read(b,i)?))}
fn u32at(b:&[u8],i:usize)->Result<u32,Error>{Ok(u32::from_le_bytes(read(b,i)?))}
fn u64at(b:&[u8],i:usize)->Result<u64,Error>{Ok(u64::from_le_bytes(read(b,i)?))}
#[derive(Clone,Copy)]
pub struct Segment{pub address:u64,pub memory_size:u64,pub offset:u64,pub file_size:u64,pub writable:bool,pub executable:bool}
pub struct Plan<const N:usize>{pub entry:u64,pub segments:[Option<Segment>;N]}
pub fn plan<const N:usize>(b:&[u8])->Result<Plan<N>,Error>{
 if b.len()<64||!b.starts_with(b"\x7fELF\x02\x01\x01")||u16at(b,16)?!=2||u16at(b,18)?!=62||u32at(b,20)?!=1||u16at(b,52)?!=64||u16at(b,54)?!=56{return Err(Error::Invalid)}
 let entry=u64at(b,24)?;let start=usize::try_from(u64at(b,32)?).map_err(|_|Error::Invalid)?;let count=u16at(b,56)? as usize;
 let mut result=Plan{entry,segments:[None;N]};let mut used=0;let mut entry_ok=false;
 for i in 0..count{let off=start.checked_add(i*56).ok_or(Error::Invalid)?;let h=b.get(off..off.checked_add(56).ok_or(Error::Invalid)?).ok_or(Error::Invalid)?;
 let kind=u32at(h,0)?;if kind==2||kind==3{return Err(Error::Invalid)}if kind!=1{continue}
 let flags=u32at(h,4)?;let offset=u64at(h,8)?;let address=u64at(h,16)?;let file_size=u64at(h,32)?;let memory_size=u64at(h,40)?;
 let end=address.checked_add(memory_size).ok_or(Error::Invalid)?;
 if memory_size==0||file_size>memory_size||address<4096||end>0x800000000000||offset.checked_add(file_size).map_or(true,|e|e>b.len() as u64)||flags&3==3||address%4096!=offset%4096{return Err(Error::Invalid)}
 for s in result.segments.iter().flatten(){let s:&Segment=s;let old_end=(s.address+s.memory_size+4095)&!4095;let new_end=(end+4095)&!4095;if (address&!4095)<old_end&&(s.address&!4095)<new_end{return Err(Error::Invalid)}}
 let executable=flags&1!=0;if executable&&entry>=address&&entry<end{entry_ok=true}
 *result.segments.get_mut(used).ok_or(Error::Full)?=Some(Segment{address,memory_size,offset,file_size,writable:flags&2!=0,executable});used+=1;
 }if !entry_ok{return Err(Error::Invalid)}Ok(result)
}
