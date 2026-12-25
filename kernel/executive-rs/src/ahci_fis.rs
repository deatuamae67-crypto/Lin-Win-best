use crate::Error;
pub fn read_dma_ext(lba:u64,sectors:u16)->Result<[u8;20],Error>{if sectors==0||lba.checked_add(u64::from(sectors)).map_or(true,|e|e>1u64<<48){return Err(Error::Invalid)}let mut f=[0;20];f[0]=0x27;f[1]=0x80;f[2]=0x25;let b=lba.to_le_bytes();f[4..7].copy_from_slice(&b[..3]);f[7]=0x40;f[8..11].copy_from_slice(&b[3..6]);f[12..14].copy_from_slice(&sectors.to_le_bytes());Ok(f)}
