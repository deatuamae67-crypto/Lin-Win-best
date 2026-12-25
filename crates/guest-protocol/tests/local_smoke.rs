#[cfg(target_os="linux")]
#[test]
fn actual_process_roundtrip() {
    use guest_protocol::{encode,Request,response::decode};
    use std::process::{Command,Stdio};
    use std::io::Write;
    let mut child=Command::new(env!("CARGO_BIN_EXE_guest-smoke")).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut bytes=Vec::new();
    encode(&mut bytes,&Request{id:9,argv:vec!["/bin/echo".into(),"LINWIN_GUEST_EXEC_READY".into()]}).unwrap();
    child.stdin.take().unwrap().write_all(&bytes).unwrap();
    let out=child.wait_with_output().unwrap();
    assert!(out.status.success());
    let response=decode(&mut &out.stdout[..],9).unwrap();
    assert_eq!(response.exit_code,0);
    assert_eq!(response.stdout,b"LINWIN_GUEST_EXEC_READY\n");
    assert!(response.stderr.is_empty());
}
