use crate::{deadline_ticks::expired, heap::Heap, Error};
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
    wake_at: [Option<u64>; N],
}
impl<const N: usize> RoundRobin<N> {
    pub const fn new() -> Self {
        Self {
            slots: [None; N],
            current: None,
            wake_at: [None; N],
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
        let pos = self.find(id)?;
        let freed = heap.release_owner(id);
        self.slots[pos] = None;
        self.wake_at[pos] = None;
        if self.current == Some(pos) {
            self.current = None;
        }
        Ok(freed)
    }
    fn find(&self, id: u64) -> Result<usize, Error> {
        self.slots
            .iter()
            .position(|t| t.is_some_and(|thread| thread.id == id))
            .ok_or(Error::Invalid)
    }

    /// Keep the cursor on the outgoing task until dispatch. This preserves
    /// round-robin order even when the running task goes to sleep.
    pub fn block(&mut self, id: u64) -> Result<(), Error> {
        let i = self.find(id)?;
        let t = self.slots[i].as_mut().ok_or(Error::Invalid)?;
        if !matches!(t.state, State::Ready | State::Running) {
            return Err(Error::Denied);
        }
        t.state = State::Blocked;
        self.wake_at[i] = None;
        Ok(())
    }

    pub fn sleep(&mut self, id: u64, now: u64, delay: u64) -> Result<(), Error> {
        if delay == 0 || delay >= 1 << 63 {
            return Err(Error::Invalid);
        }
        let i = self.find(id)?;
        self.block(id)?;
        self.wake_at[i] = Some(now.wrapping_add(delay));
        Ok(())
    }

    pub fn wake(&mut self, id: u64) -> Result<(), Error> {
        let i = self.find(id)?;
        let t = self.slots[i].as_mut().ok_or(Error::Invalid)?;
        if t.state != State::Blocked {
            return Err(Error::Denied);
        }
        self.wake_at[i] = None;
        t.state = State::Ready;
        Ok(())
    }

    /// Consume one interrupt timestamp and dispatch only a runnable task.
    pub fn on_tick(&mut self, now: u64) -> Option<u64> {
        for i in 0..N {
            if self.wake_at[i].is_some_and(|deadline| expired(now, deadline)) {
                if let Some(t) = self.slots[i].as_mut() {
                    if t.state == State::Blocked {
                        t.state = State::Ready;
                    }
                }
                self.wake_at[i] = None;
            }
        }
        self.next()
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

    #[test]
    fn idle_and_wake_at_wrap() {
        let mut rr = RoundRobin::<2>::new();
        rr.add(11).unwrap();
        rr.add(22).unwrap();
        assert_eq!(rr.on_tick(u64::MAX - 2), Some(11));
        rr.sleep(11, u64::MAX - 2, 4).unwrap();
        assert_eq!(rr.on_tick(u64::MAX - 1), Some(22));
        rr.block(22).unwrap();
        assert_eq!(rr.on_tick(u64::MAX), None);
        assert_eq!(rr.on_tick(0), None);
        assert_eq!(rr.on_tick(1), Some(11));
        rr.wake(22).unwrap();
        assert_eq!(rr.on_tick(2), Some(22));
    }

    #[test]
    fn early_wake_cancels_the_old_timer_even_when_reblocked() {
        let mut rr = RoundRobin::<1>::new();
        rr.add(7).unwrap();
        assert_eq!(rr.sleep(7, 0, 0), Err(Error::Invalid));
        assert_eq!(rr.sleep(7, 0, 1 << 63), Err(Error::Invalid));
        assert_eq!(rr.wake(7), Err(Error::Denied));
        assert_eq!(rr.block(8), Err(Error::Invalid));
        rr.sleep(7, 10, 5).unwrap();
        assert_eq!(rr.sleep(7, 10, 1), Err(Error::Denied));
        rr.wake(7).unwrap();
        rr.block(7).unwrap();
        assert_eq!(rr.on_tick(15), None);
        rr.wake(7).unwrap();
        assert_eq!(rr.on_tick(16), Some(7));
    }

    #[test]
    fn exit_discards_timeout_on_slot_reuse() {
        let mut storage = [0; 32];
        let mut heap = Heap::<1>::new(&mut storage);
        let mut rr = RoundRobin::<1>::new();
        rr.add(3).unwrap();
        rr.sleep(3, 0, 10).unwrap();
        rr.terminate(3, &mut heap).unwrap();
        rr.add(3).unwrap();
        rr.block(3).unwrap();
        assert_eq!(rr.on_tick(10), None);
        rr.wake(3).unwrap();
        assert_eq!(rr.on_tick(11), Some(3));
    }

    #[test]
    fn time_slices_keep_exact_order_across_a_blocked_peer() {
        let mut rr = RoundRobin::<2>::new();
        rr.add(2).unwrap();
        rr.add(3).unwrap();
        let mut counts = [0usize; 2];
        for tick in 1..=10000 {
            if tick == 201 {
                rr.sleep(2, tick, 100).unwrap();
            }
            let id = rr.on_tick(tick).unwrap();
            if (201..301).contains(&tick) {
                assert_eq!(id, 3);
            }
            counts[(id - 2) as usize] += 1;
        }
        assert_eq!(counts, [4950, 5050]);
    }
}
