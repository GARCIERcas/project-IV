//! Independent, bounded scheduling and error-semantics probes for Linux and Windows.
#![forbid(unsafe_code)]
use std::sync::mpsc::{sync_channel, RecvTimeoutError, TryRecvError, TrySendError};
use std::thread;
use std::time::{Duration, Instant};

const DEADLINE: Duration = Duration::from_secs(5);

fn handoff(rounds: u32) -> Result<(), &'static str> {
    let (send, recv) = sync_channel::<(u32, Box<[u8; 4096]>)>(1);
    let (done, ack) = sync_channel(1);
    let worker = thread::Builder::new()
        .name("iv-synthetic".into())
        .spawn(move || {
            for (index, mut page) in recv {
                page[0] = (index & 255) as u8;
                page[4095] = !page[0];
                if done.send((index, page)).is_err() {
                    break;
                }
            }
        })
        .map_err(|_| "thread creation")?;
    let mut buffer = Box::new([0; 4096]);
    let start = Instant::now();
    for index in 0..rounds {
        send.try_send((index, buffer))
            .map_err(|_| "worker unavailable")?;
        let wait = DEADLINE
            .checked_sub(start.elapsed())
            .ok_or("overall deadline")?;
        let (seen, page) = ack
            .recv_timeout(wait)
            .map_err(|_| "ack deadline or disconnected")?;
        if seen != index || page[0] != (index & 255) as u8 || page[4095] != !page[0] {
            return Err("handoff mismatch");
        }
        buffer = page;
    }
    drop(send);
    worker.join().map_err(|_| "thread panic")?;
    if ack.try_recv() != Err(TryRecvError::Disconnected) {
        return Err("unexpected extra response");
    }
    Ok(())
}

fn errors() -> Result<(), &'static str> {
    let (tx, rx) = sync_channel(1);
    if rx.recv_timeout(Duration::from_millis(1)) != Err(RecvTimeoutError::Timeout) {
        return Err("empty channel timeout");
    }
    tx.try_send(1).map_err(|_| "initial send")?;
    if tx.try_send(2) != Err(TrySendError::Full(2)) {
        return Err("missing backpressure");
    }
    drop(rx);
    if tx.try_send(3) != Err(TrySendError::Disconnected(3)) {
        return Err("disconnect");
    }
    Ok(())
}

fn clock(samples: usize) -> Result<usize, &'static str> {
    let mut last = Instant::now();
    let mut equal = 0;
    for _ in 0..samples {
        let now = Instant::now();
        if now
            .checked_duration_since(last)
            .ok_or("clock reversed")?
            .is_zero()
        {
            equal += 1;
        }
        last = now;
    }
    Ok(equal)
}

fn main() -> Result<(), &'static str> {
    let equal = clock(100_000)?;
    for _ in 0..100 {
        errors()?;
        handoff(128)?;
    }
    println!(
        "os={} arch={} clock_samples=100000 equal_ticks={equal} handoffs=12800 error_trials=100",
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn memory_visibility_and_shutdown() {
        handoff(512).unwrap();
    }
    #[test]
    fn timeout_full_disconnect() {
        errors().unwrap();
    }
    #[test]
    fn monotonic_clock() {
        clock(10000).unwrap();
    }
}
