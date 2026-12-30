use std::thread;

fn main() {
    let n = 5;
    thread::scope(|s| {
        s.spawn(|| println!("{n}"));
        s.spawn(|| println!("{n}"));
    });
}
