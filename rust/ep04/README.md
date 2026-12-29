# 第 4 集：`fibo(13)`，同一份程式兩種結局

影片裡的程式都在這裡，可以自己改、自己跑。結果預設收起來，**先猜再打開**。

下面的結果是 2026-12-28 用 Rust 1.101.0（edition 2024）、Python 3.14、Java 22 和 gcc 13.2（`-Wall -Wextra`）實際跑出來的。Rust Playground 會一直更新到最新的 stable，日後錯誤訊息的字句可能略有不同。

每支 Rust 可以用兩種模式跑：平常開發的 debug（`cargo run`），和上線用的 release（`cargo run --release`）。在 Playground 是左上角的 DEBUG / RELEASE。

## 1. 先猜

費氏數列第 13 個，Python 算是 233：

```python
def fibo(n):
    if n < 2: return n
    return fibo(n - 1) + fibo(n - 2)

print(fibo(13))
```

一樣的寫法，換成 Rust：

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

<details><summary>看結果</summary>

```text
thread 'main' (14) panicked at src/main.rs:3:5:
attempt to add with overflow
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

</details>

同一支程式，一個字都沒改，換成 release：

**[▶ 用 release 模式執行](https://play.rust-lang.org/?version=stable&mode=release&edition=2024&code=fn%20fibo%28n%3A%20i8%29%20-%3E%20i8%20%7B%0A%20%20%20%20if%20n%20%3C%202%20%7B%20return%20n%3B%20%7D%0A%20%20%20%20fibo%28n%20-%201%29%20%2B%20fibo%28n%20-%202%29%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20fibo%2813%29%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
-23
```

</details>

## 2. -23 怎麼來的

`i8` 只有 8 個 bit，最大到 127。55 加 89 是 144，放不下，就從另一頭繞回來。

```rust
fn fibo(n: i8) -> i8 {
    if n < 2 { return n; }
    fibo(n - 1) + fibo(n - 2)
}

fn main() {
    for n in 10..=14 {
        println!("fibo({n}) = {}", fibo(n));
    }
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20fibo%28n%3A%20i8%29%20-%3E%20i8%20%7B%0A%20%20%20%20if%20n%20%3C%202%20%7B%20return%20n%3B%20%7D%0A%20%20%20%20fibo%28n%20-%201%29%20%2B%20fibo%28n%20-%202%29%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20for%20n%20in%2010..%3D14%20%7B%0A%20%20%20%20%20%20%20%20println%21%28%22fibo%28%7Bn%7D%29%20%3D%20%7B%7D%22%2C%20fibo%28n%29%29%3B%0A%20%20%20%20%7D%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
fibo(10) = 55
fibo(11) = 89

thread 'main' (13) panicked at src/main.rs:3:5:
attempt to add with overflow
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

</details>

release 會一路算下去。第 14 個的正確答案是 377，你看得出它印的是錯的嗎？

**[▶ 用 release 模式執行](https://play.rust-lang.org/?version=stable&mode=release&edition=2024&code=fn%20fibo%28n%3A%20i8%29%20-%3E%20i8%20%7B%0A%20%20%20%20if%20n%20%3C%202%20%7B%20return%20n%3B%20%7D%0A%20%20%20%20fibo%28n%20-%201%29%20%2B%20fibo%28n%20-%202%29%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20for%20n%20in%2010..%3D14%20%7B%0A%20%20%20%20%20%20%20%20println%21%28%22fibo%28%7Bn%7D%29%20%3D%20%7B%7D%22%2C%20fibo%28n%29%29%3B%0A%20%20%20%20%7D%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
fibo(10) = 55
fibo(11) = 89
fibo(12) = -112
fibo(13) = -23
fibo(14) = 121
```

</details>

C 也是繞回來，而且沒有警告：

```c
#include <stdint.h>
#include <stdio.h>

int8_t fibo(int8_t n) {
    if (n < 2) return n;
    return fibo(n - 1) + fibo(n - 2);
}

int main(void) {
    printf("%d\n", fibo(13));
}
```

