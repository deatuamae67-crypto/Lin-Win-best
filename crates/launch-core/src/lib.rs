#![forbid(unsafe_code)]
use exec_router::{classify,route::{route,Backend,Capabilities,RouteError}};
use security_core::{preflight,Policy,VerifiedCapabilities,Denial};
#[derive(Debug,PartialEq,Eq)]
pub enum PlanError { Route(RouteError), Security(Denial) }
// A plan is not authorization: caller-provided capability claims are not trusted evidence.
pub fn plan(header:&[u8], routing:&Capabilities, policy:&Policy, enforcement:&VerifiedCapabilities)->Result<Backend,PlanError>{
    let backend=route(classify(header),routing).map_err(PlanError::Route)?;
    preflight(policy,enforcement).map_err(PlanError::Security)?;
    Ok(backend)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn route_requires_security(){
        let mut b=[0u8;64]; b[..7].copy_from_slice(b"\x7fELF\x02\x01\x01"); b[18]=62;
        let r=Capabilities{host_x64:true,nt_native:false,wow64:false,linux_guest_x86:false,linux_guest_x64:true};
        let p=Policy{memory_bytes:64<<20,process_limit:1,allow_network:false};
        assert_eq!(plan(&b,&r,&p,&VerifiedCapabilities::default()),Err(PlanError::Security(Denial::MissingEnforcement)));
        let e=VerifiedCapabilities{memory_limit:true,process_limit:true,network_isolation:true,restricted_identity:true,filesystem_isolation:true};
        assert_eq!(plan(&b,&r,&p,&e),Ok(Backend::LinuxGuest));
        assert_eq!(plan(b"invalid",&r,&p,&e),Err(PlanError::Route(RouteError::UnsupportedFormat)));
    }
}
