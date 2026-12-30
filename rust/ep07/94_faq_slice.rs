fn main() {
    let name = String::from("hello world");
    let part: &str = &name[0..5];
    println!("{part}");
    println!("{}", name.as_ptr() == part.as_ptr());
}
