fn main() {
    let a = vec![1, 2, 2, 3];
    let b: Vec<i32> = a.into_iter().filter(|x| *x != 2).collect();
    println!("{b:?}");
}
