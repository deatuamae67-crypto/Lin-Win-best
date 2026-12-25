use std::io;
#[derive(Debug, PartialEq, Eq)]
pub struct Hardware { pub ram_mib: u64, pub available_threads: usize }
pub fn parse_meminfo(text: &str) -> io::Result<u64> {
    let invalid = || io::Error::new(io::ErrorKind::InvalidData, "invalid MemTotal");
    let line = text.lines().find(|l| l.starts_with("MemTotal:")).ok_or_else(invalid)?;
    let mut fields = line.split_whitespace();
    fields.next();
    let kib = fields.next().ok_or_else(invalid)?.parse::<u64>().map_err(|_| invalid())?;
    if fields.next()!=Some("kB") || kib<1024 { return Err(invalid()); }
    Ok(kib/1024)
}
#[cfg(target_os="linux")]
pub fn detect() -> io::Result<Hardware> {
    Ok(Hardware { ram_mib: parse_meminfo(&std::fs::read_to_string("/proc/meminfo")?)?, available_threads: std::thread::available_parallelism()?.get() })
}
#[cfg(target_os="windows")]
pub fn detect() -> io::Result<Hardware> {
    // Use the system WMI provider through PowerShell on reference Windows.
    // NT derivatives without PowerShell must use the explicit-input mode.
    let output = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", "(Get-CimInstance Win32_OperatingSystem -ErrorAction Stop).TotalVisibleMemorySize"])
        .output()?;
    if !output.status.success() { return Err(io::Error::other("memory query failed")); }
    let kib = String::from_utf8_lossy(&output.stdout).trim().parse::<u64>()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData,"invalid memory query"))?;
    if kib < 1024 { return Err(io::Error::new(io::ErrorKind::InvalidData,"invalid memory size")); }
    Ok(Hardware { ram_mib: kib/1024, available_threads: std::thread::available_parallelism()?.get() })
}
#[cfg(not(any(target_os="linux",target_os="windows")))]
pub fn detect() -> io::Result<Hardware> {
    Err(io::Error::new(io::ErrorKind::Unsupported,"native hardware adapter not implemented"))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn memory() { assert_eq!(parse_meminfo("MemTotal: 1048576 kB\nMemFree: 1 kB").unwrap(),1024); }
    #[test] fn malformed() { for s in ["", "MemTotal: -1 kB", "MemTotal: 1024 MB"] { assert!(parse_meminfo(s).is_err()); } }
}
