//! A bounded FIFO between two kernel-assigned process identities. A channel
//! owns its handle table. Retain the table across close/rebind so generations
//! never restart when a process ID or an endpoint slot is recycled.
use crate::{Error, Handle, Mailbox, Message, Table, READ, TRANSFER, WRITE};
const QUEUE: u64 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Endpoint(u64);

impl Endpoint {
    fn new(h: Handle) -> Self {
        Self((u64::from(h.generation) << 32) | u64::from(h.slot))
    }
    fn handle(self) -> Handle {
        Handle {
            slot: self.0 as u32,
            generation: (self.0 >> 32) as u32,
        }
    }
    pub fn raw(self) -> u64 {
        self.0
    }
    pub fn from_raw(raw: u64) -> Self {
        Self(raw)
    }
}

pub struct Channel<const N: usize> {
    table: Table<3>,
    sender: Option<(u32, Endpoint)>,
    receiver: Option<(u32, Endpoint)>,
    queue: Mailbox<N>,
}

impl<const N: usize> Channel<N> {
    pub const fn new() -> Self {
        Self {
            table: Table::new(),
            sender: None,
            receiver: None,
            queue: Mailbox::new(),
        }
    }

    pub fn bind(&mut self, from: u32, to: u32) -> Result<(Endpoint, Endpoint), Error> {
        if N == 0 || from == 0 || to == 0 || from == to {
            return Err(Error::Invalid);
        }
        if self.sender.is_some() || self.receiver.is_some() {
            return Err(Error::Denied);
        }
        let owner = self.table.insert(QUEUE, READ | WRITE | TRANSFER)?;
        let write = match self.table.duplicate(owner, WRITE) {
            Ok(w) => w,
            Err(e) => {
                self.table.close(owner)?;
                return Err(e);
            }
        };
        let read = match self.table.duplicate(owner, READ) {
            Ok(r) => r,
            Err(e) => {
                self.table.close(write)?;
                self.table.close(owner)?;
                return Err(e);
            }
        };
        self.table.close(owner)?;
        let tx = Endpoint::new(write);
        let rx = Endpoint::new(read);
        self.sender = Some((from, tx));
        self.receiver = Some((to, rx));
        Ok((tx, rx))
    }

    fn check(&self, pid: u32, key: Endpoint, right: u32) -> Result<(), Error> {
        if self.table.resolve(key.handle(), right)? != QUEUE {
            return Err(Error::Denied);
        }
        let assigned = if right == WRITE {
            self.sender
        } else {
            self.receiver
        };
        if assigned != Some((pid, key)) {
            return Err(Error::Denied);
        }
        Ok(())
    }

    /// The kernel passes its active PID. User bytes never select the sender.
    pub fn send(&mut self, pid: u32, key: Endpoint, bytes: &[u8]) -> Result<(), Error> {
        self.check(pid, key, WRITE)?;
        if bytes.is_empty() || bytes.len() > 64 {
            return Err(Error::Invalid);
        }
        let mut m = Message {
            opcode: pid,
            length: bytes.len() as u32,
            payload: [0; 64],
        };
        m.payload[..bytes.len()].copy_from_slice(bytes);
        self.queue.send(m)
    }

    /// A rejected destination must leave the entire front message queued.
    pub fn receive(
        &mut self,
        pid: u32,
        key: Endpoint,
        copy: impl FnOnce(&[u8]) -> Result<(), Error>,
    ) -> Result<(u32, usize), Error> {
        self.check(pid, key, READ)?;
        let front = self.queue.front()?;
        let n = front.length as usize;
        copy(&front.payload[..n])?;
        let sent = self.queue.receive()?;
        Ok((sent.opcode, n))
    }

    /// Retire the writer at process exit while preserving queued data.
    pub fn finish_sender(&mut self, pid: u32) -> Result<(), Error> {
        let (owner, tx) = self.sender.ok_or(Error::Invalid)?;
        if owner != pid {
            return Err(Error::Denied);
        }
        self.table.close(tx.handle())?;
        self.sender = None;
        Ok(())
    }

