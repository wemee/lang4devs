# 第 9 集：沒有 null、沒有 try/catch：`Option`、`Result`、`?`

影片裡的程式都在這裡，可以自己改、自己跑。結果預設收起來，**先猜再打開**。

下面的結果是 2026-12-30 用 Rust 1.101.0（edition 2024）、Python 3.14、Java 22 和 gcc 13.2（`-Wall -Wextra`）實際跑出來的。Rust Playground 會一直更新到最新的 stable，日後錯誤訊息的字句可能略有不同。

## 1. 先猜

把一行字，存進一個檔案。資料夾是故意寫錯的，根本不存在。Python 會噴錯，不會印「存檔成功」：

```python
open("/no/such/dir/a.txt", "w").write("data")
print("存檔成功")
```

<details><summary>看結果</summary>

```text
Traceback (most recent call last):
  File "/app/output.s", line 1, in <module>
    open("/no/such/dir/a.txt", "w").write("data")
    ~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^
FileNotFoundError: [Errno 2] No such file or directory: '/no/such/dir/a.txt'
```

</details>

換成 Rust：

```rust
use std::fs;

fn main() {
    fs::write("/no/such/dir/a.txt", "data");
    println!("存檔成功");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=use%20std%3A%3Afs%3B%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20fs%3A%3Awrite%28%22%2Fno%2Fsuch%2Fdir%2Fa.txt%22%2C%20%22data%22%29%3B%0A%20%20%20%20println%21%28%22%E5%AD%98%E6%AA%94%E6%88%90%E5%8A%9F%22%29%3B%0A%7D%0A)**（打開後按 RUN）

- A：當掉
- B：編譯不過
- C：印出「存檔成功」

<details><summary>看結果</summary>

```text
存檔成功

warning: unused `Result` that must be used
 --> src/main.rs:4:5
  |
4 |     fs::write("/no/such/dir/a.txt", "data");
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: this `Result` may be an `Err` variant, which should be handled
  = note: `#[warn(unused_must_use)]` (part of `#[warn(unused)]`) on by default
help: if you wish to disregard this recommendation, use `let _ = ...` to ignore the value
  |
4 |     let _ = fs::write("/no/such/dir/a.txt", "data");
  |     +++++++

warning: `playground` (bin "playground") generated 1 warning
```

</details>

## 2. 出錯，只是一個回傳值

Rust 沒有 try catch。這個回傳值叫 `Result`，把它想成一個盒子：成功，裡面是 `Ok`；失敗，裡面是 `Err`，寫著為什麼失敗。

盒子給你了，你不打開看，它就當沒事，只給你一個警告。那個檔案到底有沒有寫成？

```rust
use std::fs;
use std::path::Path;

