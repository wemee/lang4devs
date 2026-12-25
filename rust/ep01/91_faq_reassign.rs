fn main() {
    let mut a = vec![1, 2, 3];
    let b = a;
    a = vec![9];
    println!("{a:?} {b:?}");
}
