#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Class{Ide,Ahci,Nvme,Ethernet,Display,Audio,Usb,Other}
pub fn classify(base:u8,sub:u8,interface:u8)->Class{match(base,sub,interface){(1,1,_)=>Class::Ide,(1,6,1)=>Class::Ahci,(1,8,2)=>Class::Nvme,(2,0,_)=>Class::Ethernet,(3,_,_)=>Class::Display,(4,1|3,_)=>Class::Audio,(12,3,_)=>Class::Usb,_=>Class::Other}}
