use std::{sync::{Arc, Mutex}, thread};

fn main() {
    let n = Arc::new(Mutex::new(0));
    let hands: Vec<_> = (0..2)
        .map(|_| {
            let n = Arc::clone(&n);
            thread::spawn(move || {
                for _ in 0..1_000_000 { *n.lock().unwrap() += 1; }
            })
        })
        .collect();
    for h in hands { h.join().unwrap(); }
    println!("{}", n.lock().unwrap());
}
