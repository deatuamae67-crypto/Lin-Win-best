#![forbid(unsafe_code)]
use std::{fs::File,io::Read,process::ExitCode};
use exec_router::route::{Capabilities,route};
fn main()->ExitCode {
    let mut args=std::env::args_os().skip(1);
    let Some(path)=args.next() else { return ExitCode::from(2); };
    let mut c=Capabilities{host_x64:cfg!(target_pointer_width="64"),nt_native:false,wow64:false,linux_guest_x86:false,linux_guest_x64:false};
    let mut plan=false;
    for arg in args {
        match arg.to_str() {
            Some("--plan")=>plan=true,
            Some("--nt")=>c.nt_native=true,
            Some("--wow64")=>c.wow64=true,
            Some("--guest-x86")=>c.linux_guest_x86=true,
            Some("--guest-x64")=>c.linux_guest_x64=true,
            _=>{eprintln!("unknown option");return ExitCode::from(2);}
        }
    }
    let mut bytes=Vec::new();
    if let Err(e)=File::open(path).and_then(|f|f.take(65536).read_to_end(&mut bytes)){eprintln!("{e}");return ExitCode::from(2);}
    let format=exec_router::classify(&bytes);
    if plan {
        match route(format,&c) {
            Ok(b)=>{println!("{b:?} (hypothetical route; no execution)");ExitCode::SUCCESS}
            Err(e)=>{eprintln!("{e:?}");ExitCode::from(1)}
        }
    } else {
        println!("{format:?} (header classification only; no execution)");
        if format==exec_router::Format::Unsupported {ExitCode::from(1)} else {ExitCode::SUCCESS}
    }
}
