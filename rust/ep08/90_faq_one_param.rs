fn first(s: &str) -> &str {
    &s[0..1]
}

fn main() {
    println!("{}", first("foo"));
}
