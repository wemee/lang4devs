use std::fs;
use std::path::Path;

fn main() {
    let _ = fs::write("/no/such/dir/a.txt", "data");
    println!("{}", Path::new("/no/such/dir/a.txt").exists());
}
