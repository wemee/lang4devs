fn show(v: &[i32]) {
    println!("{v:?}");
}

fn main() {
    let a = vec![1, 2, 3];
    show(&a);
    show(&[4, 5]);
}
