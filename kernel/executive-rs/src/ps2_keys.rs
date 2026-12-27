pub fn ascii_set1(code: u8, shift: bool) -> Option<u8> {
    let a = match code {
        2..=11 => b"1234567890"[(code - 2) as usize],
        16..=25 => b"qwertyuiop"[(code - 16) as usize],
        30..=38 => b"asdfghjkl"[(code - 30) as usize],
        44..=50 => b"zxcvbnm"[(code - 44) as usize],
        53 => {
            if shift {
                b'?'
            } else {
                b'/'
            }
        }
        57 => b' ',
        28 => b'\n',
        14 => 8,
        _ => return None,
    };
    Some(if shift && a.is_ascii_lowercase() {
        a.to_ascii_uppercase()
    } else if shift && (2..=11).contains(&code) {
        b"!@#$%^&*()"[(code - 2) as usize]
    } else {
        a
    })
}

use crate::event_queue::Queue;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Down,
    Repeat,
    Up,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Key {
    pub scan: u8,
    pub action: Action,
    pub ascii: Option<u8>,
}

pub struct Keyboard<const N: usize> {
    queue: Queue<Key, N>,
    pressed: [bool; 128],
    skip: u8,
    pub downs: u64,
    pub ups: u64,
    pub repeats: u64,
    pub lost: u64,
}
impl<const N: usize> Keyboard<N> {
    pub const fn new() -> Self {
        Self {
            queue: Queue::new(),
            pressed: [false; 128],
            skip: 0,
            downs: 0,
            ups: 0,
            repeats: 0,
            lost: 0,
        }
    }

    /// The HAL supplies translated set 1. Ignore extended sequences rather
    /// than misinterpreting their suffix as ordinary text or shifts.
    pub fn feed(&mut self, byte: u8) {
        if self.skip != 0 {
            self.skip -= 1;
            return;
        }
        match byte {
            0xe0 => {
                self.skip = 1;
                return;
            }
            0xe1 => {
                self.skip = 5;
                return;
            }
            0 | 0xff => {
                self.pressed.fill(false);
                self.lost = self.lost.saturating_add(1);
                return;
            }
            _ => {}
        }
        let scan = byte & 0x7f;
        let index = scan as usize;
        let action = if byte & 0x80 != 0 {
            if !self.pressed[index] {
                return;
            }
            self.pressed[index] = false;
            self.ups = self.ups.saturating_add(1);
            Action::Up
        } else if self.pressed[index] {
            self.repeats = self.repeats.saturating_add(1);
            Action::Repeat
        } else {
            self.pressed[index] = true;
            self.downs = self.downs.saturating_add(1);
            Action::Down
        };
        let shifted = self.pressed[42] || self.pressed[54];
        let ascii = if action == Action::Up {
            None
        } else {
            ascii_set1(scan, shifted)
        };
        if self
            .queue
            .push(Key {
                scan,
                action,
                ascii,
            })
            .is_err()
        {
            self.lost = self.lost.saturating_add(1);
        }
    }
    pub fn pop(&mut self) -> Option<Key> {
        self.queue.pop()
    }
}

pub struct Line {
    chars: [u8; 32],
    len: usize,
}
impl Line {
    pub const fn new() -> Self {
        Self {
            chars: [0; 32],
            len: 0,
        }
    }
    pub fn text(&self) -> &[u8] {
        &self.chars[..self.len]
    }
    pub fn apply(&mut self, event: Key) -> Option<u8> {
        let c = event.ascii?.to_ascii_lowercase();
        match c {
            b'\n' if event.action == Action::Down => {
                let command = match self.text() {
                    b"" => None,
                    b"?" | b"help" => Some(b'?'),
                    b"m" | b"mem" | b"memory" => Some(b'm'),
                    b"h" | b"heap" => Some(b'h'),
                    b"l" | b"log" => Some(b'l'),
                    b"cpu" | b"s" | b"tasks" => Some(b's'),
                    b"v" | b"video" => Some(b'v'),
                    b"i" | b"time" => Some(b'i'),
                    b"p" | b"pci" => Some(b'p'),
                    b"o" | b"keys" => Some(b'o'),
                    b"n" | b"ipc" => Some(b'n'),
                    b"z" | b"user" => Some(b'z'),
                    b"clear" => Some(b'c'),
                    _ => Some(0),
                };
                self.len = 0;
                return command;
            }
            8 => self.len = self.len.saturating_sub(1),
            32..=126 if self.len < self.chars.len() => {
                self.chars[self.len] = c;
                self.len += 1;
            }
            _ => {}
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edges_repeat_and_two_shifts() {
        let mut keys = Keyboard::<12>::new();
        for b in [42, 54, 170, 30, 30, 158, 182, 30, 158] {
            keys.feed(b);
        }
        for _ in 0..3 {
            keys.pop();
        }
        assert_eq!(keys.pop().unwrap().ascii, Some(b'A'));
        assert_eq!(keys.pop().unwrap().action, Action::Repeat);
        assert_eq!(keys.pop().unwrap().ascii, None);
        keys.pop();
        assert_eq!(keys.pop().unwrap().ascii, Some(b'a'));
        assert_eq!((keys.downs, keys.repeats, keys.ups), (4, 1, 4));
    }
    #[test]
    fn extended_codes_never_submit_input_or_stick_a_shift() {
        let mut keys = Keyboard::<3>::new();
        for b in [0xe0, 28, 0xe0, 42, 0xe1, 29, 69, 225, 157, 197, 50] {
            keys.feed(b);
        }
        assert_eq!(keys.pop().unwrap().ascii, Some(b'm'));
        assert_eq!(keys.pop(), None);
    }
    #[test]
    fn overflow_preserves_state_and_drops_new_events() {
        let mut keys = Keyboard::<1>::new();
        keys.feed(50);
        keys.feed(178);
        assert_eq!(keys.pop().unwrap().action, Action::Down);
        assert_eq!(keys.lost, 1);
        keys.feed(50);
        assert_eq!(keys.pop().unwrap().action, Action::Down);
        let mut none = Keyboard::<0>::new();
        none.feed(50);
        assert_eq!(none.lost, 1);
    }
    #[test]
    fn edit_bound_and_enter_repeat() {
        let mut keys = Keyboard::<16>::new();
        let mut line = Line::new();
        for code in [50, 50, 178, 14, 142, 18, 146, 50, 178, 28, 28, 156] {
            keys.feed(code);
        }
        let mut command = None;
        while let Some(k) = keys.pop() {
            if let Some(c) = line.apply(k) {
                assert!(command.replace(c).is_none());
            }
        }
        assert_eq!(command, Some(b'm'));
        assert!(line.text().is_empty());
        for _ in 0..40 {
            line.apply(Key {
                scan: 16,
                action: Action::Down,
                ascii: Some(b'q'),
            });
        }
        assert_eq!(line.text().len(), 32);
        assert_eq!(
            line.apply(Key {
                scan: 28,
                action: Action::Down,
                ascii: Some(b'\n')
            }),
            Some(0)
        );
    }
}
