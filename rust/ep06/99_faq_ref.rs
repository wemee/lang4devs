fn main() {
    let mut a = vec![1, 2, 2, 3];
    for x in &a {
        if *x == 2 { a.remove(1); }
    }
    println!("{a:?}");
}
