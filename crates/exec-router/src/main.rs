#![forbid(unsafe_code)]
use std::{fs::File,io::Read,process::ExitCode};
use exec_router::route::{Capabilities,route};
fn main()->ExitCode {
    let mut args=std::env::args_os().skip(1);
    let Some(path)=args.next() else { return ExitCode::from(2); };
    let mut c=Capabilities{host_x64:cfg!(target_pointer_width="64"),nt_native:false,wow64:false,linux_guest_x86:false,linux_guest_x64:false};
    let mut plan=false;
    let mut launch=false;
    for arg in args {
        match arg.to_str() {
            Some("--plan")=>plan=true,
            Some("--launch-trusted")=>launch=true,
            Some("--nt")=>c.nt_native=true,
            Some("--wow64")=>c.wow64=true,
            Some("--guest-x86")=>c.linux_guest_x86=true,
            Some("--guest-x64")=>c.linux_guest_x64=true,
            _=>{eprintln!("unknown option");return ExitCode::from(2);}
        }
    }
    let mut bytes=Vec::new();
    if let Err(e)=File::open(&path).and_then(|f|f.take(65536).read_to_end(&mut bytes)){eprintln!("{e}");return ExitCode::from(2);}
    let format=exec_router::classify(&bytes);
    if launch {
        if plan || !cfg!(windows) { return ExitCode::from(2); }
        // Only same-architecture native executables; no hypothetical capability flags.
        let native = if cfg!(target_pointer_width="64") { exec_router::Format::PeX64 } else { exec_router::Format::PeX86 };
        if format != native { eprintln!("native architecture required"); return ExitCode::from(1); }
        let path = std::path::PathBuf::from(path);
        if !path.is_absolute() { eprintln!("absolute executable path required"); return ExitCode::from(2); }
        let launcher = match std::env::current_exe().ok().and_then(|p|p.parent().map(|d|d.join("nt-limited-launch.exe"))) {
            Some(p)=>p, None=>return ExitCode::from(1)
        };
        match std::process::Command::new(launcher).arg(path).status() {
            Ok(status) if status.success()=>ExitCode::SUCCESS,
            Ok(status)=>{eprintln!("launcher failed: {status}");ExitCode::from(1)},
            Err(e)=>{eprintln!("launcher unavailable: {e}");ExitCode::from(1)}
        }
    } else if plan {
        match route(format,&c) {
            Ok(b)=>{println!("{b:?} (hypothetical route; no execution)");ExitCode::SUCCESS}
            Err(e)=>{eprintln!("{e:?}");ExitCode::from(1)}
        }
    } else {
        println!("{format:?} (header classification only; no execution)");
        if format==exec_router::Format::Unsupported {ExitCode::from(1)} else {ExitCode::SUCCESS}
    }
}