**[▶ 在 Compiler Explorer 執行](https://godbolt.org/clientstate/eyJzZXNzaW9ucyI6IFt7ImlkIjogMSwgImxhbmd1YWdlIjogImMiLCAic291cmNlIjogIiNpbmNsdWRlIDxzdGRpbnQuaD5cbiNpbmNsdWRlIDxzdGRpby5oPlxuXG5pbnQ4X3QgZmlibyhpbnQ4X3Qgbikge1xuICAgIGlmIChuIDwgMikgcmV0dXJuIG47XG4gICAgcmV0dXJuIGZpYm8obiAtIDEpICsgZmlibyhuIC0gMik7XG59XG5cbmludCBtYWluKHZvaWQpIHtcbiAgICBwcmludGYoXCIlZFxcblwiLCBmaWJvKDEzKSk7XG59XG4iLCAiY29tcGlsZXJzIjogW10sICJleGVjdXRvcnMiOiBbeyJhcmd1bWVudHMiOiAiIiwgInN0ZGluIjogIiIsICJjb21waWxlciI6IHsiaWQiOiAiY2cxMzIiLCAibGlicyI6IFtdLCAib3B0aW9ucyI6ICItV2FsbCAtV2V4dHJhIn19XX1dfQ%3D%3D)**（打開就會自動跑；第一次會跳出隱私權說明，關掉就看得到結果）

<details><summary>看結果</summary>

```text
-23
```

</details>

## 3. 會痛的例子

有 100 塊，買 150 塊的東西。

```rust
fn buy(money: u32, price: u32) -> u32 {
    money - price
}

fn main() {
    let left = buy(100, 150);
    println!("剩下 {left} 元");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20buy%28money%3A%20u32%2C%20price%3A%20u32%29%20-%3E%20u32%20%7B%0A%20%20%20%20money%20-%20price%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20left%20%3D%20buy%28100%2C%20150%29%3B%0A%20%20%20%20println%21%28%22%E5%89%A9%E4%B8%8B%20%7Bleft%7D%20%E5%85%83%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
thread 'main' (13) panicked at src/main.rs:2:5:
attempt to subtract with overflow
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

</details>

上線以後，會剩下多少？

**[▶ 用 release 模式執行](https://play.rust-lang.org/?version=stable&mode=release&edition=2024&code=fn%20buy%28money%3A%20u32%2C%20price%3A%20u32%29%20-%3E%20u32%20%7B%0A%20%20%20%20money%20-%20price%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20left%20%3D%20buy%28100%2C%20150%29%3B%0A%20%20%20%20println%21%28%22%E5%89%A9%E4%B8%8B%20%7Bleft%7D%20%E5%85%83%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
剩下 4294967246 元
```

</details>

## 4. 怎麼辦

換大一點的 `i32`，兩種模式都是 233：

```rust
fn fibo(n: i32) -> i32 {
    if n < 2 { return n; }
    fibo(n - 1) + fibo(n - 2)
}

fn main() {
    println!("{}", fibo(13));
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20fibo%28n%3A%20i32%29%20-%3E%20i32%20%7B%0A%20%20%20%20if%20n%20%3C%202%20%7B%20return%20n%3B%20%7D%0A%20%20%20%20fibo%28n%20-%201%29%20%2B%20fibo%28n%20-%202%29%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20fibo%2813%29%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
233
```

</details>

會不夠扣的，用 `checked_sub` 自己寫清楚。兩種模式結果一樣：

```rust
fn main() {
    let money: u32 = 100;
    let price: u32 = 150;

    match money.checked_sub(price) {
        Some(left) => println!("剩下 {left} 元"),
        None => println!("錢不夠"),
    }
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20money%3A%20u32%20%3D%20100%3B%0A%20%20%20%20let%20price%3A%20u32%20%3D%20150%3B%0A%0A%20%20%20%20match%20money.checked_sub%28price%29%20%7B%0A%20%20%20%20%20%20%20%20Some%28left%29%20%3D%3E%20println%21%28%22%E5%89%A9%E4%B8%8B%20%7Bleft%7D%20%E5%85%83%22%29%2C%0A%20%20%20%20%20%20%20%20None%20%3D%3E%20println%21%28%22%E9%8C%A2%E4%B8%8D%E5%A4%A0%22%29%2C%0A%20%20%20%20%7D%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
錢不夠
```

</details>

想要上線也當掉給你看，在 `Cargo.toml` 加這兩行。代價是可能會慢一點。

```toml
[profile.release]
overflow-checks = true
```

## 5. 最後一題

先借第一個來看，後面再加一個 4，最後把第一個印出來。Python 印出 1，沒事：

```python
v = [1, 2, 3]
first = v[0]
v.append(4)
print(first)
```

換成 Rust，會過嗎？

```rust
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    v.push(4);
    println!("{first}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20v%20%3D%20vec%21%5B1%2C%202%2C%203%5D%3B%0A%20%20%20%20let%20first%20%3D%20%26v%5B0%5D%3B%0A%20%20%20%20v.push%284%29%3B%0A%20%20%20%20println%21%28%22%7Bfirst%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

提示：`[1, 2, 3]` 是放在一段連續的記憶體嗎？再多加一個，會出什麼事？為什麼，下一集講。

---

## 常見問題

### release 都不檢查，那陣列超出範圍呢？

還是會檢查，照樣當掉。預設不檢查的是整數溢位。

```rust
fn get(v: &[i32], i: usize) -> i32 {
    v[i]
}

fn main() {
    println!("{}", get(&[1, 2, 3], 5));
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20get%28v%3A%20%26%5Bi32%5D%2C%20i%3A%20usize%29%20-%3E%20i32%20%7B%0A%20%20%20%20v%5Bi%5D%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20get%28%26%5B1%2C%202%2C%203%5D%2C%205%29%29%3B%0A%7D%0A)**（打開後按 RUN）

**[▶ 用 release 模式執行](https://play.rust-lang.org/?version=stable&mode=release&edition=2024&code=fn%20get%28v%3A%20%26%5Bi32%5D%2C%20i%3A%20usize%29%20-%3E%20i32%20%7B%0A%20%20%20%20v%5Bi%5D%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20get%28%26%5B1%2C%202%2C%203%5D%2C%205%29%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
thread 'main' (14) panicked at src/main.rs:2:5:
index out of bounds: the len is 3 but the index is 5
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

</details>

除以零也一樣，release 照樣當掉：

```rust
fn div(a: i32, b: i32) -> i32 {
    a / b
}

fn main() {
    println!("{}", div(1, 0));
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20div%28a%3A%20i32%2C%20b%3A%20i32%29%20-%3E%20i32%20%7B%0A%20%20%20%20a%20%2F%20b%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20div%281%2C%200%29%29%3B%0A%7D%0A)**（打開後按 RUN）

**[▶ 用 release 模式執行](https://play.rust-lang.org/?version=stable&mode=release&edition=2024&code=fn%20div%28a%3A%20i32%2C%20b%3A%20i32%29%20-%3E%20i32%20%7B%0A%20%20%20%20a%20%2F%20b%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20div%281%2C%200%29%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
thread 'main' (13) panicked at src/main.rs:2:5:
attempt to divide by zero
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

</details>

### 編譯的時候不能就抓出來嗎？

寫死的數字可以，它一看就知道會爆，release 也編不過。執行時才算出來的就不行。

```rust
fn main() {
    let x: i8 = 127 + 1;
    println!("{x}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20x%3A%20i8%20%3D%20127%20%2B%201%3B%0A%20%20%20%20println%21%28%22%7Bx%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error: this arithmetic operation will overflow
 --> src/main.rs:2:17
  |
2 |     let x: i8 = 127 + 1;
  |                 ^^^^^^^ attempt to compute `i8::MAX + 1_i8`, which would overflow
  |
  = note: `#[deny(arithmetic_overflow)]` on by default

error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

### 除了 `checked_sub`，還有別的寫法嗎？

有，看你想要爆了怎麼辦：`checked` 給你 `None`、`wrapping` 繞回去、`saturating` 停在最大值、`overflowing` 繞回去，另外告訴你有沒有爆。

```rust
fn main() {
    let a: i8 = 89;
    let b: i8 = 55;
    println!("{:?}", a.checked_add(b));
    println!("{}", a.wrapping_add(b));
    println!("{}", a.saturating_add(b));
    println!("{:?}", a.overflowing_add(b));
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20a%3A%20i8%20%3D%2089%3B%0A%20%20%20%20let%20b%3A%20i8%20%3D%2055%3B%0A%20%20%20%20println%21%28%22%7B%3A%3F%7D%22%2C%20a.checked_add%28b%29%29%3B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20a.wrapping_add%28b%29%29%3B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20a.saturating_add%28b%29%29%3B%0A%20%20%20%20println%21%28%22%7B%3A%3F%7D%22%2C%20a.overflowing_add%28b%29%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
None
-112
127
(-112, true)
```

</details>

### 用 `as` 轉型呢？

`as` 放不下就直接切掉，兩種模式都不會當掉。要檢查就用 `try_from`。

```rust
fn main() {
    let big: i32 = 144;
    println!("{}", big as i8);
    println!("{:?}", i8::try_from(big));
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20big%3A%20i32%20%3D%20144%3B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20big%20as%20i8%29%3B%0A%20%20%20%20println%21%28%22%7B%3A%3F%7D%22%2C%20i8%3A%3Atry_from%28big%29%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
-112
Err(TryFromIntError(PosOverflow))
```

</details>

### Java 呢？

也是繞回去，不會講。

```java
class Main {
    static byte fibo(byte n) {
        if (n < 2) return n;
        return (byte) (fibo((byte) (n - 1)) + fibo((byte) (n - 2)));
    }

    public static void main(String[] args) {
        System.out.println(fibo((byte) 13));
        System.out.println(Integer.MAX_VALUE + 1);
    }
}
```

<details><summary>看結果</summary>

```text
-23
-2147483648
```

</details>