    /// Kernel teardown, including a failed receiver or undelivered messages.
    pub fn close(&mut self) -> Result<(), Error> {
        if let Some((id, _)) = self.sender {
            self.finish_sender(id)?;
        }
        if let Some((_, rx)) = self.receiver {
            self.table.close(rx.handle())?;
            self.receiver = None;
        }
        while self.queue.receive().is_ok() {}
        Ok(())
    }

    pub fn idle(&self) -> bool {
        self.sender.is_none()
            && self.receiver.is_none()
            && self.queue.len == 0
            && self.table.entries.iter().all(|e| !e.live)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rights_cannot_be_increased_or_used_by_another_identity() {
        let mut q = Channel::<2>::new();
        let (tx, rx) = q.bind(8, 9).unwrap();
        assert_eq!(q.table.duplicate(tx.handle(), READ), Err(Error::Denied));
        assert_eq!(q.table.duplicate(rx.handle(), WRITE), Err(Error::Denied));
        assert_eq!(q.send(9, tx, b"x"), Err(Error::Denied));
        assert_eq!(q.send(8, rx, b"x"), Err(Error::Denied));
        assert_eq!(q.receive(8, rx, |_| panic!()), Err(Error::Denied));
        assert_eq!(q.receive(9, tx, |_| panic!()), Err(Error::Denied));
        assert_eq!(
            q.send(8, Endpoint::from_raw(0), b"bad"),
            Err(Error::Invalid)
        );
        assert_eq!(q.bind(1, 2), Err(Error::Denied));
        assert_eq!(q.finish_sender(9), Err(Error::Denied));
        q.close().unwrap();
        assert!(q.idle());
    }
    #[test]
    fn copied_fifo_survives_sender_exit_and_receive_failure() {
        let mut q = Channel::<2>::new();
        let (tx, rx) = q.bind(8, 9).unwrap();
        let mut msg = *b"PING";
        q.send(8, tx, &msg).unwrap();
        msg[1] = b'O';
        q.send(8, tx, &msg).unwrap();
        assert_eq!(q.send(8, tx, &msg), Err(Error::Full));
        q.finish_sender(8).unwrap();
        assert_eq!(q.send(8, tx, &msg), Err(Error::Invalid));
        assert_eq!(q.receive(9, rx, |_| Err(Error::Denied)), Err(Error::Denied));
        for expected in [b"PING", b"PONG"] {
            assert_eq!(
                q.receive(9, rx, |data| {
                    assert_eq!(data, expected);
                    Ok(())
                }),
                Ok((8, 4))
            );
        }
        assert_eq!(q.receive(9, rx, |_| panic!()), Err(Error::Empty));
        q.close().unwrap();
        assert!(q.idle());
    }
    #[test]
    fn slot_reuse_never_accepts_old_generation_or_old_data() {
        let mut q = Channel::<1>::new();
        let mut stale = None;
        for _ in 0..1024 {
            let (tx, rx) = q.bind(8, 9).unwrap();
            if let Some((oldtx, oldrx)) = stale {
                assert_ne!(tx, oldtx);
                assert_ne!(rx, oldrx);
                assert_eq!(q.send(8, oldtx, b"stale"), Err(Error::Invalid));
                assert_eq!(q.receive(9, oldrx, |_| panic!()), Err(Error::Invalid));
            }
            assert_eq!(q.receive(9, rx, |_| panic!()), Err(Error::Empty));
            q.send(8, tx, b"left unread").unwrap();
            q.close().unwrap();
            assert!(q.idle());
            stale = Some((tx, rx));
        }
    }
    #[test]
    fn reject_invalid_dimensions_and_oversized_messages() {
        assert_eq!(Channel::<0>::new().bind(1, 2), Err(Error::Invalid));
        let mut q = Channel::<1>::new();
        assert_eq!(q.bind(1, 1), Err(Error::Invalid));
        assert_eq!(q.bind(0, 1), Err(Error::Invalid));
        let (tx, _) = q.bind(1, 2).unwrap();
        for bytes in [&[][..], &[0; 65][..]] {
            assert_eq!(q.send(1, tx, bytes), Err(Error::Invalid));
        }
        assert_eq!(q.send(1, tx, &[7; 64]), Ok(()));
    }
}
