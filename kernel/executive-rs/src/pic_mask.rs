pub fn set(mask:u16,irq:u8,masked:bool)->Option<u16>{if irq>=16{return None}let bit=1u16<<irq;Some(if masked{mask|bit}else{mask&!bit})} #[test]fn unmask(){assert_eq!(set(65535,0,false),Some(65534));}
