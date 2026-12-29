# 第 3 集：整數沒事，兩個 `i32` 的 struct 卻不行：`Copy`

影片裡的程式都在這裡，可以自己改、自己跑。結果預設收起來，**先猜再打開**。

下面的結果是 2026-12-27 用 Rust 1.101.0（edition 2024）和 gcc 13.2（`-Wall -Wextra`）實際跑出來的。Rust Playground 會一直更新到最新的 stable，日後錯誤訊息的字句可能略有不同。

## 1. 先猜

整數傳進函式兩次，沒事，因為整數是 `Copy`：

```rust
fn show(n: i32) {
    println!("{n}");
}

fn main() {
    let a = 5;
    show(a);
    show(a);
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20show%28n%3A%20i32%29%20%7B%0A%20%20%20%20println%21%28%22%7Bn%7D%22%29%3B%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20a%20%3D%205%3B%0A%20%20%20%20show%28a%29%3B%0A%20%20%20%20show%28a%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
5
5
```

</details>

那把兩個整數包成一個 struct 呢？

```rust
struct Point { x: i32, y: i32 }

fn show(p: Point) {
    println!("{} {}", p.x, p.y);
}

fn main() {
    let a = Point { x: 1, y: 2 };
    show(a);
    show(a);
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=struct%20Point%20%7B%20x%3A%20i32%2C%20y%3A%20i32%20%7D%0A%0Afn%20show%28p%3A%20Point%29%20%7B%0A%20%20%20%20println%21%28%22%7B%7D%20%7B%7D%22%2C%20p.x%2C%20p.y%29%3B%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20a%20%3D%20Point%20%7B%20x%3A%201%2C%20y%3A%202%20%7D%3B%0A%20%20%20%20show%28a%29%3B%0A%20%20%20%20show%28a%29%3B%0A%7D%0A)**（打開後按 RUN）

- A：會過
- B：不會過

<details><summary>看結果</summary>

```text
error[E0382]: use of moved value: `a`
  --> src/main.rs:10:10
   |
 8 |     let a = Point { x: 1, y: 2 };
   |         - move occurs because `a` has type `Point`, which does not implement the `Copy` trait
 9 |     show(a);
   |          - value moved here
10 |     show(a);
   |          ^ value used here after move
   |
