fn upper(s: &mut String) {
    s.replace_range(0..1, "F");
}

fn main() {
    let mut a = String::from("foo");
    upper(&mut a);
    println!("{a}");
    upper("foo");
}
