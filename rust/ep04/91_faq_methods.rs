fn main() {
    let a: i8 = 89;
    let b: i8 = 55;
    println!("{:?}", a.checked_add(b));
    println!("{}", a.wrapping_add(b));
    println!("{}", a.saturating_add(b));
    println!("{:?}", a.overflowing_add(b));
}
