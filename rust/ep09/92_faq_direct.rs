fn find(id: u32) -> Option<String> {
    if id == 1 { Some("Amy".to_string()) } else { None }
}

fn main() {
    println!("{}", find(2).to_uppercase());
}
