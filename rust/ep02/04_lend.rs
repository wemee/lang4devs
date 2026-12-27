fn main() {
    let a = vec![1, 2, 3];
    let b = &a;
    b.push(4);
    println!("{b:?}");
}
