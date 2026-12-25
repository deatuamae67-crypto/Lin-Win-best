#[derive(Debug,PartialEq,Eq)]
pub struct MachInfo {pub cpu:u32,pub platforms:Vec<u32>}
pub fn inspect(b:&[u8])->Option<MachInfo>{
 let (wide,le)=match b.get(..4)? {
 [0xce,0xfa,0xed,0xfe]=>(false,true),[0xcf,0xfa,0xed,0xfe]=>(true,true),
 [0xfe,0xed,0xfa,0xce]=>(false,false),[0xfe,0xed,0xfa,0xcf]=>(true,false),_=>return None};
 let read=|i:usize|->Option<u32>{let v:[u8;4]=b.get(i..i.checked_add(4)?)?.try_into().ok()?;Some(if le{u32::from_le_bytes(v)}else{u32::from_be_bytes(v)})};
 let cpu=read(4)?;let n=read(16)? as usize;let size=read(20)? as usize;
 let mut pos:usize=if wide{32}else{28};let end=pos.checked_add(size)?;
 if end>b.len() || n>size/8{return None}
 let mut platforms=Vec::new();
 for _ in 0..n{
 if end-pos<8{return None}
 let cmd=read(pos)?;let len=read(pos+4)? as usize;
 if len<8 || len%(if wide{8}else{4})!=0 || len>end-pos{return None}
 let platform=match cmd{0x32 if len>=24=>{let tools=read(pos+20)? as usize;if tools>(len-24)/8{return None}Some(read(pos+8)?)},0x24 if len>=16=>Some(1),0x25 if len>=16=>Some(2),0x32|0x24|0x25=>return None,_=>None};
 if let Some(v)=platform{if !platforms.contains(&v){platforms.push(v)}}
 pos+=len;
 }
 if pos!=end{return None}
 Some(MachInfo{cpu,platforms})
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn modern(){let mut b=[0u8;56];b[..4].copy_from_slice(&[0xcf,0xfa,0xed,0xfe]);b[4..8].copy_from_slice(&0x0100000cu32.to_le_bytes());b[16]=1;b[20]=24;b[32]=0x32;b[36]=24;b[40]=2;assert_eq!(inspect(&b).unwrap().platforms,vec![2]);assert!(inspect(&b[..55]).is_none());b[36]=0;assert!(inspect(&b).is_none());}
}
