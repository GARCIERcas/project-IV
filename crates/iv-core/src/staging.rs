//! Fixed-budget staging pages for synthetic streaming workloads.
//! An owned lease can travel to a worker and is returned on drop. Cache
//! domain IDs are caller-supplied preferences, never OS affinity claims.
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

/// Size of one independently owned buffer.
pub const PAGE_BYTES: usize = 4096;
const MAX_PAGES: usize = 16384;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Explicit admission and lifecycle errors.
pub enum Error {
    /// Invalid topology or budget.
    Configuration,
    /// Worker domain does not exist.
    Domain,
    /// No page became available before the timeout.
    Timeout,
    /// Further admissions were cancelled.
    Closed,
    /// Internal state was interrupted. Stop admitting work.
    Poisoned,
    /// Allocation failed during initialization.
    Allocation,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
/// Observations taken under the allocation lock.
pub struct Stats {
    /// Outstanding buffers.
    pub active: usize,
    /// Largest number checked out simultaneously.
    pub peak: usize,
    /// Requests fulfilled by a different free list.
    pub borrowed: u64,
}

#[repr(align(64))]
struct Page([u8; PAGE_BYTES]);
struct State {
    free: Vec<Vec<Box<[Page]>>>,
    stats: Stats,
    closed: bool,
}
struct Shared {
    state: Mutex<State>,
    ready: Condvar,
}

/// Shared bounded pool. Only allocation and recycling take the lock.
#[derive(Clone)]
pub struct Pool(Arc<Shared>);

/// Exclusive storage. Drop only after the actual consumer is finished.
pub struct Lease {
    owner: Pool,
    home: usize,
    storage: Box<[Page]>,
}

impl Pool {
    /// Reserve all payload bytes up front. Counts describe logical L3 domains.
    /// The budget covers payload only, excluding fixed bookkeeping.
    pub fn new(counts: &[usize], budget: usize) -> Result<Self, Error> {
        if counts.is_empty() || counts.len() > 64 || counts.contains(&0) {
            return Err(Error::Configuration);
        }
        let total = counts
            .iter()
            .try_fold(0usize, |sum, n| sum.checked_add(*n))
            .ok_or(Error::Configuration)?;
        if total > MAX_PAGES || total > budget / PAGE_BYTES {
            return Err(Error::Configuration);
        }
        let mut free = Vec::with_capacity(counts.len());
        for &count in counts {
            let mut list = Vec::with_capacity(count);
            for _ in 0..count {
                let mut storage = Vec::new();
                storage
                    .try_reserve_exact(1)
                    .map_err(|_| Error::Allocation)?;
                storage.push(Page([0; PAGE_BYTES]));
                list.push(storage.into_boxed_slice());
            }
            free.push(list);
        }
        Ok(Self(Arc::new(Shared {
            state: Mutex::new(State {
                free,
                closed: false,
                stats: Stats::default(),
            }),
            ready: Condvar::new(),
        })))
    }

    /// Take a local page first, then any available page. Zero timeout never waits.
    pub fn acquire(&self, domain: usize, wait: Duration) -> Result<Lease, Error> {
        let state = self.0.state.lock().map_err(|_| Error::Poisoned)?;
        if domain >= state.free.len() {
            return Err(Error::Domain);
        }
        let (mut state, _) = self
            .0
            .ready
            .wait_timeout_while(state, wait, |s| {
                !s.closed && s.free.iter().all(Vec::is_empty)
            })
            .map_err(|_| Error::Poisoned)?;
        if state.closed {
            return Err(Error::Closed);
        }
        for offset in 0..state.free.len() {
            let home = (domain + offset) % state.free.len();
            if let Some(storage) = state.free[home].pop() {
                let stats = &mut state.stats;
                stats.active += 1;
                stats.peak = stats.peak.max(stats.active);
                stats.borrowed = stats.borrowed.saturating_add(u64::from(home != domain));
                return Ok(Lease {
                    owner: self.clone(),
                    home,
                    storage,
                });
            }
        }
        Err(Error::Timeout)
    }

    /// Reject new admissions and wake all blocked workers. Existing leases remain valid.
    pub fn close(&self) -> Result<(), Error> {
        self.0.state.lock().map_err(|_| Error::Poisoned)?.closed = true;
        self.0.ready.notify_all();
        Ok(())
    }

    /// Snapshot occupancy and fallback observations.
    pub fn stats(&self) -> Result<Stats, Error> {
        Ok(self.0.state.lock().map_err(|_| Error::Poisoned)?.stats)
    }
}

impl Lease {
    /// Logical free list that owns the backing storage.
    pub fn home(&self) -> usize {
        self.home
    }
    /// Unique access to this page until release.
    pub fn bytes(&mut self) -> &mut [u8; PAGE_BYTES] {
        &mut self.storage[0].0
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        // Clear outside the lock. Never reissue data from a previous job.
        self.bytes().fill(0);
        if let Ok(mut state) = self.owner.0.state.lock() {
            state.stats.active -= 1;
            state.free[self.home].push(std::mem::take(&mut self.storage));
            drop(state);
            self.owner.0.ready.notify_one();
        }
    }
}
