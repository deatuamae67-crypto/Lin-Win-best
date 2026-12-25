#![forbid(unsafe_code)]
mod detect;
fn main() -> std::process::ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args == ["--detect"] {
        match detect::detect() {
            Ok(h) => { println!("{h:?}"); if let Ok(cpu)=std::fs::read_to_string("/proc/cpuinfo") { println!("{:?}",hardware_profile::cpu::parse_cpuinfo(&cpu)); } show(h.ram_mib,h.available_threads,false); return std::process::ExitCode::SUCCESS; }
            Err(e) => { eprintln!("{e}"); return std::process::ExitCode::from(2); }
        }
    }
    if args.len()!=3 { eprintln!("usage: hardware-profile --detect | RAM_MIB THREADS VIRTUALIZATION(true/false)"); return std::process::ExitCode::from(2); }
    let (Ok(ram),Ok(cores),Ok(virt))=(args[0].parse::<u64>(),args[1].parse::<usize>(),args[2].parse::<bool>()) else { return std::process::ExitCode::from(2); };
    if ram==0 || cores==0 { return std::process::ExitCode::from(2); }
    show(ram,cores,virt);
    std::process::ExitCode::SUCCESS
}

fn show(ram:u64,cores:usize,virt:bool) { let s=hardware_profile::select(ram,cores,virt); println!("{s:?}"); println!("{:?}",hardware_profile::services::plan(&s.profile,s.guest_memory_mib.is_some())); }
