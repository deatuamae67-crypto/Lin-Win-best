use exec_router::{Format,route::{route,Capabilities,Backend,RouteError}};
#[test]
fn all_formats_on_legacy_and_modern_hosts(){
    let mut c=Capabilities{host_x64:false,nt_native:true,wow64:false,linux_guest_x86:true,linux_guest_x64:false};
    assert_eq!(route(Format::PeX86,&c),Ok(Backend::NtNative));
    assert_eq!(route(Format::ElfX86,&c),Ok(Backend::LinuxGuest));
    assert_eq!(route(Format::ElfX64,&c),Err(RouteError::ArchitectureMismatch));
    assert_eq!(route(Format::PeX64,&c),Err(RouteError::ArchitectureMismatch));
    c.host_x64=true;c.wow64=true;c.linux_guest_x64=true;
    assert_eq!(route(Format::PeX86,&c),Ok(Backend::NtWow64));
    assert_eq!(route(Format::PeX64,&c),Ok(Backend::NtNative));
    assert_eq!(route(Format::ElfX64,&c),Ok(Backend::LinuxGuest));
    assert_eq!(route(Format::Unsupported,&c),Err(RouteError::UnsupportedFormat));
}
