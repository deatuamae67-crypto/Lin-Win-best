use crate::Profile;
#[derive(Debug,PartialEq,Eq)]
pub struct ServicePlan { pub security: bool, pub updates: bool, pub indexing: bool, pub animations: bool, pub linux_on_demand: bool }
pub fn plan(profile:&Profile, guest_available:bool)->ServicePlan {
    let modern=matches!(profile,Profile::Mid|Profile::High);
    ServicePlan{security:true,updates:true,indexing:matches!(profile,Profile::High),animations:modern,linux_on_demand:guest_available}
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn security_invariant(){for p in [Profile::Legacy,Profile::Low,Profile::Mid,Profile::High]{let s=plan(&p,false);assert!(s.security&&s.updates&&!s.linux_on_demand);}}
    #[test] fn legacy(){let s=plan(&Profile::Legacy,false);assert!(!s.indexing&&!s.animations);}
}