note: consider changing this parameter type in function `show` to borrow instead if owning the value isn't necessary
  --> src/main.rs:3:12
   |
 3 | fn show(p: Point) {
   |    ----    ^^^^^ this parameter takes ownership of the value
   |    |
   |    in this function
note: if `Point` implemented `Clone`, you could clone the value
  --> src/main.rs:1:1
   |
 1 | struct Point { x: i32, y: i32 }
   | ^^^^^^^^^^^^ consider implementing `Clone` for this type
...
 9 |     show(a);
   |          - you could clone this value

For more information about this error, try `rustc --explain E0382`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

## 2. 要你自己講

最上面多一行 `#[derive(Clone, Copy)]`，其他都沒改。

```rust
#[derive(Clone, Copy)]
struct Point { x: i32, y: i32 }

fn show(p: Point) {
    println!("{} {}", p.x, p.y);
}

fn main() {
    let a = Point { x: 1, y: 2 };
    show(a);
    show(a);
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=%23%5Bderive%28Clone%2C%20Copy%29%5D%0Astruct%20Point%20%7B%20x%3A%20i32%2C%20y%3A%20i32%20%7D%0A%0Afn%20show%28p%3A%20Point%29%20%7B%0A%20%20%20%20println%21%28%22%7B%7D%20%7B%7D%22%2C%20p.x%2C%20p.y%29%3B%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20a%20%3D%20Point%20%7B%20x%3A%201%2C%20y%3A%202%20%7D%3B%0A%20%20%20%20show%28a%29%3B%0A%20%20%20%20show%28a%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
1 2
1 2
```

</details>

## 3. 自動給了會怎樣

C 的 struct 傳進函式就是直接複製。先看檔案編號怎麼用：

```c
#include <stdio.h>
#include <fcntl.h>
#include <unistd.h>

// 影片裡只放 open、write、close 三行，這裡多了 printf，讓你看到每一步的結果
int main(void) {
    int fd = open("a.txt", O_CREAT | O_RDWR, 0600);
    printf("open 拿到 %d\n", fd);
    printf("write 寫了 %zd\n", write(fd, "hi", 2));
    printf("close 回傳 %d\n", close(fd));
    printf("關掉後再 write 回傳 %zd\n", write(fd, "hi", 2));
}
```

**[▶ 在 Compiler Explorer 執行](https://godbolt.org/clientstate/eyJzZXNzaW9ucyI6IFt7ImlkIjogMSwgImxhbmd1YWdlIjogImMiLCAic291cmNlIjogIiNpbmNsdWRlIDxzdGRpby5oPlxuI2luY2x1ZGUgPGZjbnRsLmg%2BXG4jaW5jbHVkZSA8dW5pc3RkLmg%2BXG5cbi8vIFx1NWY3MVx1NzI0N1x1ODhlMVx1NTNlYVx1NjUzZSBvcGVuXHUzMDAxd3JpdGVcdTMwMDFjbG9zZSBcdTRlMDlcdTg4NGNcdWZmMGNcdTkwMTlcdTg4ZTFcdTU5MWFcdTRlODYgcHJpbnRmXHVmZjBjXHU4YjkzXHU0ZjYwXHU3NzBiXHU1MjMwXHU2YmNmXHU0ZTAwXHU2YjY1XHU3Njg0XHU3ZDUwXHU2NzljXG5pbnQgbWFpbih2b2lkKSB7XG4gICAgaW50IGZkID0gb3BlbihcImEudHh0XCIsIE9fQ1JFQVQgfCBPX1JEV1IsIDA2MDApO1xuICAgIHByaW50ZihcIm9wZW4gXHU2MmZmXHU1MjMwICVkXFxuXCIsIGZkKTtcbiAgICBwcmludGYoXCJ3cml0ZSBcdTViZWJcdTRlODYgJXpkXFxuXCIsIHdyaXRlKGZkLCBcImhpXCIsIDIpKTtcbiAgICBwcmludGYoXCJjbG9zZSBcdTU2ZGVcdTUwYjMgJWRcXG5cIiwgY2xvc2UoZmQpKTtcbiAgICBwcmludGYoXCJcdTk1ZGNcdTYzODlcdTVmOGNcdTUxOGQgd3JpdGUgXHU1NmRlXHU1MGIzICV6ZFxcblwiLCB3cml0ZShmZCwgXCJoaVwiLCAyKSk7XG59XG4iLCAiY29tcGlsZXJzIjogW10sICJleGVjdXRvcnMiOiBbeyJhcmd1bWVudHMiOiAiIiwgInN0ZGluIjogIiIsICJjb21waWxlciI6IHsiaWQiOiAiY2cxMzIiLCAibGlicyI6IFtdLCAib3B0aW9ucyI6ICItV2FsbCAtV2V4dHJhIn19XX1dfQ%3D%3D)**（打開就會自動跑；第一次會跳出隱私權說明，關掉就看得到結果）

<details><summary>看結果</summary>

```text
open 拿到 3
write 寫了 2
close 回傳 0
關掉後再 write 回傳 -1
```

</details>

把編號包進 struct，然後不小心 `send` 了兩次 a。第二次會關掉誰？

```c
#include <stdio.h>
#include <fcntl.h>
#include <unistd.h>

struct File { int fd; };

void send(struct File f) {
    printf("送出，關掉 %d\n", f.fd);
    close(f.fd);
}

int main(void) {
    struct File a = { open("a.txt", O_CREAT | O_RDWR, 0600) };
    send(a);

    struct File b = { open("b.txt", O_CREAT | O_RDWR, 0600) };
    printf("b 拿到 %d\n", b.fd);

    send(a);
    if (write(b.fd, "hi", 2) < 0) perror("寫 b 失敗");
}
```

**[▶ 在 Compiler Explorer 執行](https://godbolt.org/clientstate/eyJzZXNzaW9ucyI6IFt7ImlkIjogMSwgImxhbmd1YWdlIjogImMiLCAic291cmNlIjogIiNpbmNsdWRlIDxzdGRpby5oPlxuI2luY2x1ZGUgPGZjbnRsLmg%2BXG4jaW5jbHVkZSA8dW5pc3RkLmg%2BXG5cbnN0cnVjdCBGaWxlIHsgaW50IGZkOyB9O1xuXG52b2lkIHNlbmQoc3RydWN0IEZpbGUgZikge1xuICAgIHByaW50ZihcIlx1OTAwMVx1NTFmYVx1ZmYwY1x1OTVkY1x1NjM4OSAlZFxcblwiLCBmLmZkKTtcbiAgICBjbG9zZShmLmZkKTtcbn1cblxuaW50IG1haW4odm9pZCkge1xuICAgIHN0cnVjdCBGaWxlIGEgPSB7IG9wZW4oXCJhLnR4dFwiLCBPX0NSRUFUIHwgT19SRFdSLCAwNjAwKSB9O1xuICAgIHNlbmQoYSk7XG5cbiAgICBzdHJ1Y3QgRmlsZSBiID0geyBvcGVuKFwiYi50eHRcIiwgT19DUkVBVCB8IE9fUkRXUiwgMDYwMCkgfTtcbiAgICBwcmludGYoXCJiIFx1NjJmZlx1NTIzMCAlZFxcblwiLCBiLmZkKTtcblxuICAgIHNlbmQoYSk7XG4gICAgaWYgKHdyaXRlKGIuZmQsIFwiaGlcIiwgMikgPCAwKSBwZXJyb3IoXCJcdTViZWIgYiBcdTU5MzFcdTY1NTdcIik7XG59XG4iLCAiY29tcGlsZXJzIjogW10sICJleGVjdXRvcnMiOiBbeyJhcmd1bWVudHMiOiAiIiwgInN0ZGluIjogIiIsICJjb21waWxlciI6IHsiaWQiOiAiY2cxMzIiLCAibGlicyI6IFtdLCAib3B0aW9ucyI6ICItV2FsbCAtV2V4dHJhIn19XX1dfQ%3D%3D)**（打開就會自動跑；第一次會跳出隱私權說明，關掉就看得到結果）

<details><summary>看結果</summary>

```text
送出，關掉 3
b 拿到 3
送出，關掉 3

寫 b 失敗: Bad file descriptor
```

</details>

## 4. 換成 Rust

一樣 `send` 兩次：

```rust
struct File { fd: i32 }

impl Drop for File {
    fn drop(&mut self) {
        println!("關掉 {}", self.fd);
    }
}

fn send(f: File) {
    println!("送出 {}", f.fd);
}

fn main() {
    let a = File { fd: 3 };
    send(a);
    send(a);
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=struct%20File%20%7B%20fd%3A%20i32%20%7D%0A%0Aimpl%20Drop%20for%20File%20%7B%0A%20%20%20%20fn%20drop%28%26mut%20self%29%20%7B%0A%20%20%20%20%20%20%20%20println%21%28%22%E9%97%9C%E6%8E%89%20%7B%7D%22%2C%20self.fd%29%3B%0A%20%20%20%20%7D%0A%7D%0A%0Afn%20send%28f%3A%20File%29%20%7B%0A%20%20%20%20println%21%28%22%E9%80%81%E5%87%BA%20%7B%7D%22%2C%20f.fd%29%3B%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20a%20%3D%20File%20%7B%20fd%3A%203%20%7D%3B%0A%20%20%20%20send%28a%29%3B%0A%20%20%20%20send%28a%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0382]: use of moved value: `a`
  --> src/main.rs:16:10
   |
14 |     let a = File { fd: 3 };
   |         - move occurs because `a` has type `File`, which does not implement the `Copy` trait
15 |     send(a);
   |          - value moved here
16 |     send(a);
   |          ^ value used here after move
   |
note: consider changing this parameter type in function `send` to borrow instead if owning the value isn't necessary
  --> src/main.rs:9:12
   |
 9 | fn send(f: File) {
   |    ----    ^^^^ this parameter takes ownership of the value
   |    |
   |    in this function
note: if `File` implemented `Clone`, you could clone the value
  --> src/main.rs:1:1
   |
 1 | struct File { fd: i32 }
   | ^^^^^^^^^^^ consider implementing `Clone` for this type
...
15 |     send(a);
   |          - you could clone this value

For more information about this error, try `rustc --explain E0382`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

硬要說它可以複製：

```rust
#[derive(Clone, Copy)]
struct File { fd: i32 }

impl Drop for File {
    fn drop(&mut self) {
        println!("關掉 {}", self.fd);
    }
}

fn send(f: File) {
    println!("送出 {}", f.fd);
}

fn main() {
    let a = File { fd: 3 };
    send(a);
    send(a);
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=%23%5Bderive%28Clone%2C%20Copy%29%5D%0Astruct%20File%20%7B%20fd%3A%20i32%20%7D%0A%0Aimpl%20Drop%20for%20File%20%7B%0A%20%20%20%20fn%20drop%28%26mut%20self%29%20%7B%0A%20%20%20%20%20%20%20%20println%21%28%22%E9%97%9C%E6%8E%89%20%7B%7D%22%2C%20self.fd%29%3B%0A%20%20%20%20%7D%0A%7D%0A%0Afn%20send%28f%3A%20File%29%20%7B%0A%20%20%20%20println%21%28%22%E9%80%81%E5%87%BA%20%7B%7D%22%2C%20f.fd%29%3B%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20a%20%3D%20File%20%7B%20fd%3A%203%20%7D%3B%0A%20%20%20%20send%28a%29%3B%0A%20%20%20%20send%28a%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0184]: the trait `Copy` cannot be implemented for this type; the type has a destructor
 --> src/main.rs:2:8
  |
1 | #[derive(Clone, Copy)]
  |                 ---- in this derive macro expansion
2 | struct File { fd: i32 }
  |        ^^^^ `Copy` not allowed on types with destructors
  |
note: destructor declared here
 --> src/main.rs:5:5
  |
5 |     fn drop(&mut self) {
  |     ^^^^^^^^^^^^^^^^^^

For more information about this error, try `rustc --explain E0184`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

欄位裡放一個 `String`：

```rust
#[derive(Clone, Copy)]
struct User { id: i32, name: String }

fn main() {
    let a = User { id: 1, name: String::from("Amy") };
    println!("{} {}", a.id, a.name);
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=%23%5Bderive%28Clone%2C%20Copy%29%5D%0Astruct%20User%20%7B%20id%3A%20i32%2C%20name%3A%20String%20%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20a%20%3D%20User%20%7B%20id%3A%201%2C%20name%3A%20String%3A%3Afrom%28%22Amy%22%29%20%7D%3B%0A%20%20%20%20println%21%28%22%7B%7D%20%7B%7D%22%2C%20a.id%2C%20a.name%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0204]: the trait `Copy` cannot be implemented for this type
 --> src/main.rs:2:8
  |
1 | #[derive(Clone, Copy)]
  |                 ---- in this derive macro expansion
2 | struct User { id: i32, name: String }
  |        ^^^^            ------------ this field does not implement `Copy`

For more information about this error, try `rustc --explain E0204`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

## 5. 最後一題

費氏數列第 13 個，用 Python 算是 233。換成 Rust，會印出什麼？

```rust
fn fibo(n: i8) -> i8 {
    if n < 2 { return n; }
    fibo(n - 1) + fibo(n - 2)
}

fn main() {
    println!("{}", fibo(13));
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20fibo%28n%3A%20i8%29%20-%3E%20i8%20%7B%0A%20%20%20%20if%20n%20%3C%202%20%7B%20return%20n%3B%20%7D%0A%20%20%20%20fibo%28n%20-%201%29%20%2B%20fibo%28n%20-%202%29%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20fibo%2813%29%29%3B%0A%7D%0A)**（打開後按 RUN）

先猜，再自己跑跑看。為什麼，下一集講。

---

## 常見問題

### tuple `(i32, i32)` 就可以啊？

對。tuple 和陣列只要裡面都是 `Copy`，就自動是 `Copy`。自己寫的 struct 和 enum 才要講。

```rust
fn show(p: (i32, i32)) {
    println!("{} {}", p.0, p.1);
}

fn main() {
    let a = (1, 2);
    show(a);
    show(a);
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20show%28p%3A%20%28i32%2C%20i32%29%29%20%7B%0A%20%20%20%20println%21%28%22%7B%7D%20%7B%7D%22%2C%20p.0%2C%20p.1%29%3B%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20a%20%3D%20%281%2C%202%29%3B%0A%20%20%20%20show%28a%29%3B%0A%20%20%20%20show%28a%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
1 2
1 2
```

</details>

### 放在 stack 的就會複製吧？

不是。第 1 段的 `Point` 就在 stack 上，照樣不行。反過來，放在 heap 的 `Point`，有寫 `Copy` 就能複製出來：

```rust
#[derive(Clone, Copy)]
struct Point { x: i32, y: i32 }

fn main() {
    let h = Box::new(Point { x: 1, y: 2 });
    let c = *h;
    println!("{} {}", h.x, c.y);
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=%23%5Bderive%28Clone%2C%20Copy%29%5D%0Astruct%20Point%20%7B%20x%3A%20i32%2C%20y%3A%20i32%20%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20h%20%3D%20Box%3A%3Anew%28Point%20%7B%20x%3A%201%2C%20y%3A%202%20%7D%29%3B%0A%20%20%20%20let%20c%20%3D%20%2Ah%3B%0A%20%20%20%20println%21%28%22%7B%7D%20%7B%7D%22%2C%20h.x%2C%20c.y%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
1 2
```

</details>

### Rust 自己的型別，有這種例子嗎？

有。`0..3` 裡面也只有兩個整數，但標準庫沒有讓它是 `Copy`。

```rust
fn main() {
    let a = 0..3;
    let b = a;
    println!("{a:?} {b:?}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20a%20%3D%200..3%3B%0A%20%20%20%20let%20b%20%3D%20a%3B%0A%20%20%20%20println%21%28%22%7Ba%3A%3F%7D%20%7Bb%3A%3F%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0382]: borrow of moved value: `a`
 --> src/main.rs:4:16
  |
2 |     let a = 0..3;
  |         - move occurs because `a` has type `std::ops::Range<i32>`, which does not implement the `Copy` trait
3 |     let b = a;
  |             - value moved here
4 |     println!("{a:?} {b:?}");
  |                ^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let b = a.clone();
  |              ++++++++

For more information about this error, try `rustc --explain E0382`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

### 只寫 `derive(Copy)` 不行嗎？

不行，`Copy` 規定一定要有 `Clone`。

```rust
#[derive(Copy)]
struct Point { x: i32, y: i32 }

fn show(p: Point) {
    println!("{} {}", p.x, p.y);
}

fn main() {
    let a = Point { x: 1, y: 2 };
    show(a);
    show(a);
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=%23%5Bderive%28Copy%29%5D%0Astruct%20Point%20%7B%20x%3A%20i32%2C%20y%3A%20i32%20%7D%0A%0Afn%20show%28p%3A%20Point%29%20%7B%0A%20%20%20%20println%21%28%22%7B%7D%20%7B%7D%22%2C%20p.x%2C%20p.y%29%3B%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20a%20%3D%20Point%20%7B%20x%3A%201%2C%20y%3A%202%20%7D%3B%0A%20%20%20%20show%28a%29%3B%0A%20%20%20%20show%28a%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0277]: the trait bound `Point: Clone` is not satisfied
   --> src/main.rs:2:8
    |
  1 | #[derive(Copy)]
    |          ---- in this derive macro expansion
  2 | struct Point { x: i32, y: i32 }
    |        ^^^^^ the trait `Clone` is not implemented for `Point`
    |
note: required by a bound in `Copy`
   --> /playground/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/marker.rs:454:17
    |
454 | pub trait Copy: Clone {
    |                 ^^^^^ required by this bound in `Copy`
help: consider annotating `Point` with `#[derive(Clone)]`
    |
  2 + #[derive(Clone)]
  3 | struct Point { x: i32, y: i32 }
    |

For more information about this error, try `rustc --explain E0277`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

### 只寫 `Clone` 呢？

還是不會過，要自己寫 `a.clone()` 才會複製。

```rust
#[derive(Clone)]
struct Point { x: i32, y: i32 }

fn show(p: Point) {
    println!("{} {}", p.x, p.y);
}

fn main() {
    let a = Point { x: 1, y: 2 };
    show(a);
    show(a);
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=%23%5Bderive%28Clone%29%5D%0Astruct%20Point%20%7B%20x%3A%20i32%2C%20y%3A%20i32%20%7D%0A%0Afn%20show%28p%3A%20Point%29%20%7B%0A%20%20%20%20println%21%28%22%7B%7D%20%7B%7D%22%2C%20p.x%2C%20p.y%29%3B%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20a%20%3D%20Point%20%7B%20x%3A%201%2C%20y%3A%202%20%7D%3B%0A%20%20%20%20show%28a%29%3B%0A%20%20%20%20show%28a%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0382]: use of moved value: `a`
  --> src/main.rs:11:10
   |
 9 |     let a = Point { x: 1, y: 2 };
   |         - move occurs because `a` has type `Point`, which does not implement the `Copy` trait
10 |     show(a);
   |          - value moved here
11 |     show(a);
   |          ^ value used here after move
   |
note: consider changing this parameter type in function `show` to borrow instead if owning the value isn't necessary
  --> src/main.rs:4:12
   |
 4 | fn show(p: Point) {
   |    ----    ^^^^^ this parameter takes ownership of the value
   |    |
   |    in this function
help: consider cloning the value if the performance cost is acceptable
   |
10 |     show(a.clone());
   |           ++++++++

For more information about this error, try `rustc --explain E0382`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

### `File` 沒寫 `drop`，硬加 `Copy` 會過嗎？

會過。編譯器不知道那個整數是檔案編號。需要收尾的東西，要把 `drop` 寫出來，它才有辦法幫你擋。

```rust
#[derive(Clone, Copy)]
struct File { fd: i32 }

fn send(f: File) {
    println!("送出 {}", f.fd);
}

fn main() {
    let a = File { fd: 3 };
    send(a);
    send(a);
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=%23%5Bderive%28Clone%2C%20Copy%29%5D%0Astruct%20File%20%7B%20fd%3A%20i32%20%7D%0A%0Afn%20send%28f%3A%20File%29%20%7B%0A%20%20%20%20println%21%28%22%E9%80%81%E5%87%BA%20%7B%7D%22%2C%20f.fd%29%3B%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20a%20%3D%20File%20%7B%20fd%3A%203%20%7D%3B%0A%20%20%20%20send%28a%29%3B%0A%20%20%20%20send%28a%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
送出 3
送出 3
```

</details>

### Rust 真的開檔也是這樣嗎？

是。標準庫的 `std::fs::File` 也不是 `Copy`，送第二次一樣擋下來。

```rust
use std::fs::File;

fn send(f: File) {
    println!("{f:?}");
}

fn main() {
    let a = File::open("/dev/null").unwrap();
    send(a);
    send(a);
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=use%20std%3A%3Afs%3A%3AFile%3B%0A%0Afn%20send%28f%3A%20File%29%20%7B%0A%20%20%20%20println%21%28%22%7Bf%3A%3F%7D%22%29%3B%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20a%20%3D%20File%3A%3Aopen%28%22%2Fdev%2Fnull%22%29.unwrap%28%29%3B%0A%20%20%20%20send%28a%29%3B%0A%20%20%20%20send%28a%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0382]: use of moved value: `a`
  --> src/main.rs:10:10
   |
 8 |     let a = File::open("/dev/null").unwrap();
   |         - move occurs because `a` has type `File`, which does not implement the `Copy` trait
 9 |     send(a);
   |          - value moved here
10 |     send(a);
   |          ^ value used here after move
   |
   = note: you can use `File::try_clone` to duplicate a `File` instance
note: consider changing this parameter type in function `send` to borrow instead if owning the value isn't necessary
  --> src/main.rs:3:12
   |
 3 | fn send(f: File) {
   |    ----    ^^^^ this parameter takes ownership of the value
   |    |
   |    in this function

For more information about this error, try `rustc --explain E0382`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

### 為什麼 b 剛好也拿到 3？

Unix 系統會發目前沒人用的最小號碼。0、1、2 已經給了標準輸入、標準輸出和標準錯誤，所以常常從 3 開始。
