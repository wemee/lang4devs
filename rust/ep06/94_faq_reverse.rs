fn main() {
    let mut a = vec![1, 2, 2, 3];
    for i in (0..a.len()).rev() {
        if a[i] == 2 { a.remove(i); }
    }
    println!("{a:?}");
}
