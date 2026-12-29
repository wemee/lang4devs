#[derive(Clone, Copy)]
struct User { id: i32, name: String }

fn main() {
    let a = User { id: 1, name: String::from("Amy") };
    println!("{} {}", a.id, a.name);
}
