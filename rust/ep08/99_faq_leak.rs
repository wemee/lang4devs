fn make() -> &'static str {
    let s = String::from("foo");
    s.leak()
}

fn main() {
    println!("{}", make());
}
