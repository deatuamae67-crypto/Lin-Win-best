pub fn split(n:u16)->Option<(usize,usize,usize)>{if !n.is_power_of_two()||n>32768{return None}let n=n as usize;Some((16*n,6+2*n,6+8*n))} #[test]fn size(){assert_eq!(split(8),Some((128,22,70)));}
