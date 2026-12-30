#![deny(unused_must_use)]
use std::fs;

fn main() {
    fs::write("/no/such/dir/a.txt", "data");
    println!("存檔成功");
}
