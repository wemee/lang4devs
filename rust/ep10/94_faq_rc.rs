use std::{rc::Rc, thread};

fn main() {
    let n = Rc::new(1);
    let a = thread::spawn(move || println!("{n}"));
    a.join().unwrap();
}
