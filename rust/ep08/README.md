# 第 8 集：加了 `'a` 還是不過

影片裡的程式都在這裡，可以自己改、自己跑。結果預設收起來，**先猜再打開**。

下面的結果是 2026-12-30 用 Rust 1.101.0（edition 2024）、Python 3.14 和 gcc 13.2（`-Wall -Wextra`）實際跑出來的。Rust Playground 會一直更新到最新的 stable，日後錯誤訊息的字句可能略有不同。

## 1. 先猜

在函式裡做好一個字串，想借給外面看：

```rust
fn make() -> &str {
    let s = String::from("foo");
    &s
}

fn main() {
    println!("{}", make());
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20make%28%29%20-%3E%20%26str%20%7B%0A%20%20%20%20let%20s%20%3D%20String%3A%3Afrom%28%22foo%22%29%3B%0A%20%20%20%20%26s%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20make%28%29%29%3B%0A%7D%0A)**（打開後按 RUN）

- A：會過
- B：不會過

<details><summary>看結果</summary>

```text
error[E0106]: missing lifetime specifier
 --> src/main.rs:1:14
  |
1 | fn make() -> &str {
  |              ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but there is no value for it to be borrowed from
help: consider using the `'static` lifetime, but this is uncommon unless you're returning a borrowed value from a `const` or a `static`
  |
1 | fn make() -> &'static str {
  |               +++++++
help: instead, you are more likely to want to return an owned value
  |
1 - fn make() -> &str {
1 + fn make() -> String {
  |

For more information about this error, try `rustc --explain E0106`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

## 2. 給它一個壽命

lifetime 就是壽命，這個借來的可以用多久。`'a` 是幫這個壽命取一個名字。寫上去，會過嗎？

```rust
fn make<'a>() -> &'a str {
    let s = String::from("foo");
    &s
}

fn main() {
    println!("{}", make());
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20make%3C%27a%3E%28%29%20-%3E%20%26%27a%20str%20%7B%0A%20%20%20%20let%20s%20%3D%20String%3A%3Afrom%28%22foo%22%29%3B%0A%20%20%20%20%26s%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20make%28%29%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0515]: cannot return reference to local variable `s`
 --> src/main.rs:3:5
  |
3 |     &s
  |     ^^ returns a reference to data owned by the current function

For more information about this error, try `rustc --explain E0515`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

換 `'static`，意思是可以用到程式結束：

```rust
fn make() -> &'static str {
    let s = String::from("foo");
    &s
}

fn main() {
    println!("{}", make());
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20make%28%29%20-%3E%20%26%27static%20str%20%7B%0A%20%20%20%20let%20s%20%3D%20String%3A%3Afrom%28%22foo%22%29%3B%0A%20%20%20%20%26s%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20make%28%29%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0515]: cannot return reference to local variable `s`
 --> src/main.rs:3:5
  |
3 |     &s
  |     ^^ returns a reference to data owned by the current function

For more information about this error, try `rustc --explain E0515`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

`'a` 是寫給編譯器看的。你寫了，`s` 也不會多活一秒。

## 3. 放你過會怎樣

`s` 是主人，外面拿到的只是借的。函式一結束，`s` 走了，它的記憶體也跟著收掉。C 可以這樣寫：

```c
#include <stdio.h>

char *make(void) {
    char s[] = "foo";
    return s;
}

int main(void) {
    printf("%s\n", make());
}
```

**[▶ 在 Compiler Explorer 執行](https://godbolt.org/clientstate/eyJzZXNzaW9ucyI6IFt7ImlkIjogMSwgImxhbmd1YWdlIjogImMiLCAic291cmNlIjogIiNpbmNsdWRlIDxzdGRpby5oPlxuXG5jaGFyICptYWtlKHZvaWQpIHtcbiAgICBjaGFyIHNbXSA9IFwiZm9vXCI7XG4gICAgcmV0dXJuIHM7XG59XG5cbmludCBtYWluKHZvaWQpIHtcbiAgICBwcmludGYoXCIlc1xcblwiLCBtYWtlKCkpO1xufVxuIiwgImNvbXBpbGVycyI6IFtdLCAiZXhlY3V0b3JzIjogW3siYXJndW1lbnRzIjogIiIsICJzdGRpbiI6ICIiLCAiY29tcGlsZXIiOiB7ImlkIjogImNnMTMyIiwgImxpYnMiOiBbXSwgIm9wdGlvbnMiOiAiLVdhbGwgLVdleHRyYSJ9fV19XX0%3D)**（打開就會自動跑；第一次會跳出隱私權說明，關掉就看得到結果）

<details><summary>看結果</summary>

```text
<source>: In function 'make':
<source>:5:12: warning: function returns address of local variable [-Wreturn-local-addr]
    5 |     return s;
      |            ^
Program terminated with signal SIGSEGV (11)
```

</details>

這是 gcc 的結果。換成 clang 一樣會警告，一樣讓你跑，印出來的是亂碼。

## 4. 不要借，直接給

其實編譯器第一次就講了：你要的，應該是自己有一份的（owned），不是借的。

```rust
fn make() -> String {
    let s = String::from("foo");
    s
}

fn main() {
    println!("{}", make());
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20make%28%29%20-%3E%20String%20%7B%0A%20%20%20%20let%20s%20%3D%20String%3A%3Afrom%28%22foo%22%29%3B%0A%20%20%20%20s%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20make%28%29%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
foo
```

</details>

`s` 已經給出去，就不是主人了。外面接到的才是主人，所以東西還在。

## 5. 那 `'a` 什麼時候用？

兩個字串，回傳比較長的那個。兩個都是外面傳進來的，函式結束，東西也還在：

```rust
fn longer(x: &str, y: &str) -> &str {
    if x.len() > y.len() { x } else { y }
}

fn main() {
    println!("{}", longer("hello", "foo"));
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20longer%28x%3A%20%26str%2C%20y%3A%20%26str%29%20-%3E%20%26str%20%7B%0A%20%20%20%20if%20x.len%28%29%20%3E%20y.len%28%29%20%7B%20x%20%7D%20else%20%7B%20y%20%7D%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20longer%28%22hello%22%2C%20%22foo%22%29%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0106]: missing lifetime specifier
 --> src/main.rs:1:32
  |
1 | fn longer(x: &str, y: &str) -> &str {
  |              ----     ----     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `x` or `y`
help: consider introducing a named lifetime parameter
  |
1 | fn longer<'a>(x: &'a str, y: &'a str) -> &'a str {
  |          ++++     ++          ++          ++

For more information about this error, try `rustc --explain E0106`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

它問的是：你回傳的這個，是跟 `x` 借的，還是跟 `y` 借的？都標上同一個 `'a`，就是在說兩個都有可能：

```rust
fn longer<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

fn main() {
    println!("{}", longer("hello", "foo"));
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20longer%3C%27a%3E%28x%3A%20%26%27a%20str%2C%20y%3A%20%26%27a%20str%29%20-%3E%20%26%27a%20str%20%7B%0A%20%20%20%20if%20x.len%28%29%20%3E%20y.len%28%29%20%7B%20x%20%7D%20else%20%7B%20y%20%7D%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20longer%28%22hello%22%2C%20%22foo%22%29%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
hello
```

</details>

講清楚了，編譯器就抓得到這種：`y` 在裡面的大括號就收掉了，外面還想印。

```rust
fn longer<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

fn main() {
    let x = String::from("hello");
    let r;
    {
        let y = String::from("foo");
        r = longer(&x, &y);
    }
    println!("{r}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20longer%3C%27a%3E%28x%3A%20%26%27a%20str%2C%20y%3A%20%26%27a%20str%29%20-%3E%20%26%27a%20str%20%7B%0A%20%20%20%20if%20x.len%28%29%20%3E%20y.len%28%29%20%7B%20x%20%7D%20else%20%7B%20y%20%7D%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20x%20%3D%20String%3A%3Afrom%28%22hello%22%29%3B%0A%20%20%20%20let%20r%3B%0A%20%20%20%20%7B%0A%20%20%20%20%20%20%20%20let%20y%20%3D%20String%3A%3Afrom%28%22foo%22%29%3B%0A%20%20%20%20%20%20%20%20r%20%3D%20longer%28%26x%2C%20%26y%29%3B%0A%20%20%20%20%7D%0A%20%20%20%20println%21%28%22%7Br%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0597]: `y` does not live long enough
  --> src/main.rs:10:24
   |
 9 |         let y = String::from("foo");
   |             - binding `y` declared here
10 |         r = longer(&x, &y);
   |                        ^^ borrowed value does not live long enough
11 |     }
   |     - `y` dropped here while still borrowed
12 |     println!("{r}");
   |                - borrow later used here

For more information about this error, try `rustc --explain E0597`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

只有一個是借的，就不用寫，一定是跟它借的：

```rust
fn first(s: &str) -> &str {
    &s[0..1]
}

fn main() {
    println!("{}", first("foo"));
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20first%28s%3A%20%26str%29%20-%3E%20%26str%20%7B%0A%20%20%20%20%26s%5B0..1%5D%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20first%28%22foo%22%29%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
f
```

</details>

## 6. 最後一題

把資料寫進一個檔案，可是那個資料夾根本不存在。Python 會噴錯，不會走到下一行：

```python
open("/no/such/dir/a.txt", "w").write("data")
print("存檔成功")
```

換成 Rust，會印出什麼？

```rust
use std::fs;

fn main() {
    fs::write("/no/such/dir/a.txt", "data");
    println!("存檔成功");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=use%20std%3A%3Afs%3B%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20fs%3A%3Awrite%28%22%2Fno%2Fsuch%2Fdir%2Fa.txt%22%2C%20%22data%22%29%3B%0A%20%20%20%20println%21%28%22%E5%AD%98%E6%AA%94%E6%88%90%E5%8A%9F%22%29%3B%0A%7D%0A)**（打開後按 RUN）

提示：寫不進去的時候，`fs::write` 會怎麼跟你說？這樣寫，有去看它說什麼嗎？為什麼，下一集講。

---

## 常見問題

### 第 5 段回傳的明明是 `x`，為什麼 `y` 先走了也不行？

編譯器不會先跑一遍，只看函式第一行寫的 `'a`。如果只有 `x` 標 `'a`，就會過：

```rust
fn first<'a>(x: &'a str, _y: &str) -> &'a str {
    x
}

fn main() {
    let x = String::from("hello");
    let r;
    {
        let y = String::from("foo");
        r = first(&x, &y);
    }
    println!("{r}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20first%3C%27a%3E%28x%3A%20%26%27a%20str%2C%20_y%3A%20%26str%29%20-%3E%20%26%27a%20str%20%7B%0A%20%20%20%20x%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20x%20%3D%20String%3A%3Afrom%28%22hello%22%29%3B%0A%20%20%20%20let%20r%3B%0A%20%20%20%20%7B%0A%20%20%20%20%20%20%20%20let%20y%20%3D%20String%3A%3Afrom%28%22foo%22%29%3B%0A%20%20%20%20%20%20%20%20r%20%3D%20first%28%26x%2C%20%26y%29%3B%0A%20%20%20%20%7D%0A%20%20%20%20println%21%28%22%7Br%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
hello
```

</details>

### 直接回傳 `"foo"` 也不行嗎？

可以。它在執行檔裡，不是函式裡做的，可以用到程式結束。

```rust
fn make() -> &'static str {
    "foo"
}

fn main() {
    println!("{}", make());
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20make%28%29%20-%3E%20%26%27static%20str%20%7B%0A%20%20%20%20%22foo%22%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20make%28%29%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
foo
```

</details>

### 給出去的時候，真的沒有先釋放嗎？

沒有。看「釋放」印在哪裡：

```rust
struct Data;

impl Drop for Data {
    fn drop(&mut self) {
        println!("釋放");
    }
}

fn make() -> Data {
    let d = Data;
    println!("make 結束");
    d
}

fn main() {
    let _d = make();
    println!("main 結束");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=struct%20Data%3B%0A%0Aimpl%20Drop%20for%20Data%20%7B%0A%20%20%20%20fn%20drop%28%26mut%20self%29%20%7B%0A%20%20%20%20%20%20%20%20println%21%28%22%E9%87%8B%E6%94%BE%22%29%3B%0A%20%20%20%20%7D%0A%7D%0A%0Afn%20make%28%29%20-%3E%20Data%20%7B%0A%20%20%20%20let%20d%20%3D%20Data%3B%0A%20%20%20%20println%21%28%22make%20%E7%B5%90%E6%9D%9F%22%29%3B%0A%20%20%20%20d%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20_d%20%3D%20make%28%29%3B%0A%20%20%20%20println%21%28%22main%20%E7%B5%90%E6%9D%9F%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
make 結束
main 結束
釋放
```

</details>

### struct 裡面放借來的，也要寫 `'a` 嗎？

要。不寫就不過：

```rust
struct Line {
    text: &str,
}

fn main() {
    let line = Line { text: "foo" };
    println!("{}", line.text);
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=struct%20Line%20%7B%0A%20%20%20%20text%3A%20%26str%2C%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20line%20%3D%20Line%20%7B%20text%3A%20%22foo%22%20%7D%3B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20line.text%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0106]: missing lifetime specifier
 --> src/main.rs:2:11
  |
2 |     text: &str,
  |           ^ expected named lifetime parameter
  |
help: consider introducing a named lifetime parameter
  |
1 ~ struct Line<'a> {
2 ~     text: &'a str,
  |

For more information about this error, try `rustc --explain E0106`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

寫了就會過：

```rust
struct Line<'a> {
    text: &'a str,
}

fn main() {
    let line = Line { text: "foo" };
    println!("{}", line.text);
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=struct%20Line%3C%27a%3E%20%7B%0A%20%20%20%20text%3A%20%26%27a%20str%2C%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20line%20%3D%20Line%20%7B%20text%3A%20%22foo%22%20%7D%3B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20line.text%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
foo
```

</details>

### 這個方法借了兩個，為什麼不用寫？

有 `&self` 的時候，沒寫就當成是跟 `self` 借的。

```rust
struct Conf {
    name: String,
}

impl Conf {
    fn get(&self, _key: &str) -> &str {
        &self.name
    }
}

fn main() {
    let conf = Conf { name: String::from("foo") };
    println!("{}", conf.get("name"));
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=struct%20Conf%20%7B%0A%20%20%20%20name%3A%20String%2C%0A%7D%0A%0Aimpl%20Conf%20%7B%0A%20%20%20%20fn%20get%28%26self%2C%20_key%3A%20%26str%29%20-%3E%20%26str%20%7B%0A%20%20%20%20%20%20%20%20%26self.name%0A%20%20%20%20%7D%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20conf%20%3D%20Conf%20%7B%20name%3A%20String%3A%3Afrom%28%22foo%22%29%20%7D%3B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20conf.get%28%22name%22%29%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
foo
```

</details>

### 沒有主人的東西，借了卻沒事？

`&String::from("foo")` 是臨時做出來的，Rust 會幫你留到這個大括號結束。那是另一條規則，跟 `'a` 無關。

```rust
fn main() {
    let t = &String::from("foo");
    println!("{t}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20t%20%3D%20%26String%3A%3Afrom%28%22foo%22%29%3B%0A%20%20%20%20println%21%28%22%7Bt%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
foo
```

</details>

### C 換成 `malloc`，還會警告嗎？

這支在別的函式裡就 `free` 掉了，才回傳。gcc 13.2 開 `-Wall -Wextra` 沒有警告，印出來的是亂碼，每次都可能不一樣：

```c
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

void done(char *s) { free(s); }

char *make(void) {
    char *s = malloc(4);
    strcpy(s, "foo");
    done(s);
    return s;
}

int main(void) {
    printf("%s\n", make());
}
```

**[▶ 在 Compiler Explorer 執行](https://godbolt.org/clientstate/eyJzZXNzaW9ucyI6IFt7ImlkIjogMSwgImxhbmd1YWdlIjogImMiLCAic291cmNlIjogIiNpbmNsdWRlIDxzdGRpby5oPlxuI2luY2x1ZGUgPHN0ZGxpYi5oPlxuI2luY2x1ZGUgPHN0cmluZy5oPlxuXG52b2lkIGRvbmUoY2hhciAqcykgeyBmcmVlKHMpOyB9XG5cbmNoYXIgKm1ha2Uodm9pZCkge1xuICAgIGNoYXIgKnMgPSBtYWxsb2MoNCk7XG4gICAgc3RyY3B5KHMsIFwiZm9vXCIpO1xuICAgIGRvbmUocyk7XG4gICAgcmV0dXJuIHM7XG59XG5cbmludCBtYWluKHZvaWQpIHtcbiAgICBwcmludGYoXCIlc1xcblwiLCBtYWtlKCkpO1xufVxuIiwgImNvbXBpbGVycyI6IFtdLCAiZXhlY3V0b3JzIjogW3siYXJndW1lbnRzIjogIiIsICJzdGRpbiI6ICIiLCAiY29tcGlsZXIiOiB7ImlkIjogImNnMTMyIiwgImxpYnMiOiBbXSwgIm9wdGlvbnMiOiAiLVdhbGwgLVdleHRyYSJ9fV19XX0%3D)**（打開就會自動跑；第一次會跳出隱私權說明，關掉就看得到結果）

<details><summary>看結果</summary>

```text
2
```

</details>

### 我就是要讓它一直留著呢？

`leak` 就是故意不收，留到程式結束：

```rust
fn make() -> &'static str {
    let s = String::from("foo");
    s.leak()
}

fn main() {
    println!("{}", make());
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20make%28%29%20-%3E%20%26%27static%20str%20%7B%0A%20%20%20%20let%20s%20%3D%20String%3A%3Afrom%28%22foo%22%29%3B%0A%20%20%20%20s.leak%28%29%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20make%28%29%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
foo
```

</details>
