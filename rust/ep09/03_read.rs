use std::fs;

fn main() {
    let text = fs::read_to_string("/no/such/dir/a.txt");
    println!("{}", text.len());
}
