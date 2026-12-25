pub fn valid(write:bool,execute:bool,user:bool,global:bool)->bool{!(write&&execute||user&&global)} #[test]fn wx(){assert!(!valid(true,true,false,false));}
