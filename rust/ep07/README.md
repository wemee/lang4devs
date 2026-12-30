# 第 7 集：`"foo"` 不是 `String`

影片裡的程式都在這裡，可以自己改、自己跑。結果預設收起來，**先猜再打開**。

下面的結果是 2026-12-30 用 Rust 1.101.0（edition 2024）、Java 22 和 gcc 13.2（`-Wall -Wextra`）實際跑出來的。Rust Playground 會一直更新到最新的 stable，日後錯誤訊息的字句可能略有不同。

## 1. 先猜

一個字串，放進字串型別的變數。Java 這樣寫，天經地義：

```java
class Main {
    public static void main(String[] args) {
        String name = "foo";
        System.out.println(name);
    }
}
```

<details><summary>看結果</summary>

```text
foo
```

</details>

換成 Rust，一樣的意思：

```rust
fn main() {
    let name: String = "foo";
    println!("{name}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20name%3A%20String%20%3D%20%22foo%22%3B%0A%20%20%20%20println%21%28%22%7Bname%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

- A：會過
- B：不會過

<details><summary>看結果</summary>

```text
error[E0308]: mismatched types
 --> src/main.rs:2:24
  |
2 |     let name: String = "foo";
  |               ------   ^^^^^ expected `String`, found `&str`
  |               |
  |               expected due to this
  |
help: try using a conversion method
  |
2 |     let name: String = "foo".to_string();
  |                             ++++++++++++

For more information about this error, try `rustc --explain E0308`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

## 2. 主人是誰

`&str` 前面的 `&`，就是借。你寫在程式裡的 `"foo"`，編譯的時候就直接放進執行檔了，所以是跟執行檔借的。

| | 字放在哪裡 | 可以改嗎 | 誰負責收 |
|---|---|---|---|
| `&str`，例如 `"foo"` | 執行檔裡 | 只能看 | 不用你收 |
| `String` | 自己去要的記憶體 | 可以改，可以加長 | 主人走的時候自動收 |

## 3. 不分會怎樣

Java 不用分，因為 Java 的字串本來就不能改，又有人幫你收。

C 的字串可以改。`a` 是自己有一份，`b` 是去看執行檔裡那一份。兩個都拿去改：

```c
#include <stdio.h>

void upper(char *s) { s[0] = 'F'; }

int main(void) {
    char a[] = "foo";
    char *b = "foo";
    upper(a);
    printf("%s\n", a);
    fflush(stdout);
    upper(b);
    printf("%s\n", b);
}
```

