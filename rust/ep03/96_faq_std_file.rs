use std::fs::File;

fn send(f: File) {
    println!("{f:?}");
}

fn main() {
    let a = File::open("/dev/null").unwrap();
    send(a);
    send(a);
}
