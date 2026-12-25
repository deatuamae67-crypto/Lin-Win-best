#![forbid(unsafe_code)]
use guest_protocol::{encode,Request,response::decode};
use std::io::{self,Write};
fn main()->io::Result<()> {
    match std::env::args().nth(1).as_deref() {
        Some("request") => encode(&mut io::stdout().lock(),&Request{id:9,argv:vec!["/bin/echo".into(),"LINWIN_GUEST_EXEC_READY".into()]}),
        Some("response") => {
            let r=decode(&mut io::stdin().lock(),9)?;
            if r.exit_code!=0 || r.stdout!=b"LINWIN_GUEST_EXEC_READY\n" || !r.stderr.is_empty() { return Err(io::Error::new(io::ErrorKind::InvalidData,"guest probe failed")); }
            io::stdout().write_all(&r.stdout)
        },
        _=>Err(io::Error::new(io::ErrorKind::InvalidInput,"use request or response"))
    }
}
