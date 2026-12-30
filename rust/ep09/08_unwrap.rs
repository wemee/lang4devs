fn find(id: u32) -> Option<String> {
    if id == 1 { Some("Amy".to_string()) } else { None }
}

fn main() {
    let name = find(2).unwrap();
    println!("{name}");
}
