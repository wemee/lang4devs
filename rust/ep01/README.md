# 第 1 集：`let b = a;` 之後，a 就不能用了

影片裡的程式都在這裡，可以自己改、自己跑。結果預設收起來，**先猜再打開**。

下面的結果是 2026-12-25 用 Rust 1.101.0（edition 2024）和 gcc 13.2（`-Wall -Wextra`）實際跑出來的。Rust Playground 會一直更新到最新的 stable，日後錯誤訊息的字句可能略有不同。

## 1. 先猜

Python：

```python
a = [1, 2, 3]
b = a
b.append(4)
print(a)
```

<details><summary>看結果</summary>

```text
[1, 2, 3, 4]
```

</details>

一樣的事，換成 Rust：

```rust
fn main() {
    let a = vec![1, 2, 3];
    let mut b = a;
    b.push(4);
    println!("{a:?}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20a%20%3D%20vec%21%5B1%2C%202%2C%203%5D%3B%0A%20%20%20%20let%20mut%20b%20%3D%20a%3B%0A%20%20%20%20b.push%284%29%3B%0A%20%20%20%20println%21%28%22%7Ba%3A%3F%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

- A：印出 `[1, 2, 3, 4]`，跟 Python 一樣
- B：印出 `[1, 2, 3]`，Rust 幫你複製了一份
- C：以上皆非

<details><summary>看結果</summary>

```text
error[E0382]: borrow of moved value: `a`
 --> src/main.rs:5:16
  |
2 |     let a = vec![1, 2, 3];
  |         - move occurs because `a` has type `Vec<i32>`, which does not implement the `Copy` trait
3 |     let mut b = a;
  |                 - value moved here
4 |     b.push(4);
5 |     println!("{a:?}");
  |                ^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let mut b = a.clone();
  |                  ++++++++

For more information about this error, try `rustc --explain E0382`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

## 2. a 的資料去哪了？

```rust
fn main() {
    let a = vec![1, 2, 3];
    println!("a 的資料在 {:p}", a.as_ptr());
    let b = a;
    println!("b 的資料在 {:p}", b.as_ptr());
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20a%20%3D%20vec%21%5B1%2C%202%2C%203%5D%3B%0A%20%20%20%20println%21%28%22a%20%E7%9A%84%E8%B3%87%E6%96%99%E5%9C%A8%20%7B%3Ap%7D%22%2C%20a.as_ptr%28%29%29%3B%0A%20%20%20%20let%20b%20%3D%20a%3B%0A%20%20%20%20println%21%28%22b%20%E7%9A%84%E8%B3%87%E6%96%99%E5%9C%A8%20%7B%3Ap%7D%22%2C%20b.as_ptr%28%29%29%3B%0A%7D%0A)**（打開後按 RUN）

位址每次執行都不一樣，要看的是上下兩行有沒有相同。

<details><summary>看結果</summary>

```text
a 的資料在 0x5deeaf3a4d60
b 的資料在 0x5deeaf3a4d60
```

</details>

## 3. 一塊記憶體，兩個主人

```c
#include <stdio.h>
#include <stdlib.h>

void finish(int *p) {
    printf("%d\n", p[0]);
    fflush(stdout);
    free(p);
}

int main(void) {
    int *a = malloc(3 * sizeof(int));
    int *b = a;
    b[0] = 99;
    finish(a);
    finish(b);
}
```

**[▶ 在 Compiler Explorer 執行](https://godbolt.org/clientstate/eyJzZXNzaW9ucyI6IFt7ImlkIjogMSwgImxhbmd1YWdlIjogImMiLCAic291cmNlIjogIiNpbmNsdWRlIDxzdGRpby5oPlxuI2luY2x1ZGUgPHN0ZGxpYi5oPlxuXG52b2lkIGZpbmlzaChpbnQgKnApIHtcbiAgICBwcmludGYoXCIlZFxcblwiLCBwWzBdKTtcbiAgICBmZmx1c2goc3Rkb3V0KTtcbiAgICBmcmVlKHApO1xufVxuXG5pbnQgbWFpbih2b2lkKSB7XG4gICAgaW50ICphID0gbWFsbG9jKDMgKiBzaXplb2YoaW50KSk7XG4gICAgaW50ICpiID0gYTtcbiAgICBiWzBdID0gOTk7XG4gICAgZmluaXNoKGEpO1xuICAgIGZpbmlzaChiKTtcbn1cbiIsICJjb21waWxlcnMiOiBbXSwgImV4ZWN1dG9ycyI6IFt7ImFyZ3VtZW50cyI6ICIiLCAic3RkaW4iOiAiIiwgImNvbXBpbGVyIjogeyJpZCI6ICJjZzEzMiIsICJsaWJzIjogW10sICJvcHRpb25zIjogIi1XYWxsIC1XZXh0cmEifX1dfV19)**（打開就會自動跑；第一次會跳出隱私權說明，關掉就看得到結果）

第二個數字每次執行都不一樣，因為那塊記憶體已經還回去了。

<details><summary>看結果</summary>

```text
99
18316

free(): double free detected in tcache 2
```

</details>

## 4. 只有一個主人，就只釋放一次

```rust
struct Data;

impl Drop for Data {
    fn drop(&mut self) {
        println!("釋放");
    }
}

