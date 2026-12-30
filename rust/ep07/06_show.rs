fn show(s: &str) {
    println!("{s}");
}

fn main() {
    let name = String::from("bar");
    show("foo");
    show(&name);
}
