pub fn up(v:u64,a:u64)->Option<u64>{if !a.is_power_of_two(){return None}Some(v.checked_add(a-1)?&!(a-1))} #[test]fn edge(){assert_eq!(up(u64::MAX,4096),None);assert_eq!(up(1,4096),Some(4096));}
