#![forbid(unsafe_code)]
use std::{fs::File, io::Read, process::ExitCode};
fn main() -> ExitCode {
    let Some(path)=std::env::args_os().nth(1) else {
        eprintln!("usage: exec-router FILE (inspect only)");
        return ExitCode::from(2);
    };
    let mut bytes=Vec::new();
    if let Err(e)=File::open(path).and_then(|f| f.take(65536).read_to_end(&mut bytes)) {
        eprintln!("{e}"); return ExitCode::from(2);
    }
    let format=exec_router::classify(&bytes);
    println!("{format:?} (header classification only; no execution)");
    if format==exec_router::Format::Unsupported { ExitCode::from(1) } else { ExitCode::SUCCESS }
}
