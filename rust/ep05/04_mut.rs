fn main() {
    let mut a = vec![1, 2, 3];
    let b = &mut a;
    b.push(4);
    println!("{a:?}");
}
