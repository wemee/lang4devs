use std::{sync::Mutex, thread};

fn add(n: &Mutex<i32>) {
    for _ in 0..1_000_000 {
        let old = *n.lock().unwrap();
        *n.lock().unwrap() = old + 1;
    }
}

fn main() {
    let n = Mutex::new(0);
    thread::scope(|s| {
        s.spawn(|| add(&n));
        s.spawn(|| add(&n));
    });
    println!("{}", n.lock().unwrap());
}
