fn main() {
    let caught = std::panic::catch_unwind(|| {
        let none: Option<i32> = None;
        none.unwrap()
    });
    println!("{}", caught.is_err());
}
