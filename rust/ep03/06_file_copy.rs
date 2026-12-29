#[derive(Clone, Copy)]
struct File { fd: i32 }

impl Drop for File {
    fn drop(&mut self) {
        println!("關掉 {}", self.fd);
    }
}

fn send(f: File) {
    println!("送出 {}", f.fd);
}

fn main() {
    let a = File { fd: 3 };
    send(a);
    send(a);
}
