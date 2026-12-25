#![forbid(unsafe_code)]
pub mod cpu;
pub mod services;
#[derive(Debug, PartialEq, Eq)]
pub enum Profile { Legacy, Low, Mid, High }
#[derive(Debug, PartialEq, Eq)]
pub struct Settings { pub profile: Profile, pub workers: usize, pub effects: bool, pub guest_memory_mib: Option<u64> }
pub fn select(ram_mib: u64, cores: usize, virtualization: bool) -> Settings {
    let profile = if ram_mib < 1024 { Profile::Legacy } else if ram_mib < 4096 || cores < 2 { Profile::Low } else if ram_mib < 16384 || cores < 8 { Profile::Mid } else { Profile::High };
    let workers = cores.max(1).min(match profile { Profile::Legacy => 1, Profile::Low => 2, Profile::Mid => 4, Profile::High => 16 });
    let effects = matches!(profile, Profile::Mid | Profile::High);
    let guest_memory_mib = if virtualization && ram_mib >= 4096 { Some((ram_mib / 4).min(4096)) } else { None };
    Settings { profile, workers, effects, guest_memory_mib }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn legacy() { let s=select(256,1,false); assert_eq!(s.profile,Profile::Legacy); assert_eq!(s.guest_memory_mib,None); assert!(!s.effects); }
    #[test] fn low() { assert_eq!(select(2048,2,true).guest_memory_mib,None); }
    #[test] fn modern() { let s=select(32768,16,true); assert_eq!(s.profile,Profile::High); assert_eq!(s.guest_memory_mib,Some(4096)); }
    #[test] fn no_virtualization() { assert_eq!(select(32768,16,false).guest_memory_mib,None); }
}
