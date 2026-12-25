#![forbid(unsafe_code)]
pub mod response;
use std::io::{self, Read, Write};
pub const MAX_FRAME: usize = 65536;
#[derive(Debug, PartialEq, Eq)]
pub struct Request { pub id: u64, pub argv: Vec<String> }
fn invalid() -> io::Error { io::Error::new(io::ErrorKind::InvalidData,"invalid guest request") }
pub fn encode(w: &mut impl Write, req: &Request) -> io::Result<()> {
    if req.argv.is_empty() || req.argv.len()>256 || !req.argv[0].starts_with('/') { return Err(invalid()); }
    let mut b=vec![1]; b.extend(req.id.to_le_bytes()); b.extend((req.argv.len() as u16).to_le_bytes());
    for s in &req.argv {
        if s.contains('\0') || s.len()>MAX_FRAME-4 || b.len()+4+s.len()>MAX_FRAME { return Err(invalid()); }
        b.extend((s.len() as u32).to_le_bytes()); b.extend(s.as_bytes());
    }
    w.write_all(&(b.len() as u32).to_le_bytes())?; w.write_all(&b)
}
pub fn decode(r: &mut impl Read) -> io::Result<Request> {
    let mut len=[0;4]; r.read_exact(&mut len)?;
    let n=u32::from_le_bytes(len) as usize;
    if !(11..=MAX_FRAME).contains(&n) { return Err(invalid()); }
    let mut b=vec![0;n]; r.read_exact(&mut b)?;
    if b[0]!=1 { return Err(invalid()); }
    let id=u64::from_le_bytes(b[1..9].try_into().unwrap());
    let count=u16::from_le_bytes(b[9..11].try_into().unwrap()) as usize;
    if !(1..=256).contains(&count) { return Err(invalid()); }
    let mut p=11; let mut argv=Vec::new();
    for _ in 0..count {
        let size=u32::from_le_bytes(b.get(p..p+4).ok_or_else(invalid)?.try_into().unwrap()) as usize; p+=4;
        if size>b.len()-p { return Err(invalid()); }
        let s=std::str::from_utf8(&b[p..p+size]).map_err(|_|invalid())?;
        if s.contains('\0') { return Err(invalid()); }
        argv.push(s.to_owned()); p+=size;
    }
    if p!=n || !argv[0].starts_with('/') { return Err(invalid()); }
    Ok(Request{id,argv})
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn roundtrip() { let q=Request{id:42,argv:vec!["/bin/echo".into(),"a b; c".into(),"".into()]}; let mut b=Vec::new(); encode(&mut b,&q).unwrap(); assert_eq!(decode(&mut &b[..]).unwrap(),q); }
    #[test] fn oversized() { assert!(decode(&mut &u32::MAX.to_le_bytes()[..]).is_err()); }
    #[test] fn truncated() { let mut b=Vec::new(); encode(&mut b,&Request{id:1,argv:vec!["/bin/true".into()]}).unwrap(); b.pop(); assert!(decode(&mut &b[..]).is_err()); }
    #[test] fn relative() { assert!(encode(&mut Vec::new(),&Request{id:0,argv:vec!["echo".into()]}).is_err()); }
}
