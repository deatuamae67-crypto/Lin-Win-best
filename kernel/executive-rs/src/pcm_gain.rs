pub fn gain(samples:&mut[i16],q15:u16){for s in samples{*s=((i32::from(*s)*i32::from(q15))/32768).clamp(-32768,32767) as i16;}}