**[▶ 在 Compiler Explorer 執行](https://godbolt.org/clientstate/eyJzZXNzaW9ucyI6IFt7ImlkIjogMSwgImxhbmd1YWdlIjogImMiLCAic291cmNlIjogIiNpbmNsdWRlIDxzdGRpby5oPlxuXG52b2lkIHVwcGVyKGNoYXIgKnMpIHsgc1swXSA9ICdGJzsgfVxuXG5pbnQgbWFpbih2b2lkKSB7XG4gICAgY2hhciBhW10gPSBcImZvb1wiO1xuICAgIGNoYXIgKmIgPSBcImZvb1wiO1xuICAgIHVwcGVyKGEpO1xuICAgIHByaW50ZihcIiVzXFxuXCIsIGEpO1xuICAgIGZmbHVzaChzdGRvdXQpO1xuICAgIHVwcGVyKGIpO1xuICAgIHByaW50ZihcIiVzXFxuXCIsIGIpO1xufVxuIiwgImNvbXBpbGVycyI6IFtdLCAiZXhlY3V0b3JzIjogW3siYXJndW1lbnRzIjogIiIsICJzdGRpbiI6ICIiLCAiY29tcGlsZXIiOiB7ImlkIjogImNnMTMyIiwgImxpYnMiOiBbXSwgIm9wdGlvbnMiOiAiLVdhbGwgLVdleHRyYSJ9fV19XX0%3D)**（打開就會自動跑；第一次會跳出隱私權說明，關掉就看得到結果）

- A：印出兩個 `Foo`
- B：編譯就擋下來
- C：第二個當掉

<details><summary>看結果</summary>

```text
Foo

Program terminated with signal SIGSEGV (11)
```

</details>

兩個傳進來都是 `char *`，`upper` 看不出來是哪一種。Rust 把它分成兩個型別，拿錯了，編譯就不讓你過。

## 4. 那要怎麼寫

編譯器有教，後面加一個 `to_string`，照著 `foo` 自己做一份：

```rust
fn main() {
    let name: String = "foo".to_string();
    println!("{name}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20name%3A%20String%20%3D%20%22foo%22.to_string%28%29%3B%0A%20%20%20%20println%21%28%22%7Bname%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
foo
```

</details>

`String::from` 是一樣的意思。做出來是自己的，可以加長：

```rust
fn main() {
    let mut name = String::from("foo");
    name.push_str("bar");
    println!("{name}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20name%20%3D%20String%3A%3Afrom%28%22foo%22%29%3B%0A%20%20%20%20name.push_str%28%22bar%22%29%3B%0A%20%20%20%20println%21%28%22%7Bname%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
foobar
```

</details>

函式只是要看，就寫 `&str`。執行檔裡的和自己的，都可以借它看：

```rust
fn show(s: &str) {
    println!("{s}");
}

fn main() {
    let name = String::from("bar");
    show("foo");
    show(&name);
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20show%28s%3A%20%26str%29%20%7B%0A%20%20%20%20println%21%28%22%7Bs%7D%22%29%3B%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20name%20%3D%20String%3A%3Afrom%28%22bar%22%29%3B%0A%20%20%20%20show%28%22foo%22%29%3B%0A%20%20%20%20show%28%26name%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
foo
bar
```

</details>

## 5. 最後一題

一個函式，在裡面做一個 `String`。外面只是要看，那就用借的回傳。會不會過？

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

提示：這個 `String` 的主人是 `s`。函式跑完了，`s` 還在嗎？為什麼，下一集講。

---

## 常見問題

### 函式的參數寫 `&String` 不行嗎？

`"foo"` 就傳不進去了。寫 `&str`，兩種都收。

```rust
fn show(s: &String) {
    println!("{s}");
}

fn main() {
    show("foo");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20show%28s%3A%20%26String%29%20%7B%0A%20%20%20%20println%21%28%22%7Bs%7D%22%29%3B%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20show%28%22foo%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0308]: mismatched types
 --> src/main.rs:6:10
  |
6 |     show("foo");
  |     ---- ^^^^^ expected `&String`, found `&str`
  |     |
  |     arguments to this function are incorrect
  |
  = note: expected reference `&String`
             found reference `&'static str`
note: function defined here
 --> src/main.rs:1:4
  |
1 | fn show(s: &String) {
  |    ^^^^ ----------

For more information about this error, try `rustc --explain E0308`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

### 不寫型別，讓編譯器自己認呢？

會過，它認出來的是 `&str`，不是 `String`。這支印出來的 `str`，是 `name` 借的那個東西的型別：

```rust
fn main() {
    let name = "foo";
    println!("{}", std::any::type_name_of_val(name));
    println!("{name}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20name%20%3D%20%22foo%22%3B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20std%3A%3Aany%3A%3Atype_name_of_val%28name%29%29%3B%0A%20%20%20%20println%21%28%22%7Bname%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
str
foo
```

</details>

### 加一個 `mut`，`"foo"` 就可以加長了吧？

不行。`mut` 只是讓 `name` 可以改去借別的字串，借來的字還是只能看。

```rust
fn main() {
    let mut name = "foo";
    name.push_str("bar");
    println!("{name}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20name%20%3D%20%22foo%22%3B%0A%20%20%20%20name.push_str%28%22bar%22%29%3B%0A%20%20%20%20println%21%28%22%7Bname%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0599]: no method named `push_str` found for reference `&str` in the current scope
 --> src/main.rs:3:10
  |
3 |     name.push_str("bar");
  |          ^^^^^^^^ method not found in `&str`

For more information about this error, try `rustc --explain E0599`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

### 第 3 段那支 C，換成 Rust 會怎樣？

自己有一份的那次沒事，只有第 9 行，拿執行檔裡那一份去改的被擋下來：

```rust
fn upper(s: &mut String) {
    s.replace_range(0..1, "F");
}

fn main() {
    let mut a = String::from("foo");
    upper(&mut a);
    println!("{a}");
    upper("foo");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20upper%28s%3A%20%26mut%20String%29%20%7B%0A%20%20%20%20s.replace_range%280..1%2C%20%22F%22%29%3B%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20a%20%3D%20String%3A%3Afrom%28%22foo%22%29%3B%0A%20%20%20%20upper%28%26mut%20a%29%3B%0A%20%20%20%20println%21%28%22%7Ba%7D%22%29%3B%0A%20%20%20%20upper%28%22foo%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0308]: mismatched types
 --> src/main.rs:9:11
  |
9 |     upper("foo");
  |     ----- ^^^^^ types differ in mutability
  |     |
  |     arguments to this function are incorrect
  |
  = note: expected mutable reference `&mut String`
                     found reference `&'static str`
note: function defined here
 --> src/main.rs:1:4
  |
1 | fn upper(s: &mut String) {
  |    ^^^^^ --------------

For more information about this error, try `rustc --explain E0308`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

### 怎麼知道 `"foo"` 真的在執行檔裡？

Linux 可以查每一塊記憶體是從哪個檔案來的。`r--p` 是只能讀，`true` 是說它來自這支程式的執行檔：

```rust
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
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20name%20%3D%20%22lang4devs-foo%22%3B%0A%20%20%20%20let%20at%20%3D%20name.as_ptr%28%29%20as%20usize%3B%0A%20%20%20%20%2F%2F%20Linux%20%E6%9C%83%E5%88%97%E5%87%BA%E9%80%99%E6%94%AF%E7%A8%8B%E5%BC%8F%E7%9A%84%E6%AF%8F%E4%B8%80%E5%A1%8A%E8%A8%98%E6%86%B6%E9%AB%94%E6%98%AF%E5%BE%9E%E5%93%AA%E5%80%8B%E6%AA%94%E6%A1%88%E4%BE%86%E7%9A%84%E3%80%81%E8%83%BD%E4%B8%8D%E8%83%BD%E6%94%B9%0A%20%20%20%20for%20line%20in%20std%3A%3Afs%3A%3Aread_to_string%28%22%2Fproc%2Fself%2Fmaps%22%29.unwrap%28%29.lines%28%29%20%7B%0A%20%20%20%20%20%20%20%20let%20mut%20parts%20%3D%20line.split_whitespace%28%29%3B%0A%20%20%20%20%20%20%20%20let%20%28from%2C%20to%29%20%3D%20parts.next%28%29.unwrap%28%29.split_once%28%27-%27%29.unwrap%28%29%3B%0A%20%20%20%20%20%20%20%20let%20from%20%3D%20usize%3A%3Afrom_str_radix%28from%2C%2016%29.unwrap%28%29%3B%0A%20%20%20%20%20%20%20%20let%20to%20%3D%20usize%3A%3Afrom_str_radix%28to%2C%2016%29.unwrap%28%29%3B%0A%20%20%20%20%20%20%20%20if%20%28from..to%29.contains%28%26at%29%20%7B%0A%20%20%20%20%20%20%20%20%20%20%20%20let%20mode%20%3D%20parts.next%28%29.unwrap%28%29%3B%0A%20%20%20%20%20%20%20%20%20%20%20%20let%20file%20%3D%20parts.last%28%29.unwrap%28%29%3B%0A%20%20%20%20%20%20%20%20%20%20%20%20let%20exe%20%3D%20std%3A%3Aenv%3A%3Acurrent_exe%28%29.unwrap%28%29%3B%0A%20%20%20%20%20%20%20%20%20%20%20%20println%21%28%22%7Bmode%7D%20%7B%7D%22%2C%20exe.to_str%28%29%20%3D%3D%20Some%28file%29%29%3B%0A%20%20%20%20%20%20%20%20%7D%0A%20%20%20%20%7D%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
r--p true
```

</details>

### `&str` 裡面有什麼？

只有兩樣：字放在哪裡，有多長，各 8 個 byte。`String` 還要多記一個「要了多大的空間」。`&String` 只有一個位置。

```rust
fn main() {
    println!("{}", size_of::<&str>());
    println!("{}", size_of::<String>());
    println!("{}", size_of::<&String>());
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20size_of%3A%3A%3C%26str%3E%28%29%29%3B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20size_of%3A%3A%3CString%3E%28%29%29%3B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20size_of%3A%3A%3C%26String%3E%28%29%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
16
24
8
```

</details>

### 從 `String` 切一段出來，也是 `&str` 嗎？

對，而且沒有複製。第二行的 `true`，是說兩個指著同一個位置。

```rust
fn main() {
    let name = String::from("hello world");
    let part: &str = &name[0..5];
    println!("{part}");
    println!("{}", name.as_ptr() == part.as_ptr());
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20name%20%3D%20String%3A%3Afrom%28%22hello%20world%22%29%3B%0A%20%20%20%20let%20part%3A%20%26str%20%3D%20%26name%5B0..5%5D%3B%0A%20%20%20%20println%21%28%22%7Bpart%7D%22%29%3B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20name.as_ptr%28%29%20%3D%3D%20part.as_ptr%28%29%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
hello
true
```

</details>

### C 加上 `const`，不就會警告了嗎？

會，但是要你自己記得加：

```c
#include <stdio.h>

void upper(char *s) { s[0] = 'F'; }

int main(void) {
    const char *b = "foo";
    upper(b);
    printf("%s\n", b);
}
```

**[▶ 在 Compiler Explorer 執行](https://godbolt.org/clientstate/eyJzZXNzaW9ucyI6IFt7ImlkIjogMSwgImxhbmd1YWdlIjogImMiLCAic291cmNlIjogIiNpbmNsdWRlIDxzdGRpby5oPlxuXG52b2lkIHVwcGVyKGNoYXIgKnMpIHsgc1swXSA9ICdGJzsgfVxuXG5pbnQgbWFpbih2b2lkKSB7XG4gICAgY29uc3QgY2hhciAqYiA9IFwiZm9vXCI7XG4gICAgdXBwZXIoYik7XG4gICAgcHJpbnRmKFwiJXNcXG5cIiwgYik7XG59XG4iLCAiY29tcGlsZXJzIjogW10sICJleGVjdXRvcnMiOiBbeyJhcmd1bWVudHMiOiAiIiwgInN0ZGluIjogIiIsICJjb21waWxlciI6IHsiaWQiOiAiY2cxMzIiLCAibGlicyI6IFtdLCAib3B0aW9ucyI6ICItV2FsbCAtV2V4dHJhIn19XX1dfQ%3D%3D)**（打開就會自動跑；第一次會跳出隱私權說明，關掉就看得到結果）

<details><summary>看結果</summary>

```text
<source>: In function 'main':
<source>:7:11: warning: passing argument 1 of 'upper' discards 'const' qualifier from pointer target type [-Wdiscarded-qualifiers]
    7 |     upper(b);
      |           ^
<source>:3:18: note: expected 'char *' but argument is of type 'const char *'
    3 | void upper(char *s) { s[0] = 'F'; }
      |            ~~~~~~^
Program terminated with signal SIGSEGV (11)
```

</details>

不加 `const`，另外開 `-Wwrite-strings` 也會警告，只是 `-Wall -Wextra` 沒有包含它。

### 第 3 段那支 C，一定會當掉嗎？

不一定。我們用 clang 17 測，不開最佳化會當掉；開 `-O2` 不會當掉，可是也沒改到，第二行印出來還是 `foo`。兩種都沒有警告。

### Java 的字串，真的是大家看同一份嗎？

寫在程式裡的 `"foo"` 是。自己 `new` 出來的，就是另外一份：

```java
class Main {
    public static void main(String[] args) {
        String a = "foo";
        String b = "foo";
        String c = new String("foo");
        System.out.println(a == b);
        System.out.println(a == c);
        System.out.println(a.equals(c));
    }
}
```

<details><summary>看結果</summary>

```text
true
false
true
```

</details>
