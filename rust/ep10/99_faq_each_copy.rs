use std::thread;

fn main() {
    let mut n = 0;
    let a = thread::spawn(move || {
        for _ in 0..1_000_000 { n += 1; }
        n
    });
    let b = thread::spawn(move || {
        for _ in 0..1_000_000 { n += 1; }
        n
    });
    println!("{} {}", a.join().unwrap(), b.join().unwrap());
    println!("{n}");
}
