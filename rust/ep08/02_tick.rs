fn make<'a>() -> &'a str {
    let s = String::from("foo");
    &s
}

fn main() {
    println!("{}", make());
}
