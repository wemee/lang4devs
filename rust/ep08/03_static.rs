fn make() -> &'static str {
    let s = String::from("foo");
    &s
}

fn main() {
    println!("{}", make());
}
