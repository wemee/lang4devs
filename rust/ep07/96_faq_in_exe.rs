fn main() {
    let name = "lang4devs-foo";
    let at = name.as_ptr() as usize;
    // Linux 會列出這支程式的每一塊記憶體是從哪個檔案來的、能不能改
    for line in std::fs::read_to_string("/proc/self/maps").unwrap().lines() {
        let mut parts = line.split_whitespace();
        let (from, to) = parts.next().unwrap().split_once('-').unwrap();
        let from = usize::from_str_radix(from, 16).unwrap();
        let to = usize::from_str_radix(to, 16).unwrap();
        if (from..to).contains(&at) {
            let mode = parts.next().unwrap();
            let file = parts.last().unwrap();
            let exe = std::env::current_exe().unwrap();
            println!("{mode} {}", exe.to_str() == Some(file));
        }
    }
}
