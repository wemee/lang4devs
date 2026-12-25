fn show(v: Vec<i32>) {
    println!("{v:?}");
}

fn main() {
    let a = vec![1, 2, 3];
    show(a);
    println!("{a:?}");
}
