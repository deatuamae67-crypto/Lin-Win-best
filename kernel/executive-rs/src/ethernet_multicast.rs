pub fn ipv4(ip:[u8;4])->Option<[u8;6]>{if ip[0]&240!=224{return None}Some([1,0,94,ip[1]&127,ip[2],ip[3]])} #[test]fn mapping(){assert_eq!(ipv4([224,0,0,1]),Some([1,0,94,0,0,1]));}
