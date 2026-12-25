#![forbid(unsafe_code)]
// Policy preflight only. No OS enforcement or execution is implemented.
#[derive(Debug, Default)]
pub struct Policy {
    pub memory_bytes: u64,
    pub process_limit: u32,
    pub allow_network: bool,
}
#[derive(Debug, Default)]
pub struct VerifiedCapabilities {
    pub memory_limit: bool,
    pub process_limit: bool,
    pub network_isolation: bool,
    pub restricted_identity: bool,
    pub filesystem_isolation: bool,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Denial { InvalidLimits, MissingEnforcement }
pub fn preflight(p: &Policy, c: &VerifiedCapabilities) -> Result<(), Denial> {
    if p.memory_bytes == 0 || p.process_limit == 0 {
        return Err(Denial::InvalidLimits);
    }
    if !c.memory_limit || !c.process_limit || !c.restricted_identity
        || !c.filesystem_isolation || (!p.allow_network && !c.network_isolation) {
        return Err(Denial::MissingEnforcement);
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn default_denied() {
        assert_eq!(preflight(&Policy::default(), &VerifiedCapabilities::default()), Err(Denial::InvalidLimits));
    }
    #[test] fn missing_backend_denied() {
        let p=Policy{memory_bytes:64<<20,process_limit:1,allow_network:false};
        assert_eq!(preflight(&p,&VerifiedCapabilities::default()),Err(Denial::MissingEnforcement));
    }
    #[test] fn network_required() {
        let p=Policy{memory_bytes:64<<20,process_limit:1,allow_network:false};
        let mut c=VerifiedCapabilities{memory_limit:true,process_limit:true,restricted_identity:true,filesystem_isolation:true,network_isolation:false};
        assert_eq!(preflight(&p,&c),Err(Denial::MissingEnforcement));
        c.network_isolation=true;
        assert_eq!(preflight(&p,&c),Ok(()));
    }
}
