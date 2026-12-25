use crate::Format;
#[derive(Debug, PartialEq, Eq)]
pub enum Backend { NtNative, NtWow64, LinuxGuest }
#[derive(Debug, PartialEq, Eq)]
pub enum RouteError { UnsupportedFormat, MissingBackend, ArchitectureMismatch }
pub struct Capabilities { pub host_x64: bool, pub nt_native: bool, pub wow64: bool, pub linux_guest_x86: bool, pub linux_guest_x64: bool }
pub fn route(format: Format, c: &Capabilities) -> Result<Backend,RouteError> {
    match format {
        Format::PeX86 if c.nt_native && !c.host_x64 => Ok(Backend::NtNative),
        Format::PeX86 if c.nt_native && c.host_x64 && c.wow64 => Ok(Backend::NtWow64),
        Format::PeX64 if !c.host_x64 => Err(RouteError::ArchitectureMismatch),
        Format::PeX64 if c.nt_native => Ok(Backend::NtNative),
        Format::ElfX86 if c.linux_guest_x86 => Ok(Backend::LinuxGuest),
        Format::ElfX64 if !c.host_x64 => Err(RouteError::ArchitectureMismatch),
        Format::ElfX64 if c.linux_guest_x64 => Ok(Backend::LinuxGuest),
        Format::Unsupported => Err(RouteError::UnsupportedFormat),
        _ => Err(RouteError::MissingBackend),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn fail_closed() {
        let mut c=Capabilities{host_x64:true,nt_native:true,wow64:false,linux_guest_x86:false,linux_guest_x64:false};
        assert_eq!(route(Format::PeX86,&c),Err(RouteError::MissingBackend));
        assert_eq!(route(Format::ElfX64,&c),Err(RouteError::MissingBackend));
        c.wow64=true; c.linux_guest_x64=true;
        assert_eq!(route(Format::PeX86,&c),Ok(Backend::NtWow64));
        assert_eq!(route(Format::ElfX64,&c),Ok(Backend::LinuxGuest));
        c.host_x64=false;
        assert_eq!(route(Format::PeX64,&c),Err(RouteError::ArchitectureMismatch));
    }
}
