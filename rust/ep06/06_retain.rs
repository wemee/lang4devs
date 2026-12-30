fn main() {
    let mut a = vec![1, 2, 2, 3];
    a.retain(|x| *x != 2);
    println!("{a:?}");
}
