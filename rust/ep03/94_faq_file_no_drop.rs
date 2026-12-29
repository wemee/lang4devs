#[derive(Clone, Copy)]
struct File { fd: i32 }

fn send(f: File) {
    println!("送出 {}", f.fd);
}

fn main() {
    let a = File { fd: 3 };
    send(a);
    send(a);
}
