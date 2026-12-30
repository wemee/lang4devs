struct Line {
    text: &str,
}

fn main() {
    let line = Line { text: "foo" };
    println!("{}", line.text);
}
