use std::{sync::{Arc, Barrier, Mutex, mpsc}, thread, time::Duration};

fn main() {
    let x = Arc::new(Mutex::new(0));
    let y = Arc::new(Mutex::new(0));
    let both = Arc::new(Barrier::new(2));
    let (done, wait) = mpsc::channel();
    for flip in [false, true] {
        let (x, y, both, done) = (x.clone(), y.clone(), both.clone(), done.clone());
        thread::spawn(move || {
            let (first, second) = if flip { (y, x) } else { (x, y) };
            let _a = first.lock().unwrap();
            both.wait(); // 兩邊都拿到第一把鎖了
            let _b = second.lock().unwrap();
            done.send(()).unwrap();
        });
    }
    match wait.recv_timeout(Duration::from_secs(2)) {
        Ok(()) => println!("做完了"),
        Err(_) => println!("兩個都卡住"),
    }
}
