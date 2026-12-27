fn main() {
    let mut n = 3;
    let p = &n;
    n = 4;
    println!("{p}");
}