fn main() {
    let a = Data;
    let b = a;
    println!("main 結束前");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=struct%20Data%3B%0A%0Aimpl%20Drop%20for%20Data%20%7B%0A%20%20%20%20fn%20drop%28%26mut%20self%29%20%7B%0A%20%20%20%20%20%20%20%20println%21%28%22%E9%87%8B%E6%94%BE%22%29%3B%0A%20%20%20%20%7D%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20a%20%3D%20Data%3B%0A%20%20%20%20let%20b%20%3D%20a%3B%0A%20%20%20%20println%21%28%22main%20%E7%B5%90%E6%9D%9F%E5%89%8D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

會有一個 `unused variable: b` 的警告，是正常的。

<details><summary>看結果</summary>

```text
main 結束前
釋放

warning: unused variable: `b`
  --> src/main.rs:11:9
   |
11 |     let b = a;
   |         ^ help: if this is intentional, prefix it with an underscore: `_b`
   |
   = note: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default

warning: `playground` (bin "playground") generated 1 warning (run `cargo fix --bin "playground" -p playground` to apply 1 suggestion)
```

</details>

## 5. 兩個都要用：clone

```rust
fn main() {
    let a = vec![1, 2, 3];
    let mut b = a.clone();
    b.push(4);
    println!("{a:?}");
    println!("{b:?}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20a%20%3D%20vec%21%5B1%2C%202%2C%203%5D%3B%0A%20%20%20%20let%20mut%20b%20%3D%20a.clone%28%29%3B%0A%20%20%20%20b.push%284%29%3B%0A%20%20%20%20println%21%28%22%7Ba%3A%3F%7D%22%29%3B%0A%20%20%20%20println%21%28%22%7Bb%3A%3F%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
[1, 2, 3]
[1, 2, 3, 4]
```

</details>

## 6. 最後一題

這次沒有 b，只是呼叫一個函式把 a 印出來，然後自己再印一次。會不會過？

```rust
fn show(v: Vec<i32>) {
    println!("{v:?}");
}

fn main() {
    let a = vec![1, 2, 3];
    show(a);
    println!("{a:?}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20show%28v%3A%20Vec%3Ci32%3E%29%20%7B%0A%20%20%20%20println%21%28%22%7Bv%3A%3F%7D%22%29%3B%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20a%20%3D%20vec%21%5B1%2C%202%2C%203%5D%3B%0A%20%20%20%20show%28a%29%3B%0A%20%20%20%20println%21%28%22%7Ba%3A%3F%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0382]: borrow of moved value: `a`
 --> src/main.rs:8:16
  |
6 |     let a = vec![1, 2, 3];
  |         - move occurs because `a` has type `Vec<i32>`, which does not implement the `Copy` trait
7 |     show(a);
  |          - value moved here
8 |     println!("{a:?}");
  |                ^ value borrowed here after move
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
7 |     show(a.clone());
  |           ++++++++

For more information about this error, try `rustc --explain E0382`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

---

## 常見問題

### 我用整數試，沒報錯啊

對。整數有實作 `Copy`，賦值是複製，所以兩個都能用。

```rust
fn main() {
    let a = 5;
    let b = a;
    println!("{a} {b}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20a%20%3D%205%3B%0A%20%20%20%20let%20b%20%3D%20a%3B%0A%20%20%20%20println%21%28%22%7Ba%7D%20%7Bb%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
5 5
```

</details>

### a 就永遠不能用了嗎？

宣告成 `let mut a`，重新給它一個新的值就能再用。

```rust
fn main() {
    let mut a = vec![1, 2, 3];
    let b = a;
    a = vec![9];
    println!("{a:?} {b:?}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20a%20%3D%20vec%21%5B1%2C%202%2C%203%5D%3B%0A%20%20%20%20let%20b%20%3D%20a%3B%0A%20%20%20%20a%20%3D%20vec%21%5B9%5D%3B%0A%20%20%20%20println%21%28%22%7Ba%3A%3F%7D%20%7Bb%3A%3F%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
[9] [1, 2, 3]
```

</details>

### 你說資料沒動，可是有複製東西吧？

有。複製了 `Vec` 自己的 24 bytes（指標、長度、容量，64 位元平台）。沒動的是它指到的那三個數字。

```rust
fn main() {
    println!("{}", size_of::<Vec<i32>>());
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20size_of%3A%3A%3CVec%3Ci32%3E%3E%28%29%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
24
```

</details>

### Java、JavaScript、Ruby 真的跟 Python 一樣？

物件和陣列都一樣，改 b 會動到 a。

```java
import java.util.*;

class Main {
    public static void main(String[] args) {
        List<Integer> a = new ArrayList<>(List.of(1, 2, 3));
        List<Integer> b = a;
        b.add(4);
        System.out.println(a);
    }
}
```

<details><summary>看結果</summary>

```text
[1, 2, 3, 4]
```

</details>

```js
const a = [1, 2, 3];
const b = a;
b.push(4);
console.log(a);
```

<details><summary>看結果</summary>

```text
[ 1, 2, 3, 4 ]
```

</details>

```ruby
a = [1, 2, 3]
b = a
b << 4
p a
```

<details><summary>看結果</summary>

```text
[1, 2, 3, 4]
```

</details>
