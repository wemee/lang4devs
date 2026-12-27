# 第 2 集：只是想借用一下：`&`

影片裡的程式都在這裡，可以自己改、自己跑。結果預設收起來，**先猜再打開**。

下面的結果是 2026-12-27 用 Rust 1.101.0（edition 2024）和 gcc 13.2（`-Wall -Wextra`）實際跑出來的。Rust Playground 會一直更新到最新的 stable，日後錯誤訊息的字句可能略有不同。

## 1. 先猜

一樣是印，印四次。哪一行會出事？

```rust
fn show(v: Vec<i32>) {
    println!("{v:?}");
}

fn main() {
    let a = vec![1, 2, 3];
    println!("{a:?}");
    println!("{a:?}");
    show(a);
    show(a);
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20show%28v%3A%20Vec%3Ci32%3E%29%20%7B%0A%20%20%20%20println%21%28%22%7Bv%3A%3F%7D%22%29%3B%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20a%20%3D%20vec%21%5B1%2C%202%2C%203%5D%3B%0A%20%20%20%20println%21%28%22%7Ba%3A%3F%7D%22%29%3B%0A%20%20%20%20println%21%28%22%7Ba%3A%3F%7D%22%29%3B%0A%20%20%20%20show%28a%29%3B%0A%20%20%20%20show%28a%29%3B%0A%7D%0A)**（打開後按 RUN）

- A：第二個 `println!`
- B：第二個 `show(a)`
- C：都沒事

<details><summary>看結果</summary>

```text
error[E0382]: use of moved value: `a`
  --> src/main.rs:10:10
   |
 6 |     let a = vec![1, 2, 3];
   |         - move occurs because `a` has type `Vec<i32>`, which does not implement the `Copy` trait
...
 9 |     show(a);
   |          - value moved here
10 |     show(a);
   |          ^ value used here after move
   |
