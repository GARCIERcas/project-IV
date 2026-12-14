use iv_core::staging::{Error, Pool, PAGE_BYTES};
use std::thread;
use std::time::Duration;
const NOW: Duration = Duration::ZERO;

#[test]
fn budget_overflow_and_unknown_topology_are_rejected() {
    for counts in [&[][..], &[0], &[usize::MAX, 1], &[1, 2], &[1; 65]] {
        assert!(matches!(
            Pool::new(counts, 2 * PAGE_BYTES),
            Err(Error::Configuration)
        ));
    }
    let pool = Pool::new(&[1], PAGE_BYTES).unwrap();
    assert!(matches!(pool.acquire(1, NOW), Err(Error::Domain)));
}

#[test]
fn asymmetric_domains_prefer_local_and_recycle_clean_storage() {
    let pool = Pool::new(&[1, 2], 3 * PAGE_BYTES).unwrap();
    let mut local = pool.acquire(0, NOW).unwrap();
    assert_eq!(local.home(), 0);
    local.bytes().fill(42);
    let fallback = pool.acquire(0, NOW).unwrap();
    assert_eq!(fallback.home(), 1);
    let second = pool.acquire(1, NOW).unwrap();
    assert!(matches!(pool.acquire(1, NOW), Err(Error::Timeout)));
    drop(local);
    let mut fresh = pool.acquire(0, NOW).unwrap();
    assert!(fresh.bytes().iter().all(|v| *v == 0));
    drop((fallback, second, fresh));
    let stats = pool.stats().unwrap();
    assert_eq!((stats.active, stats.peak, stats.borrowed), (0, 3, 1));
}

#[test]
fn closing_wakes_waiters_but_preserves_inflight_page() {
    let pool = Pool::new(&[1], PAGE_BYTES).unwrap();
    let mut owned = pool.acquire(0, NOW).unwrap();
    owned.bytes()[0] = 19;
    let (tx, rx) = std::sync::mpsc::channel();
    thread::scope(|scope| {
        for _ in 0..4 {
            let tx = tx.clone();
            let worker = pool.clone();
            scope.spawn(move || {
                tx.send(()).unwrap();
                assert!(matches!(
                    worker.acquire(0, Duration::from_secs(2)),
                    Err(Error::Closed)
                ));
            });
        }
        for _ in 0..4 {
            rx.recv_timeout(Duration::from_secs(2)).unwrap();
        }
        pool.close().unwrap();
    });
    assert_eq!(owned.bytes()[0], 19);
    drop(owned);
    assert_eq!(pool.stats().unwrap().active, 0);
    assert!(matches!(pool.acquire(0, NOW), Err(Error::Closed)));
}

#[test]
fn concurrent_page_handoffs_respect_payload_limit() {
    let pool = Pool::new(&[1, 2], 3 * PAGE_BYTES).unwrap();
    thread::scope(|scope| {
        for id in 1..=8u8 {
            let pool = &pool;
            scope.spawn(move || {
                for _ in 0..256 {
                    let mut page = pool
                        .acquire(usize::from(id % 2), Duration::from_secs(3))
                        .unwrap();
                    assert_eq!(page.bytes()[0], 0);
                    page.bytes().fill(id);
                    thread::yield_now();
                    assert_eq!(page.bytes()[PAGE_BYTES - 1], id);
                }
            });
        }
    });
    let stats = pool.stats().unwrap();
    assert_eq!(stats.active, 0);
    assert!((1..=3).contains(&stats.peak));
}
