fn main() {
    let a = vec![1, 2, 3];
    let c = vec![9];
    let mut b = &a;
    println!("{b:?}");
    b = &c;
    println!("{b:?}");
}
