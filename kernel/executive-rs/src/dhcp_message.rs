use crate::Error;
pub struct Message<'a>{pub transaction:u32,pub offered:[u8;4],pub mac:[u8;6],pub options:&'a[u8]}
pub fn parse(b:&[u8])->Result<Message<'_>,Error>{if b.len()<240||b[0]!=2||b[1]!=1||b[2]!=6||b[236..240]!=[99,130,83,99]{return Err(Error::Invalid)}Ok(Message{transaction:u32::from_be_bytes(b[4..8].try_into().unwrap()),offered:b[16..20].try_into().unwrap(),mac:b[28..34].try_into().unwrap(),options:&b[240..]})}
