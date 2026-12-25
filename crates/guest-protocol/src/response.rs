use std::io::{self, Read, Write};
use super::MAX_FRAME;
#[derive(Debug, PartialEq, Eq)]
pub struct Response { pub id: u64, pub exit_code: i32, pub stdout: Vec<u8>, pub stderr: Vec<u8> }
fn invalid() -> io::Error { io::Error::new(io::ErrorKind::InvalidData,"invalid response") }
pub fn encode(w: &mut impl Write, r: &Response) -> io::Result<()> {
    let n=21usize.checked_add(r.stdout.len()).and_then(|n|n.checked_add(r.stderr.len())).ok_or_else(invalid)?;
    if n>MAX_FRAME { return Err(invalid()); }
    w.write_all(&(n as u32).to_le_bytes())?;
    w.write_all(&[1])?;
    w.write_all(&r.id.to_le_bytes())?;
    w.write_all(&r.exit_code.to_le_bytes())?;
    w.write_all(&(r.stdout.len() as u32).to_le_bytes())?;
    w.write_all(&(r.stderr.len() as u32).to_le_bytes())?;
    w.write_all(&r.stdout)?;
    w.write_all(&r.stderr)
}
pub fn decode(r: &mut impl Read, expected_id: u64) -> io::Result<Response> {
    let mut len=[0;4]; r.read_exact(&mut len)?;
    let n=u32::from_le_bytes(len) as usize;
    if !(21..=MAX_FRAME).contains(&n) { return Err(invalid()); }
    let mut b=vec![0;n]; r.read_exact(&mut b)?;
    let id=u64::from_le_bytes(b[1..9].try_into().unwrap());
    if b[0]!=1 || id!=expected_id { return Err(invalid()); }
    let exit_code=i32::from_le_bytes(b[9..13].try_into().unwrap());
    let out=u32::from_le_bytes(b[13..17].try_into().unwrap()) as usize;
    let err=u32::from_le_bytes(b[17..21].try_into().unwrap()) as usize;
    if out>n-21 || err!=n-21-out { return Err(invalid()); }
    Ok(Response{id,exit_code,stdout:b[21..21+out].to_vec(),stderr:b[21+out..].to_vec()})
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn roundtrip() { let q=Response{id:7,exit_code:17,stdout:vec![0,255],stderr:b"error".to_vec()}; let mut b=vec![]; encode(&mut b,&q).unwrap(); assert_eq!(decode(&mut &b[..],7).unwrap(),q); assert!(decode(&mut &b[..],8).is_err()); b.pop(); assert!(decode(&mut &b[..],7).is_err()); }
    #[test] fn oversized() { assert!(encode(&mut vec![],&Response{id:0,exit_code:0,stdout:vec![0;MAX_FRAME],stderr:vec![]}).is_err()); }
}