note: consider changing this parameter type in function `show` to borrow instead if owning the value isn't necessary
  --> src/main.rs:1:12
   |
 1 | fn show(v: Vec<i32>) {
   |    ----    ^^^^^^^^ this parameter takes ownership of the value
   |    |
   |    in this function
help: consider cloning the value if the performance cost is acceptable
   |
 9 |     show(a.clone());
   |           ++++++++

For more information about this error, try `rustc --explain E0382`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

## 2. 要借，就加一個 `&`

宣告和呼叫兩邊都要寫，少一邊就不過。

```rust
fn show(v: &Vec<i32>) {
    println!("{v:?}");
}

fn main() {
    let a = vec![1, 2, 3];
    show(&a);
    show(&a);
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20show%28v%3A%20%26Vec%3Ci32%3E%29%20%7B%0A%20%20%20%20println%21%28%22%7Bv%3A%3F%7D%22%29%3B%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20a%20%3D%20vec%21%5B1%2C%202%2C%203%5D%3B%0A%20%20%20%20show%28%26a%29%3B%0A%20%20%20%20show%28%26a%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
[1, 2, 3]
[1, 2, 3]
```

</details>

## 3. 拿 C 的指標來對照

| C 的寫法 | 改位址 `p` | 改內容 `*p` |
|---|---|---|
| `int *p` | ✅ | ✅ |
| `const int *p` | ✅ | ❌ |
| `int * const p` | ❌ | ✅ |
| `const int * const p` | ❌ | ❌ |

`let b = a;` 和 `let b = &a;` 對過來都是最後一種，兩個都不能改。下面兩支是改內容的實測。

給：

```rust
fn main() {
    let a = vec![1, 2, 3];
    let b = a;
    b.push(4);
    println!("{b:?}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20a%20%3D%20vec%21%5B1%2C%202%2C%203%5D%3B%0A%20%20%20%20let%20b%20%3D%20a%3B%0A%20%20%20%20b.push%284%29%3B%0A%20%20%20%20println%21%28%22%7Bb%3A%3F%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0596]: cannot borrow `b` as mutable, as it is not declared as mutable
 --> src/main.rs:4:5
  |
4 |     b.push(4);
  |     ^ cannot borrow as mutable
  |
help: consider changing this to be mutable
  |
3 |     let mut b = a;
  |         +++

For more information about this error, try `rustc --explain E0596`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

借：

```rust
fn main() {
    let a = vec![1, 2, 3];
    let b = &a;
    b.push(4);
    println!("{b:?}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20a%20%3D%20vec%21%5B1%2C%202%2C%203%5D%3B%0A%20%20%20%20let%20b%20%3D%20%26a%3B%0A%20%20%20%20b.push%284%29%3B%0A%20%20%20%20println%21%28%22%7Bb%3A%3F%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0596]: cannot borrow `*b` as mutable, as it is behind a `&` reference
 --> src/main.rs:4:5
  |
4 |     b.push(4);
  |     ^ `b` is a `&` reference, so it cannot be borrowed as mutable
  |
help: consider changing this to be a mutable reference
  |
3 |     let b = &mut a;
  |              +++

For more information about this error, try `rustc --explain E0596`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

## 4. 兩邊都加一個 `mut`

給：

```rust
fn main() {
    let a = vec![1, 2, 3];
    let mut b = a;
    b.push(4);
    println!("{b:?}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20a%20%3D%20vec%21%5B1%2C%202%2C%203%5D%3B%0A%20%20%20%20let%20mut%20b%20%3D%20a%3B%0A%20%20%20%20b.push%284%29%3B%0A%20%20%20%20println%21%28%22%7Bb%3A%3F%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
[1, 2, 3, 4]
```

</details>

借：

```rust
fn main() {
    let a = vec![1, 2, 3];
    let mut b = &a;
    b.push(4);
    println!("{b:?}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20a%20%3D%20vec%21%5B1%2C%202%2C%203%5D%3B%0A%20%20%20%20let%20mut%20b%20%3D%20%26a%3B%0A%20%20%20%20b.push%284%29%3B%0A%20%20%20%20println%21%28%22%7Bb%3A%3F%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
warning: variable does not need to be mutable
 --> src/main.rs:3:13
  |
3 |     let mut b = &a;
  |         ----^
  |         |
  |         help: remove this `mut`
  |
  = note: `#[warn(unused_mut)]` (part of `#[warn(unused)]`) on by default

error[E0596]: cannot borrow `*b` as mutable, as it is behind a `&` reference
 --> src/main.rs:4:5
  |
4 |     b.push(4);
  |     ^ `b` is a `&` reference, so it cannot be borrowed as mutable
  |
help: consider changing this to be a mutable reference
  |
3 |     let mut b = &mut a;
  |                  +++

For more information about this error, try `rustc --explain E0596`.
warning: `playground` (bin "playground") generated 1 warning
error: could not compile `playground` (bin "playground") due to 1 previous error; 1 warning emitted
```

</details>

## 5. C 的表，少了一欄

| | 改位址 | 改內容 | 誰負責 `free` |
|---|---|---|---|
| `let b = a` | ❌ | ❌ | b |
| `let b = &a` | ❌ | ❌ | 還是 a |

C 的 `show` 和 `send`，型別一模一樣，但有一個會把你的記憶體 `free` 掉：

```c
#include <stdio.h>
#include <stdlib.h>

void show(int *v) {
    printf("%d\n", v[0]);
}

void send(int *v) {
    printf("送出 %d\n", v[0]);
    free(v);
}

int main(void) {
    int *a = malloc(3 * sizeof(int));
    a[0] = 99;
    show(a);
    send(a);
    show(a);
}
```

**[▶ 在 Compiler Explorer 執行](https://godbolt.org/clientstate/eyJzZXNzaW9ucyI6IFt7ImlkIjogMSwgImxhbmd1YWdlIjogImMiLCAic291cmNlIjogIiNpbmNsdWRlIDxzdGRpby5oPlxuI2luY2x1ZGUgPHN0ZGxpYi5oPlxuXG52b2lkIHNob3coaW50ICp2KSB7XG4gICAgcHJpbnRmKFwiJWRcXG5cIiwgdlswXSk7XG59XG5cbnZvaWQgc2VuZChpbnQgKnYpIHtcbiAgICBwcmludGYoXCJcdTkwMDFcdTUxZmEgJWRcXG5cIiwgdlswXSk7XG4gICAgZnJlZSh2KTtcbn1cblxuaW50IG1haW4odm9pZCkge1xuICAgIGludCAqYSA9IG1hbGxvYygzICogc2l6ZW9mKGludCkpO1xuICAgIGFbMF0gPSA5OTtcbiAgICBzaG93KGEpO1xuICAgIHNlbmQoYSk7XG4gICAgc2hvdyhhKTtcbn1cbiIsICJjb21waWxlcnMiOiBbXSwgImV4ZWN1dG9ycyI6IFt7ImFyZ3VtZW50cyI6ICIiLCAic3RkaW4iOiAiIiwgImNvbXBpbGVyIjogeyJpZCI6ICJjZzEzMiIsICJsaWJzIjogW10sICJvcHRpb25zIjogIi1XYWxsIC1XZXh0cmEifX1dfV19)**（打開就會自動跑；第一次會跳出隱私權說明，關掉就看得到結果）

最後那個數字每次執行都可能不一樣，因為那塊記憶體已經還回去了。

<details><summary>看結果</summary>

```text
99
送出 99
147869
```

</details>

Rust 看宣告就知道。`look` 是用借的，`take` 是用給的，猜猜看「釋放」會在哪裡印出來：

```rust
struct Data;

impl Drop for Data {
    fn drop(&mut self) {
        println!("釋放");
    }
}

fn look(_d: &Data) {
    println!("look");
}

fn take(_d: Data) {
    println!("take");
}

fn main() {
    let a = Data;
    look(&a);
    look(&a);
    take(a);
    println!("main 結束前");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=struct%20Data%3B%0A%0Aimpl%20Drop%20for%20Data%20%7B%0A%20%20%20%20fn%20drop%28%26mut%20self%29%20%7B%0A%20%20%20%20%20%20%20%20println%21%28%22%E9%87%8B%E6%94%BE%22%29%3B%0A%20%20%20%20%7D%0A%7D%0A%0Afn%20look%28_d%3A%20%26Data%29%20%7B%0A%20%20%20%20println%21%28%22look%22%29%3B%0A%7D%0A%0Afn%20take%28_d%3A%20Data%29%20%7B%0A%20%20%20%20println%21%28%22take%22%29%3B%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20a%20%3D%20Data%3B%0A%20%20%20%20look%28%26a%29%3B%0A%20%20%20%20look%28%26a%29%3B%0A%20%20%20%20take%28a%29%3B%0A%20%20%20%20println%21%28%22main%20%E7%B5%90%E6%9D%9F%E5%89%8D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
look
look
take
釋放
main 結束前
```

</details>

## 6. 最後一題

把 a 換成整數 5，不加 `&`，一樣 show 兩次：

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

會不會過？先猜，再自己跑跑看。為什麼，下一集講。

---

## 常見問題

### 應該寫 `&[i32]`，不是 `&Vec<i32>` 吧？

對，實務上寫 `&[i32]`，陣列也能傳。影片裡用 `&Vec<i32>`，是為了跟原本的程式只差一個 `&`。

```rust
fn show(v: &[i32]) {
    println!("{v:?}");
}

fn main() {
    let a = vec![1, 2, 3];
    show(&a);
    show(&[4, 5]);
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20show%28v%3A%20%26%5Bi32%5D%29%20%7B%0A%20%20%20%20println%21%28%22%7Bv%3A%3F%7D%22%29%3B%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20a%20%3D%20vec%21%5B1%2C%202%2C%203%5D%3B%0A%20%20%20%20show%28%26a%29%3B%0A%20%20%20%20show%28%26%5B4%2C%205%5D%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
[1, 2, 3]
[4, 5]
```

</details>

### 用 `clone` 不就好了？

可以，兩次都會過。但只是印出來，就要整份抄一次。只是要看，用借的就好。

```rust
fn show(v: Vec<i32>) {
    println!("{v:?}");
}

fn main() {
    let a = vec![1, 2, 3];
    show(a.clone());
    show(a);
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20show%28v%3A%20Vec%3Ci32%3E%29%20%7B%0A%20%20%20%20println%21%28%22%7Bv%3A%3F%7D%22%29%3B%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20a%20%3D%20vec%21%5B1%2C%202%2C%203%5D%3B%0A%20%20%20%20show%28a.clone%28%29%29%3B%0A%20%20%20%20show%28a%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
[1, 2, 3]
[1, 2, 3]
```

</details>

### `let mut b = &a` 的 `mut` 真的沒用嗎？

有用，可以讓 b 改去借別人。

```rust
fn main() {
    let a = vec![1, 2, 3];
    let c = vec![9];
    let mut b = &a;
    println!("{b:?}");
    b = &c;
    println!("{b:?}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20a%20%3D%20vec%21%5B1%2C%202%2C%203%5D%3B%0A%20%20%20%20let%20c%20%3D%20vec%21%5B9%5D%3B%0A%20%20%20%20let%20mut%20b%20%3D%20%26a%3B%0A%20%20%20%20println%21%28%22%7Bb%3A%3F%7D%22%29%3B%0A%20%20%20%20b%20%3D%20%26c%3B%0A%20%20%20%20println%21%28%22%7Bb%3A%3F%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
[1, 2, 3]
[9]
```

</details>

### C 的四種寫法，Rust 都有嗎？

都有。`&mut` 第 5 集會講。

```rust
fn main() {
    let (mut n, mut m) = (1, 2);

    let p = &n; // const int * const p
    println!("{p}");

    let mut p = &n; // const int *p
    println!("{p}");
    p = &m;
    println!("{p}");

    let p = &mut n; // int * const p
    *p = 10;
    println!("{p}");

    let mut p = &mut n; // int *p
    *p = 20;
    p = &mut m;
    *p = 30;
    println!("{n} {m}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20%28mut%20n%2C%20mut%20m%29%20%3D%20%281%2C%202%29%3B%0A%0A%20%20%20%20let%20p%20%3D%20%26n%3B%20%2F%2F%20const%20int%20%2A%20const%20p%0A%20%20%20%20println%21%28%22%7Bp%7D%22%29%3B%0A%0A%20%20%20%20let%20mut%20p%20%3D%20%26n%3B%20%2F%2F%20const%20int%20%2Ap%0A%20%20%20%20println%21%28%22%7Bp%7D%22%29%3B%0A%20%20%20%20p%20%3D%20%26m%3B%0A%20%20%20%20println%21%28%22%7Bp%7D%22%29%3B%0A%0A%20%20%20%20let%20p%20%3D%20%26mut%20n%3B%20%2F%2F%20int%20%2A%20const%20p%0A%20%20%20%20%2Ap%20%3D%2010%3B%0A%20%20%20%20println%21%28%22%7Bp%7D%22%29%3B%0A%0A%20%20%20%20let%20mut%20p%20%3D%20%26mut%20n%3B%20%2F%2F%20int%20%2Ap%0A%20%20%20%20%2Ap%20%3D%2020%3B%0A%20%20%20%20p%20%3D%20%26mut%20m%3B%0A%20%20%20%20%2Ap%20%3D%2030%3B%0A%20%20%20%20println%21%28%22%7Bn%7D%20%7Bm%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
1
1
2
10
20 30
```

</details>

C 的後三種，改了不能改的地方，編譯器會這樣說：

```c
int main(void) {
    int n = 1, m = 2;
    const int *p2 = &n;        *p2 = 5;
    int * const p3 = &n;       p3 = &m;
    const int * const p4 = &n; *p4 = 5; p4 = &m;
}
```

**[▶ 在 Compiler Explorer 執行](https://godbolt.org/clientstate/eyJzZXNzaW9ucyI6IFt7ImlkIjogMSwgImxhbmd1YWdlIjogImMiLCAic291cmNlIjogImludCBtYWluKHZvaWQpIHtcbiAgICBpbnQgbiA9IDEsIG0gPSAyO1xuICAgIGNvbnN0IGludCAqcDIgPSAmbjsgICAgICAgICpwMiA9IDU7XG4gICAgaW50ICogY29uc3QgcDMgPSAmbjsgICAgICAgcDMgPSAmbTtcbiAgICBjb25zdCBpbnQgKiBjb25zdCBwNCA9ICZuOyAqcDQgPSA1OyBwNCA9ICZtO1xufVxuIiwgImNvbXBpbGVycyI6IFtdLCAiZXhlY3V0b3JzIjogW3siYXJndW1lbnRzIjogIiIsICJzdGRpbiI6ICIiLCAiY29tcGlsZXIiOiB7ImlkIjogImNnMTMyIiwgImxpYnMiOiBbXSwgIm9wdGlvbnMiOiAiLVdhbGwgLVdleHRyYSJ9fV19XX0%3D)**（打開就會自動跑；第一次會跳出隱私權說明，關掉就看得到結果）

<details><summary>看結果</summary>

```text
prog.c: In function 'main':
prog.c:3:36: error: assignment of read-only location '*p2'
    3 |     const int *p2 = &n;        *p2 = 5;
      |                                    ^
prog.c:4:35: error: assignment of read-only variable 'p3'
    4 |     int * const p3 = &n;       p3 = &m;
      |                                   ^
prog.c:5:36: error: assignment of read-only location '*(const int *)p4'
    5 |     const int * const p4 = &n; *p4 = 5; p4 = &m;
      |                                    ^
prog.c:5:44: error: assignment of read-only variable 'p4'
    5 |     const int * const p4 = &n; *p4 = 5; p4 = &m;
      |                                            ^
prog.c:4:17: warning: variable 'p3' set but not used [-Wunused-but-set-variable]
    4 |     int * const p3 = &n;       p3 = &m;
      |                 ^~
```

</details>

### 所以 Rust 的 `&` 就是 C 的 `const` 指標？

不一樣。C 的 `const` 只管「不能透過我改」，別人改了，你會看到新的值：

```c
#include <stdio.h>
int main(void) {
    int n = 3;
    const int * const p = &n;
    n = 4;
    printf("%d\n", *p);
}
```

**[▶ 在 Compiler Explorer 執行](https://godbolt.org/clientstate/eyJzZXNzaW9ucyI6IFt7ImlkIjogMSwgImxhbmd1YWdlIjogImMiLCAic291cmNlIjogIiNpbmNsdWRlIDxzdGRpby5oPlxuaW50IG1haW4odm9pZCkge1xuICAgIGludCBuID0gMztcbiAgICBjb25zdCBpbnQgKiBjb25zdCBwID0gJm47XG4gICAgbiA9IDQ7XG4gICAgcHJpbnRmKFwiJWRcXG5cIiwgKnApO1xufVxuIiwgImNvbXBpbGVycyI6IFtdLCAiZXhlY3V0b3JzIjogW3siYXJndW1lbnRzIjogIiIsICJzdGRpbiI6ICIiLCAiY29tcGlsZXIiOiB7ImlkIjogImNnMTMyIiwgImxpYnMiOiBbXSwgIm9wdGlvbnMiOiAiLVdhbGwgLVdleHRyYSJ9fV19XX0%3D)**（打開就會自動跑；第一次會跳出隱私權說明，關掉就看得到結果）

<details><summary>看結果</summary>

```text
4
```

</details>

Rust 借出去的期間，原主人也不能改：

```rust
fn main() {
    let mut n = 3;
    let p = &n;
    n = 4;
    println!("{p}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20n%20%3D%203%3B%0A%20%20%20%20let%20p%20%3D%20%26n%3B%0A%20%20%20%20n%20%3D%204%3B%0A%20%20%20%20println%21%28%22%7Bp%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0506]: cannot assign to `n` because it is borrowed
 --> src/main.rs:4:5
  |
3 |     let p = &n;
  |             -- `n` is borrowed here
4 |     n = 4;
  |     ^^^^^ `n` is assigned to here but it was already borrowed
5 |     println!("{p}");
  |                - borrow later used here

warning: value assigned to `n` is never read
 --> src/main.rs:4:5
  |
4 |     n = 4;
  |     ^^^^^
  |
  = help: maybe it is overwritten before being read?
  = note: `#[warn(unused_assignments)]` (part of `#[warn(unused)]`) on by default

For more information about this error, try `rustc --explain E0506`.
warning: `playground` (bin "playground") generated 1 warning
error: could not compile `playground` (bin "playground") due to 1 previous error; 1 warning emitted
```

</details>

### C 的 `const` 可以強制轉掉吧？

對，轉掉之後照樣能改。原本的變數不是 `const` 才合法。

```c
#include <stdio.h>

int main(void) {
    int n = 3;
    const int *p = &n;
    *(int *)p = 4;
    printf("%d\n", n);
}
```

**[▶ 在 Compiler Explorer 執行](https://godbolt.org/clientstate/eyJzZXNzaW9ucyI6IFt7ImlkIjogMSwgImxhbmd1YWdlIjogImMiLCAic291cmNlIjogIiNpbmNsdWRlIDxzdGRpby5oPlxuXG5pbnQgbWFpbih2b2lkKSB7XG4gICAgaW50IG4gPSAzO1xuICAgIGNvbnN0IGludCAqcCA9ICZuO1xuICAgICooaW50ICopcCA9IDQ7XG4gICAgcHJpbnRmKFwiJWRcXG5cIiwgbik7XG59XG4iLCAiY29tcGlsZXJzIjogW10sICJleGVjdXRvcnMiOiBbeyJhcmd1bWVudHMiOiAiIiwgInN0ZGluIjogIiIsICJjb21waWxlciI6IHsiaWQiOiAiY2cxMzIiLCAibGlicyI6IFtdLCAib3B0aW9ucyI6ICItV2FsbCAtV2V4dHJhIn19XX1dfQ%3D%3D)**（打開就會自動跑；第一次會跳出隱私權說明，關掉就看得到結果）

<details><summary>看結果</summary>

```text
4
```

</details>

### C 的 `const struct`，裡面指標指到的東西也不能改嗎？

可以改，C 只鎖一層。Rust 的 `Vec` 沒寫 `mut`，連裡面的元素都不能改（見第 3 段的「給」）。

```c
#include <stdio.h>
#include <stdlib.h>
struct Vec { int *data; int len; };
int main(void) {
    int *mem = malloc(3 * sizeof(int));
    mem[0] = 1;
    const struct Vec a = { mem, 3 };
    a.data[0] = 99;
    printf("%d\n", a.data[0]);
    free(a.data);
}
```

**[▶ 在 Compiler Explorer 執行](https://godbolt.org/clientstate/eyJzZXNzaW9ucyI6IFt7ImlkIjogMSwgImxhbmd1YWdlIjogImMiLCAic291cmNlIjogIiNpbmNsdWRlIDxzdGRpby5oPlxuI2luY2x1ZGUgPHN0ZGxpYi5oPlxuc3RydWN0IFZlYyB7IGludCAqZGF0YTsgaW50IGxlbjsgfTtcbmludCBtYWluKHZvaWQpIHtcbiAgICBpbnQgKm1lbSA9IG1hbGxvYygzICogc2l6ZW9mKGludCkpO1xuICAgIG1lbVswXSA9IDE7XG4gICAgY29uc3Qgc3RydWN0IFZlYyBhID0geyBtZW0sIDMgfTtcbiAgICBhLmRhdGFbMF0gPSA5OTtcbiAgICBwcmludGYoXCIlZFxcblwiLCBhLmRhdGFbMF0pO1xuICAgIGZyZWUoYS5kYXRhKTtcbn1cbiIsICJjb21waWxlcnMiOiBbXSwgImV4ZWN1dG9ycyI6IFt7ImFyZ3VtZW50cyI6ICIiLCAic3RkaW4iOiAiIiwgImNvbXBpbGVyIjogeyJpZCI6ICJjZzEzMiIsICJsaWJzIjogW10sICJvcHRpb25zIjogIi1XYWxsIC1XZXh0cmEifX1dfV19)**（打開就會自動跑；第一次會跳出隱私權說明，關掉就看得到結果）

<details><summary>看結果</summary>

```text
99
```

</details>
