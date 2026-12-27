use crate::{heap::Heap, Error};
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum State {
    Ready,
    Running,
    Blocked,
    Terminated,
}
#[derive(Clone, Copy)]
pub struct Thread {
    pub id: u64,
    pub state: State,
}
pub struct RoundRobin<const N: usize> {
    slots: [Option<Thread>; N],
    current: Option<usize>,
}
impl<const N: usize> RoundRobin<N> {
    pub const fn new() -> Self {
        Self {
            slots: [None; N],
            current: None,
        }
    }
    pub fn add(&mut self, id: u64) -> Result<(), Error> {
        if id == 0 || self.slots.iter().flatten().any(|t| t.id == id) {
            return Err(Error::Invalid);
        }
        let slot = self
            .slots
            .iter_mut()
            .find(|s| s.is_none())
            .ok_or(Error::Full)?;
        *slot = Some(Thread {
            id,
            state: State::Ready,
        });
        Ok(())
    }
    /// A task ID becomes reusable only after all of its buffers have been cleared.
    /// The caller serializes scheduling and heap access on the bootstrap CPU.
    pub fn terminate<const K: usize>(
        &mut self,
        id: u64,
        heap: &mut Heap<'_, K>,
    ) -> Result<usize, Error> {
        let pos = self
            .slots
            .iter()
            .position(|t| t.is_some_and(|thread| thread.id == id))
            .ok_or(Error::Invalid)?;
        let freed = heap.release_owner(id);
        self.slots[pos] = None;
        if self.current == Some(pos) {
            self.current = None;
        }
        Ok(freed)
    }
    pub fn next(&mut self) -> Option<u64> {
        if N == 0 {
            return None;
        }
        let start = self.current.map_or(0, |i| (i + 1) % N);
        if let Some(i) = self.current.take() {
            if let Some(t) = self.slots[i].as_mut() {
                if t.state == State::Running {
                    t.state = State::Ready
                }
            }
        }
        for step in 0..N {
            let i = (start + step) % N;
            if let Some(t) = self.slots[i].as_mut() {
                if t.state == State::Ready {
                    t.state = State::Running;
                    self.current = Some(i);
                    return Some(t.id);
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn terminate_reclaims_before_recycling_a_task_id() {
        let mut bytes = [0; 512];
        let mut heap = Heap::<4>::new(&mut bytes);
        let mut rr = RoundRobin::<2>::new();
        rr.add(1).unwrap();
        rr.add(2).unwrap();
        assert_eq!(rr.next(), Some(1));
        let a = heap.allocate(1, 256, 1).unwrap();
        heap.get(1, a).unwrap().fill(42);
        let b = heap.allocate(2, 256, 1).unwrap();
        heap.get(2, b).unwrap().fill(55);
        assert_eq!(rr.terminate(3, &mut heap), Err(Error::Invalid));
        assert_eq!(heap.stats().free, 0);
        assert_eq!(rr.terminate(1, &mut heap), Ok(1));
        assert_eq!(rr.terminate(1, &mut heap), Err(Error::Invalid));
        assert_eq!(rr.next(), Some(2));
        rr.add(1).unwrap();
        let c = heap.allocate(1, 256, 1).unwrap();
        assert_eq!(heap.get(1, a), Err(Error::Invalid));
        assert_eq!(heap.get(1, c).unwrap(), &[0; 256]);
        assert_eq!(heap.get(2, b).unwrap(), &[55; 256]);
        assert_eq!(rr.terminate(1, &mut heap), Ok(1));
        assert_eq!(rr.terminate(2, &mut heap), Ok(1));
        assert_eq!(rr.next(), None);
        assert_eq!(heap.stats().largest, 512);
    }
}
