use crate::Error;
pub fn crc32(b:&[u8])->u32{let mut c=!0u32;for &v in b{c^=v as u32;for _ in 0..8{c=(c>>1)^(0xedb88320u32 & (0u32.wrapping_sub(c&1)));}}!c}
fn d(b:&[u8],i:usize)->u32{u32::from_le_bytes(b[i..i+4].try_into().unwrap())}
fn q(b:&[u8],i:usize)->u64{u64::from_le_bytes(b[i..i+8].try_into().unwrap())}
pub struct Header{pub first:u64,pub last:u64,pub entries:u64,pub count:u32,pub size:u32,pub crc:u32}
pub fn header(b:&[u8;512],disk_sectors:u64)->Result<Header,Error>{
 let n=d(b,12) as usize;if &b[..8]!=b"EFI PART"||d(b,8)!=0x10000||!(92..=512).contains(&n)||q(b,24)!=1||q(b,32)>=disk_sectors{return Err(Error::Invalid)}
 let mut copy=*b;copy[16..20].fill(0);if crc32(&copy[..n])!=d(b,16){return Err(Error::Invalid)}
 let h=Header{first:q(b,40),last:q(b,48),entries:q(b,72),count:d(b,80),size:d(b,84),crc:d(b,88)};
 let bytes=u64::from(h.count)*u64::from(h.size);
 if h.first>h.last||h.last>=disk_sectors||h.entries<2||h.count==0||h.size<128||!h.size.is_power_of_two()||h.entries.checked_add((bytes+511)/512).map_or(true,|e|e>h.first){return Err(Error::Invalid)}Ok(h)
}
pub fn entries(h:&Header,b:&[u8],mut visit:impl FnMut(u64,u64))->Result<(),Error>{
 let n=(h.count as usize).checked_mul(h.size as usize).ok_or(Error::Invalid)?;
 if h.size<128||b.len()!=n||crc32(b)!=h.crc{return Err(Error::Invalid)}
 for (i,e) in b.chunks_exact(h.size as usize).enumerate(){if e[..16].iter().all(|v|*v==0){continue}let a=q(e,32);let z=q(e,40);if a<h.first||z>h.last||a>z{return Err(Error::Invalid)}for old in b.chunks_exact(h.size as usize).take(i){if old[..16].iter().any(|v|*v!=0)&&a<=q(old,40)&&q(old,32)<=z{return Err(Error::Invalid)}}}
 for e in b.chunks_exact(h.size as usize){if e[..16].iter().any(|v|*v!=0){visit(q(e,32),q(e,40));}}Ok(())
}
