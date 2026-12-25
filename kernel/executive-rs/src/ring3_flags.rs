pub fn sanitize(flags:u64)->u64{const USER:u64=(1<<0)|(1<<2)|(1<<4)|(1<<6)|(1<<7)|(1<<11);(flags&USER)|2|(1<<9)} #[test]fn privilege(){assert_eq!(sanitize(u64::MAX)&((3<<12)|(1<<14)|(1<<17)),0);}
