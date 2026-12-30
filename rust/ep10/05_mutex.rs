use std::{sync::Mutex, thread};

fn main() {
    let n = Mutex::new(0);
    thread::scope(|s| {
        s.spawn(|| {
            for _ in 0..1_000_000 { *n.lock().unwrap() += 1; }
        });
        s.spawn(|| {
            for _ in 0..1_000_000 { *n.lock().unwrap() += 1; }
        });
    });
    println!("{}", n.lock().unwrap());
}
