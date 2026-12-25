#![forbid(unsafe_code)]
// Local test harness only: never expose stdin to an untrusted remote peer.
use guest_protocol::{decode, response::{encode, Response}};
use std::io;
use std::process::{Command, Stdio};
fn main() -> io::Result<()> {
    let request=decode(&mut io::stdin().lock())?;
    // Fixed executable and fixed arguments: no arbitrary process execution yet.
    if request.argv != ["/bin/echo", "LINWIN_GUEST_EXEC_READY"] {
        return Err(io::Error::new(io::ErrorKind::PermissionDenied,"unsupported smoke request"));
    }
    let out=Command::new("/bin/echo").arg("LINWIN_GUEST_EXEC_READY").stdin(Stdio::null()).env_clear().current_dir("/").output()?;
    encode(&mut io::stdout().lock(), &Response{id:request.id,exit_code:out.status.code().unwrap_or(-1),stdout:out.stdout,stderr:out.stderr})
}
