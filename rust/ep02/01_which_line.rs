fn show(v: Vec<i32>) {
    println!("{v:?}");
}

fn main() {
    let a = vec![1, 2, 3];
    println!("{a:?}");
    println!("{a:?}");
    show(a);
    show(a);
}
