use std::{sync::atomic::{AtomicI32, Ordering}, thread};

fn main() {
    let n = AtomicI32::new(0);
    thread::scope(|s| {
        for _ in 0..2 {
            s.spawn(|| {
                for _ in 0..1_000_000 { n.fetch_add(1, Ordering::Relaxed); }
            });
        }
    });
    println!("{}", n.into_inner());
}
