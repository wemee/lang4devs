fn find(id: u32) -> Option<String> {
    if id == 1 { Some("Amy".to_string()) } else { None }
}

fn main() {
    match find(2) {
        Some(name) => println!("{name}"),
        None => println!("查無此人"),
    }
}
