#[derive(Clone, Copy)]
struct Point { x: i32, y: i32 }

fn main() {
    let h = Box::new(Point { x: 1, y: 2 });
    let c = *h;
    println!("{} {}", h.x, c.y);
}
