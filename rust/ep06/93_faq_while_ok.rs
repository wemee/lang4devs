fn main() {
    let mut a = vec![1, 2, 2, 3];
    let mut i = 0;
    while i < a.len() {
        if a[i] == 2 { a.remove(i); } else { i += 1; }
    }
    println!("{a:?}");
}
