fn main() {
    let mut a = vec![1, 2, 2, 3];
    for (i, x) in a.iter().enumerate() {
        if *x == 2 { a.remove(i); }
    }
    println!("{a:?}");
}
