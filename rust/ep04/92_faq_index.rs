fn get(v: &[i32], i: usize) -> i32 {
    v[i]
}

fn main() {
    println!("{}", get(&[1, 2, 3], 5));
}
