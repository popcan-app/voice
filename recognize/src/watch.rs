use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

pub struct Watch {
    state: Mutex<State>,
    idle: Duration,
    stuck: Duration,
}

struct State {
    next: u64,
    working: BTreeMap<u64, Instant>,
    peers: usize,
    quiet_since: Instant,
}

#[derive(Debug, PartialEq)]
pub enum Verdict {
    Go,
    Idle,
    Stuck,
}

pub struct Working<'a>(&'a Watch, u64);
pub struct Peer<'a>(&'a Watch);

impl Watch {
    pub fn new(idle: Duration, stuck: Duration) -> Watch {
        Watch { state: Mutex::new(State { next: 0, working: BTreeMap::new(), peers: 0, quiet_since: Instant::now() }), idle, stuck }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn enter(&self) -> Working<'_> {
        let mut s = self.lock();
        let id = s.next;
        s.next += 1;
        s.working.insert(id, Instant::now());
        Working(self, id)
    }

    pub fn peer(&self, most: usize) -> Option<Peer<'_>> {
        let mut s = self.lock();
        if s.peers >= most {
            return None;
        }
        s.peers += 1;
        Some(Peer(self))
    }

    pub fn verdict(&self, now: Instant) -> Verdict {
        let s = self.lock();
        if s.working.values().any(|t| now.saturating_duration_since(*t) > self.stuck) {
            return Verdict::Stuck;
        }
        if s.peers == 0 && !self.idle.is_zero() && now.saturating_duration_since(s.quiet_since) >= self.idle {
            return Verdict::Idle;
        }
        Verdict::Go
    }
}

impl Drop for Working<'_> {
    fn drop(&mut self) {
        self.0.lock().working.remove(&self.1);
    }
}

impl Drop for Peer<'_> {
    fn drop(&mut self) {
        let mut s = self.0.lock();
        s.peers -= 1;
        s.quiet_since = Instant::now();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_counts_only_without_peers_and_a_stuck_step_is_seen() {
        let w = Watch::new(Duration::from_secs(60), Duration::from_secs(30));
        let later = |s| Instant::now() + Duration::from_secs(s);
        assert_eq!(w.verdict(later(10)), Verdict::Go);
        assert_eq!(w.verdict(later(61)), Verdict::Idle);
        let p = w.peer(1).unwrap();
        assert!(w.peer(1).is_none());
        assert_eq!(w.verdict(later(61)), Verdict::Go);
        let e = w.enter();
        assert_eq!(w.verdict(later(20)), Verdict::Go);
        assert_eq!(w.verdict(later(31)), Verdict::Stuck);
        drop(e);
        assert_eq!(w.verdict(later(31)), Verdict::Go);
        drop(p);
        assert_eq!(w.verdict(later(61)), Verdict::Idle);
        assert!(w.peer(1).is_some());
    }
}
