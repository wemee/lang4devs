fn main() {
    println!("{}", size_of::<&str>());
    println!("{}", size_of::<String>());
    println!("{}", size_of::<&String>());
}
