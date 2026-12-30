fn make() -> &str {
    let s = String::from("foo");
    &s
}

fn main() {
    println!("{}", make());
}
