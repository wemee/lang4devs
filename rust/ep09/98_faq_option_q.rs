fn first_len(names: &[String]) -> Option<usize> {
    let name = names.first()?;
    Some(name.len())
}

fn main() {
    println!("{:?}", first_len(&[]));
    println!("{:?}", first_len(&["Amy".to_string()]));
}
