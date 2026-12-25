#[derive(Debug,PartialEq,Eq)]
pub struct CpuFeatures { pub vendor: String, pub vmx: bool, pub svm: bool }
pub fn parse_cpuinfo(text:&str)->CpuFeatures {
    let mut vendor=String::new();
    let mut vmx=false; let mut svm=false;
    for line in text.lines() {
        if let Some((key,value))=line.split_once(':') {
            match key.trim() {
                "vendor_id" if vendor.is_empty()=>vendor=value.trim().to_owned(),
                "flags"=>{vmx |= value.split_whitespace().any(|f|f=="vmx"); svm |= value.split_whitespace().any(|f|f=="svm");},
                _=>{}
            }
        }
    }
    CpuFeatures{vendor,vmx,svm}
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn intel(){assert_eq!(parse_cpuinfo("vendor_id : GenuineIntel\nflags : sse vmx").vmx,true);}
    #[test] fn amd(){assert!(parse_cpuinfo("vendor_id : AuthenticAMD\nflags : svm").svm);}
    #[test] fn exact(){assert!(!parse_cpuinfo("flags : notvmx").vmx);}
}
