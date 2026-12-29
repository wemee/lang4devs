fn main() {
    let mut v = vec![1, 2, 3];
    v.push(4);
    Vec::push(&mut v, 5);
    println!("{v:?}");
}