fn main() {
    let _ = fs::write("/no/such/dir/a.txt", "data");
    println!("{}", Path::new("/no/such/dir/a.txt").exists());
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=use%20std%3A%3Afs%3B%0Ause%20std%3A%3Apath%3A%3APath%3B%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20_%20%3D%20fs%3A%3Awrite%28%22%2Fno%2Fsuch%2Fdir%2Fa.txt%22%2C%20%22data%22%29%3B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20Path%3A%3Anew%28%22%2Fno%2Fsuch%2Fdir%2Fa.txt%22%29.exists%28%29%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
false
```

</details>

## 3. 要用裡面的，就一定要打開

換成讀檔，這次真的要用裡面的字：

```rust
use std::fs;

fn main() {
    let text = fs::read_to_string("/no/such/dir/a.txt");
    println!("{}", text.len());
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=use%20std%3A%3Afs%3B%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20text%20%3D%20fs%3A%3Aread_to_string%28%22%2Fno%2Fsuch%2Fdir%2Fa.txt%22%29%3B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20text.len%28%29%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0599]: no method named `len` found for enum `Result<T, E>` in the current scope
    --> src/main.rs:5:25
     |
   5 |     println!("{}", text.len());
     |                         ^^^ method not found in `Result<String, std::io::Error>`
     |
note: the method `len` exists on the type `String`
    --> /playground/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/string.rs:1913:5
     |
1913 |     pub const fn len(&self) -> usize {
     |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: consider using `Result::expect` to unwrap the `String` value, panicking if the value is a `Result::Err`
     |
   5 |     println!("{}", text.expect("REASON").len());
     |                        +++++++++++++++++

For more information about this error, try `rustc --explain E0599`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

## 4. 一個問號

加了 `?`，它就幫你打開。是 `Ok`，把東西拿出來，繼續往下走。是 `Err`，後面都不做了，把錯誤回傳出去。

```rust
use std::fs;

fn main() {
    fs::write("/no/such/dir/a.txt", "data")?;
    println!("存檔成功");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=use%20std%3A%3Afs%3B%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20fs%3A%3Awrite%28%22%2Fno%2Fsuch%2Fdir%2Fa.txt%22%2C%20%22data%22%29%3F%3B%0A%20%20%20%20println%21%28%22%E5%AD%98%E6%AA%94%E6%88%90%E5%8A%9F%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> src/main.rs:4:44
  |
3 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
4 |     fs::write("/no/such/dir/a.txt", "data")?;
  |                                            ^ cannot use the `?` operator in a function that returns `()`
  |
help: consider adding return type
  |
3 ~ fn main() -> Result<(), Box<dyn std::error::Error>> {
4 |     fs::write("/no/such/dir/a.txt", "data")?;
5 |     println!("存檔成功");
6 +     Ok(())
  |

For more information about this error, try `rustc --explain E0277`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

你要把錯誤丟出去，就要先說你會丟，`main` 也一樣：

```rust
use std::fs;

fn main() -> Result<(), std::io::Error> {
    fs::write("/no/such/dir/a.txt", "data")?;
    println!("存檔成功");
    Ok(())
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=use%20std%3A%3Afs%3B%0A%0Afn%20main%28%29%20-%3E%20Result%3C%28%29%2C%20std%3A%3Aio%3A%3AError%3E%20%7B%0A%20%20%20%20fs%3A%3Awrite%28%22%2Fno%2Fsuch%2Fdir%2Fa.txt%22%2C%20%22data%22%29%3F%3B%0A%20%20%20%20println%21%28%22%E5%AD%98%E6%AA%94%E6%88%90%E5%8A%9F%22%29%3B%0A%20%20%20%20Ok%28%28%29%29%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
Error: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

</details>

想要嚴一點，最上面加一行，警告就變成錯誤：

```rust
#![deny(unused_must_use)]
use std::fs;

fn main() {
    fs::write("/no/such/dir/a.txt", "data");
    println!("存檔成功");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=%23%21%5Bdeny%28unused_must_use%29%5D%0Ause%20std%3A%3Afs%3B%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20fs%3A%3Awrite%28%22%2Fno%2Fsuch%2Fdir%2Fa.txt%22%2C%20%22data%22%29%3B%0A%20%20%20%20println%21%28%22%E5%AD%98%E6%AA%94%E6%88%90%E5%8A%9F%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error: unused `Result` that must be used
 --> src/main.rs:5:5
  |
5 |     fs::write("/no/such/dir/a.txt", "data");
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: this `Result` may be an `Err` variant, which should be handled
note: the lint level is defined here
 --> src/main.rs:1:9
  |
1 | #![deny(unused_must_use)]
  |         ^^^^^^^^^^^^^^^
help: if you wish to disregard this recommendation, use `let _ = ...` to ignore the value
  |
5 |     let _ = fs::write("/no/such/dir/a.txt", "data");
  |     +++++++

error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

## 5. 沒有，也要講

找東西找不到，也是同一招。可能會沒有，就要寫 `Option`。找得到是 `Some`，找不到是 `None`：

```rust
fn find(id: u32) -> Option<String> {
    if id == 1 { Some("Amy".to_string()) } else { None }
}

fn main() {
    match find(2) {
        Some(name) => println!("{name}"),
        None => println!("查無此人"),
    }
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20find%28id%3A%20u32%29%20-%3E%20Option%3CString%3E%20%7B%0A%20%20%20%20if%20id%20%3D%3D%201%20%7B%20Some%28%22Amy%22.to_string%28%29%29%20%7D%20else%20%7B%20None%20%7D%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20match%20find%282%29%20%7B%0A%20%20%20%20%20%20%20%20Some%28name%29%20%3D%3E%20println%21%28%22%7Bname%7D%22%29%2C%0A%20%20%20%20%20%20%20%20None%20%3D%3E%20println%21%28%22%E6%9F%A5%E7%84%A1%E6%AD%A4%E4%BA%BA%22%29%2C%0A%20%20%20%20%7D%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
查無此人
```

</details>

兩個少寫一個：

```rust
fn find(id: u32) -> Option<String> {
    if id == 1 { Some("Amy".to_string()) } else { None }
}

fn main() {
    match find(2) {
        Some(name) => println!("{name}"),
    }
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20find%28id%3A%20u32%29%20-%3E%20Option%3CString%3E%20%7B%0A%20%20%20%20if%20id%20%3D%3D%201%20%7B%20Some%28%22Amy%22.to_string%28%29%29%20%7D%20else%20%7B%20None%20%7D%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20match%20find%282%29%20%7B%0A%20%20%20%20%20%20%20%20Some%28name%29%20%3D%3E%20println%21%28%22%7Bname%7D%22%29%2C%0A%20%20%20%20%7D%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0004]: non-exhaustive patterns: `None` not covered
   --> src/main.rs:6:11
    |
  6 |     match find(2) {
    |           ^^^^^^^ pattern `None` not covered
    |
note: `Option<String>` defined here
   --> /playground/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/option.rs:598:1
    |
598 | pub enum Option<T> {
    | ^^^^^^^^^^^^^^^^^^
...
602 |     None,
    |     ---- not covered
    = note: the matched value is of type `Option<String>`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
    |
  7 ~         Some(name) => println!("{name}"),
  8 ~         None => todo!(),
    |

For more information about this error, try `rustc --explain E0004`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

懶得寫，也可以用 `unwrap`，意思是「我保證有」。沒有呢？

```rust
fn find(id: u32) -> Option<String> {
    if id == 1 { Some("Amy".to_string()) } else { None }
}

fn main() {
    let name = find(2).unwrap();
    println!("{name}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20find%28id%3A%20u32%29%20-%3E%20Option%3CString%3E%20%7B%0A%20%20%20%20if%20id%20%3D%3D%201%20%7B%20Some%28%22Amy%22.to_string%28%29%29%20%7D%20else%20%7B%20None%20%7D%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20name%20%3D%20find%282%29.unwrap%28%29%3B%0A%20%20%20%20println%21%28%22%7Bname%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
thread 'main' (14) panicked at src/main.rs:6:24:
called `Option::unwrap()` on a `None` value
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

</details>

## 6. 最後一題

一個變數 `n`，從 0 開始。兩個執行緒，一起幫它加一，各加一百萬次。最後是多少？

提示：加一，真的是一步就做完嗎？兩個人同時來加，會怎樣？為什麼，下一集講。

---

## 常見問題

### 我想自己決定失敗的時候要做什麼？

用 `match` 打開來看：

```rust
use std::fs;

fn main() {
    match fs::write("/no/such/dir/a.txt", "data") {
        Ok(()) => println!("存檔成功"),
        Err(e) => println!("存檔失敗：{e}"),
    }
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=use%20std%3A%3Afs%3B%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20match%20fs%3A%3Awrite%28%22%2Fno%2Fsuch%2Fdir%2Fa.txt%22%2C%20%22data%22%29%20%7B%0A%20%20%20%20%20%20%20%20Ok%28%28%29%29%20%3D%3E%20println%21%28%22%E5%AD%98%E6%AA%94%E6%88%90%E5%8A%9F%22%29%2C%0A%20%20%20%20%20%20%20%20Err%28e%29%20%3D%3E%20println%21%28%22%E5%AD%98%E6%AA%94%E5%A4%B1%E6%95%97%EF%BC%9A%7Be%7D%22%29%2C%0A%20%20%20%20%7D%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
存檔失敗：No such file or directory (os error 2)
```

</details>

### `expect` 跟 `unwrap` 差在哪？

一樣是拿不到就當掉，多一句你自己寫的話。

```rust
use std::fs;

fn main() {
    fs::write("/no/such/dir/a.txt", "data").expect("存檔失敗");
    println!("存檔成功");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=use%20std%3A%3Afs%3B%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20fs%3A%3Awrite%28%22%2Fno%2Fsuch%2Fdir%2Fa.txt%22%2C%20%22data%22%29.expect%28%22%E5%AD%98%E6%AA%94%E5%A4%B1%E6%95%97%22%29%3B%0A%20%20%20%20println%21%28%22%E5%AD%98%E6%AA%94%E6%88%90%E5%8A%9F%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
thread 'main' (13) panicked at src/main.rs:4:45:
存檔失敗: Os { code: 2, kind: NotFound, message: "No such file or directory" }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

</details>

### `?` 也可以用在 `Option` 嗎？

可以。是 `None` 就直接回傳 `None`。

```rust
fn first_len(names: &[String]) -> Option<usize> {
    let name = names.first()?;
    Some(name.len())
}

fn main() {
    println!("{:?}", first_len(&[]));
    println!("{:?}", first_len(&["Amy".to_string()]));
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20first_len%28names%3A%20%26%5BString%5D%29%20-%3E%20Option%3Cusize%3E%20%7B%0A%20%20%20%20let%20name%20%3D%20names.first%28%29%3F%3B%0A%20%20%20%20Some%28name.len%28%29%29%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20println%21%28%22%7B%3A%3F%7D%22%2C%20first_len%28%26%5B%5D%29%29%3B%0A%20%20%20%20println%21%28%22%7B%3A%3F%7D%22%2C%20first_len%28%26%5B%22Amy%22.to_string%28%29%5D%29%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
None
Some(3)
```

</details>

### 拿到 `Option`，不打開直接用呢？

不過，跟第 3 段的 `Result` 一樣。

```rust
fn find(id: u32) -> Option<String> {
    if id == 1 { Some("Amy".to_string()) } else { None }
}

fn main() {
    println!("{}", find(2).to_uppercase());
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20find%28id%3A%20u32%29%20-%3E%20Option%3CString%3E%20%7B%0A%20%20%20%20if%20id%20%3D%3D%201%20%7B%20Some%28%22Amy%22.to_string%28%29%29%20%7D%20else%20%7B%20None%20%7D%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20find%282%29.to_uppercase%28%29%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0599]: no method named `to_uppercase` found for enum `Option<T>` in the current scope
   --> src/main.rs:6:28
    |
  6 |     println!("{}", find(2).to_uppercase());
    |                            ^^^^^^^^^^^^ method not found in `Option<String>`
    |
note: the method `to_uppercase` exists on the type `String`
   --> /playground/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/str.rs:672:5
    |
672 |     pub fn to_uppercase(&self) -> String {
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: consider using `Option::expect` to unwrap the `String` value, panicking if the value is an `Option::None`
    |
  6 |     println!("{}", find(2).expect("REASON").to_uppercase());
    |                           +++++++++++++++++

For more information about this error, try `rustc --explain E0599`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

### 真的不能寫 `null`？

一般的變數不行：

```rust
fn main() {
    let name: String = null;
    println!("{name}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20name%3A%20String%20%3D%20null%3B%0A%20%20%20%20println%21%28%22%7Bname%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0425]: cannot find value `null` in this scope
 --> src/main.rs:2:24
  |
2 |     let name: String = null;
  |                        ^^^^ not found in this scope
  |
help: consider importing this function
  |
1 + use std::ptr::null;
  |

For more information about this error, try `rustc --explain E0425`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

編譯器提到的 `std::ptr::null`，是跟 C 打交道用的指標。

### Rust 不是有 panic 和 `catch_unwind` 嗎？

有，也真的抓得到。但那是給「程式寫錯了」用的。存檔失敗這種本來就會發生的事，標準函式庫是用回傳值講。

```rust
fn main() {
    let caught = std::panic::catch_unwind(|| {
        let none: Option<i32> = None;
        none.unwrap()
    });
    println!("{}", caught.is_err());
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20caught%20%3D%20std%3A%3Apanic%3A%3Acatch_unwind%28%7C%7C%20%7B%0A%20%20%20%20%20%20%20%20let%20none%3A%20Option%3Ci32%3E%20%3D%20None%3B%0A%20%20%20%20%20%20%20%20none.unwrap%28%29%0A%20%20%20%20%7D%29%3B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20caught.is_err%28%29%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
true

thread 'main' (12) panicked at src/main.rs:4:14:
called `Option::unwrap()` on a `None` value
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

</details>

### C 呢？

也是看回傳值，不看也不會講，連警告都沒有：

```c
#include <stdio.h>

int main(void) {
    FILE *f = fopen("/no/such/dir/a.txt", "w");
    if (f) fputs("data", f);
    puts("saved");
}
```

**[▶ 在 Compiler Explorer 執行](https://godbolt.org/clientstate/eyJzZXNzaW9ucyI6IFt7ImlkIjogMSwgImxhbmd1YWdlIjogImMiLCAic291cmNlIjogIiNpbmNsdWRlIDxzdGRpby5oPlxuXG5pbnQgbWFpbih2b2lkKSB7XG4gICAgRklMRSAqZiA9IGZvcGVuKFwiL25vL3N1Y2gvZGlyL2EudHh0XCIsIFwid1wiKTtcbiAgICBpZiAoZikgZnB1dHMoXCJkYXRhXCIsIGYpO1xuICAgIHB1dHMoXCJzYXZlZFwiKTtcbn1cbiIsICJjb21waWxlcnMiOiBbXSwgImV4ZWN1dG9ycyI6IFt7ImFyZ3VtZW50cyI6ICIiLCAic3RkaW4iOiAiIiwgImNvbXBpbGVyIjogeyJpZCI6ICJjZzEzMiIsICJsaWJzIjogW10sICJvcHRpb25zIjogIi1XYWxsIC1XZXh0cmEifX1dfV19)**（打開就會自動跑；第一次會跳出隱私權說明，關掉就看得到結果）

<details><summary>看結果</summary>

```text
saved
```

</details>

### 這不就是 Java 的 `throws`？

對，而且這種錯 Java 更嚴，沒處理就編不過：

```java
import java.nio.file.*;

class Main {
    public static void main(String[] args) {
        Files.writeString(Path.of("/no/such/dir/a.txt"), "data");
        System.out.println("saved");
    }
}
```

<details><summary>看結果</summary>

```text
<source>:5: error: unreported exception IOException; must be caught or declared to be thrown
        Files.writeString(Path.of("/no/such/dir/a.txt"), "data");
                         ^
1 error
```

</details>
