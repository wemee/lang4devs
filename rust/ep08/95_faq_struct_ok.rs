struct Line<'a> {
    text: &'a str,
}

fn main() {
    let line = Line { text: "foo" };
    println!("{}", line.text);
}
