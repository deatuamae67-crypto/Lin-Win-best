//! One wrapping, monotonic interrupt counter. Intervals and observation
//! gaps must be shorter than half the counter's range.
use crate::Error;
pub fn expired(now: u64, deadline: u64) -> bool {
    now.wrapping_sub(deadline) < (1u64 << 63)
}
#[test]
fn wrap() {
    assert!(expired(0, u64::MAX));
    assert!(!expired(u64::MAX, 0));
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Ready,
    TimedOut,
    PollLimit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wait {
    pub start: u64,
    pub end: u64,
    pub outcome: Outcome,
}

/// Check the deadline before each device probe. The independent iteration
/// budget still guarantees termination if IRQ delivery stops. Neither clock
/// nor ready may block. Do not equate poll-budget exhaustion with a timeout.
pub fn wait_for(
    ticks: u64,
    limit: usize,
    mut clock: impl FnMut() -> u64,
    mut ready: impl FnMut() -> bool,
) -> Result<Wait, Error> {
    if ticks >= 1 << 63 || limit == 0 {
        return Err(Error::Invalid);
    }
    let start = clock();
    let deadline = start.wrapping_add(ticks);
    let mut now = start;
    for _ in 0..limit {
        if expired(now, deadline) {
            return Ok(Wait {
                start,
                end: now,
                outcome: Outcome::TimedOut,
            });
        }
        if ready() {
            return Ok(Wait {
                start,
                end: now,
                outcome: Outcome::Ready,
            });
        }
        core::hint::spin_loop();
        now = clock();
    }
    let outcome = if expired(now, deadline) {
        Outcome::TimedOut
    } else {
        Outcome::PollLimit
    };
    Ok(Wait {
        start,
        end: now,
        outcome,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_without_clock_or_response() {
        let mut polls = 0;
        let result = wait_for(
            3,
            8,
            || 7,
            || {
                polls += 1;
                false
            },
        )
        .unwrap();
        assert_eq!(polls, 8);
        assert_eq!(
            result,
            Wait {
                start: 7,
                end: 7,
                outcome: Outcome::PollLimit
            }
        );
    }
    #[test]
    fn deadline_across_wrap_no_late_probe() {
        let mut time = [u64::MAX - 1, u64::MAX, 0, 1].into_iter();
        let mut polls = 0;
        let result = wait_for(
            3,
            4,
            || time.next().unwrap(),
            || {
                polls += 1;
                false
            },
        )
        .unwrap();
        assert_eq!(polls, 3);
        assert_eq!(
            result,
            Wait {
                start: u64::MAX - 1,
                end: 1,
                outcome: Outcome::TimedOut
            }
        );
    }
    #[test]
    fn ready_before_deadline_and_last_tick_at_budget() {
        let mut first = true;
        let mut now = 10;
        let r = wait_for(
            3,
            2,
            || {
                now += 1;
                now
            },
            || {
                let ready = !first;
                first = false;
                ready
            },
        )
        .unwrap();
        assert_eq!(
            r,
            Wait {
                start: 11,
                end: 12,
                outcome: Outcome::Ready
            }
        );
        let r = wait_for(
            2,
            2,
            || {
                now += 1;
                now
            },
            || false,
        )
        .unwrap();
        assert_eq!(r.outcome, Outcome::TimedOut);
    }
    #[test]
    fn immediate_and_invalid_waits_do_not_touch_device() {
        let r = wait_for(0, 1, || 3, || panic!()).unwrap();
        assert_eq!(r.outcome, Outcome::TimedOut);
        assert_eq!(wait_for(1 << 63, 3, || 0, || panic!()), Err(Error::Invalid));
        assert_eq!(wait_for(1, 0, || 0, || panic!()), Err(Error::Invalid));
    }
}
