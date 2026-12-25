#![forbid(unsafe_code)]
fn main() -> std::process::ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len()!=3 { eprintln!("usage: hardware-profile RAM_MIB CORES VIRTUALIZATION(true/false)"); return std::process::ExitCode::from(2); }
    let (Ok(ram),Ok(cores),Ok(virt))=(args[0].parse::<u64>(),args[1].parse::<usize>(),args[2].parse::<bool>()) else { return std::process::ExitCode::from(2); };
    if ram==0 || cores==0 { return std::process::ExitCode::from(2); }
    println!("{:?}",hardware_profile::select(ram,cores,virt));
    std::process::ExitCode::SUCCESS
}
