use crate::Error;
fn read<const N:usize>(b:&[u8],i:usize)->Result<[u8;N],Error>{b.get(i..i.checked_add(N).ok_or(Error::Invalid)?).ok_or(Error::Invalid)?.try_into().map_err(|_|Error::Invalid)}
fn w(b:&[u8],i:usize)->Result<u16,Error>{Ok(u16::from_le_bytes(read(b,i)?))}
fn d(b:&[u8],i:usize)->Result<u32,Error>{Ok(u32::from_le_bytes(read(b,i)?))}
#[derive(Clone,Copy)]
pub struct Section{pub rva:u32,pub size:u32,pub offset:u32,pub raw_size:u32,pub writable:bool,pub executable:bool}
pub struct Plan<const N:usize>{pub base:u64,pub entry:u32,pub image_size:u32,pub sections:[Option<Section>;N]}
pub fn plan<const N:usize>(b:&[u8])->Result<Plan<N>,Error>{
 if !b.starts_with(b"MZ"){return Err(Error::Invalid)}
 let h=b.get(d(b,60)? as usize..).ok_or(Error::Invalid)?;
 if !h.starts_with(b"PE\0\0")||w(h,4)?!=0x8664{return Err(Error::Invalid)}
 let count=w(h,6)? as usize;let opt=w(h,20)? as usize;
 if count==0||count>N||opt<112||w(h,24)?!=0x20b{return Err(Error::Invalid)}
 let o=h.get(24..24+opt).ok_or(Error::Invalid)?;
 let base=u64::from_le_bytes(read(o,24)?);let entry=d(o,16)?;let image_size=d(o,56)?;let headers=d(o,60)?;
 if d(o,32)?!=4096||base%65536!=0||base<65536||base.checked_add(image_size as u64).map_or(true,|e|e>0x800000000000)||headers>image_size||headers as usize>b.len(){return Err(Error::Invalid)}
 let mut result=Plan{base,entry,image_size,sections:[None;N]};let mut found=false;
 for i in 0..count{let s=h.get(24+opt+i*40..24+opt+(i+1)*40).ok_or(Error::Invalid)?;
 let rva=d(s,12)?;let raw_size=d(s,16)?;let size=d(s,8)?.max(raw_size);let offset=d(s,20)?;let flags=d(s,36)?;
 let end=rva.checked_add(size).ok_or(Error::Invalid)?;
 let writable=flags&0x80000000!=0;let executable=flags&0x20000000!=0;
 if size==0||rva%4096!=0||rva<headers||end>image_size||offset.checked_add(raw_size).map_or(true,|e|e as usize>b.len())||writable&&executable{return Err(Error::Invalid)}
 for old in result.sections.iter().flatten(){let old:&Section=old;if (rva as u64)<((old.rva as u64+old.size as u64+4095)&!4095)&&(old.rva as u64)<((end as u64+4095)&!4095){return Err(Error::Invalid)}}
 if executable&&entry>=rva&&entry<end{found=true}
 result.sections[i]=Some(Section{rva,size,offset,raw_size,writable,executable});
 }if !found{return Err(Error::Invalid)}Ok(result)
}
