# 第 5 集：`&mut` 的重點不是能改，是獨佔

影片裡的程式都在這裡，可以自己改、自己跑。結果預設收起來，**先猜再打開**。

下面的結果是 2026-12-28 用 Rust 1.101.0（edition 2024）、Python 3.14 和 gcc 13.2（`-Wall -Wextra`）實際跑出來的。Rust Playground 會一直更新到最新的 stable，日後錯誤訊息的字句可能略有不同。

## 1. 先猜

先借第一個來看，後面加一個 4，最後把第一個印出來。Python 這樣寫，印出 1：

```python
v = [1, 2, 3]
first = v[0]
v.append(4)
print(first)
```

換成 Rust：

```rust
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    v.push(4);
    println!("{first}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20v%20%3D%20vec%21%5B1%2C%202%2C%203%5D%3B%0A%20%20%20%20let%20first%20%3D%20%26v%5B0%5D%3B%0A%20%20%20%20v.push%284%29%3B%0A%20%20%20%20println%21%28%22%7Bfirst%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

- A：會過
- B：不會過

<details><summary>看結果</summary>

```text
error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
 --> src/main.rs:4:5
  |
3 |     let first = &v[0];
  |                  - immutable borrow occurs here
4 |     v.push(4);
  |     ^^^^^^^^^ mutable borrow occurs here
5 |     println!("{first}");
  |                ----- immutable borrow later used here

For more information about this error, try `rustc --explain E0502`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

## 2. 放你過會怎樣

C++ 會放你過，警告也沒有。它印出來的數字，每次跑都可能不一樣：

```cpp
#include <cstdio>
#include <vector>

int main() {
    std::vector<int> v = {1, 2, 3};
    int *first = &v[0];
    v.push_back(4);
    printf("%d\n", *first);
}
```

**[▶ 在 Compiler Explorer 執行](https://godbolt.org/clientstate/eyJzZXNzaW9ucyI6IFt7ImlkIjogMSwgImxhbmd1YWdlIjogImMrKyIsICJzb3VyY2UiOiAiI2luY2x1ZGUgPGNzdGRpbz5cbiNpbmNsdWRlIDx2ZWN0b3I%2BXG5cbmludCBtYWluKCkge1xuICAgIHN0ZDo6dmVjdG9yPGludD4gdiA9IHsxLCAyLCAzfTtcbiAgICBpbnQgKmZpcnN0ID0gJnZbMF07XG4gICAgdi5wdXNoX2JhY2soNCk7XG4gICAgcHJpbnRmKFwiJWRcXG5cIiwgKmZpcnN0KTtcbn1cbiIsICJjb21waWxlcnMiOiBbXSwgImV4ZWN1dG9ycyI6IFt7ImFyZ3VtZW50cyI6ICIiLCAic3RkaW4iOiAiIiwgImNvbXBpbGVyIjogeyJpZCI6ICJnMTMyIiwgImxpYnMiOiBbXSwgIm9wdGlvbnMiOiAiLVdhbGwgLVdleHRyYSJ9fV19XX0%3D)**（打開就會自動跑；第一次會跳出隱私權說明，關掉就看得到結果）

<details><summary>看結果</summary>

```text
203405
```

</details>

三格都滿了，要再加一個 4，只好換一塊大的，全部搬過去。`first` 還指著舊的那塊。

## 3. `&mut`：借來改

```rust
fn main() {
    let mut a = vec![1, 2, 3];
    let b = &mut a;
    b.push(4);
    println!("{a:?}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20a%20%3D%20vec%21%5B1%2C%202%2C%203%5D%3B%0A%20%20%20%20let%20b%20%3D%20%26mut%20a%3B%0A%20%20%20%20b.push%284%29%3B%0A%20%20%20%20println%21%28%22%7Ba%3A%3F%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
[1, 2, 3, 4]
```

</details>

`push` 要改東西，所以背後用的就是 `&mut`。這兩種寫法一樣：

```rust
fn main() {
    let mut v = vec![1, 2, 3];
    v.push(4);
    Vec::push(&mut v, 5);
    println!("{v:?}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20v%20%3D%20vec%21%5B1%2C%202%2C%203%5D%3B%0A%20%20%20%20v.push%284%29%3B%0A%20%20%20%20Vec%3A%3Apush%28%26mut%20v%2C%205%29%3B%0A%20%20%20%20println%21%28%22%7Bv%3A%3F%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
[1, 2, 3, 4, 5]
```

</details>

## 4. 連主人都不行

`n` 借給 `c` 去改，`c` 還沒改，主人自己先印出來看一下：

```rust
fn main() {
    let mut n = 3;
    let c = &mut n;
    println!("{n}");
    *c = 4;
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20n%20%3D%203%3B%0A%20%20%20%20let%20c%20%3D%20%26mut%20n%3B%0A%20%20%20%20println%21%28%22%7Bn%7D%22%29%3B%0A%20%20%20%20%2Ac%20%3D%204%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0502]: cannot borrow `n` as immutable because it is also borrowed as mutable
 --> src/main.rs:4:16
  |
3 |     let c = &mut n;
  |             ------ mutable borrow occurs here
4 |     println!("{n}");
  |                ^ immutable borrow occurs here
5 |     *c = 4;
  |     ------ mutable borrow later used here

For more information about this error, try `rustc --explain E0502`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

最後兩行對調，先改再看：

```rust
fn main() {
    let mut n = 3;
    let c = &mut n;
    *c = 4;
    println!("{n}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20n%20%3D%203%3B%0A%20%20%20%20let%20c%20%3D%20%26mut%20n%3B%0A%20%20%20%20%2Ac%20%3D%204%3B%0A%20%20%20%20println%21%28%22%7Bn%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
4
```

</details>

最後一次用完，就還了，不用等到大括號結束。

## 5. 一開始那題怎麼改

先印，再加：

```rust
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    println!("{first}");
    v.push(4);
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20v%20%3D%20vec%21%5B1%2C%202%2C%203%5D%3B%0A%20%20%20%20let%20first%20%3D%20%26v%5B0%5D%3B%0A%20%20%20%20println%21%28%22%7Bfirst%7D%22%29%3B%0A%20%20%20%20v.push%284%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
1
```

</details>

一定要加完才印，就不要借，直接複製一份：

```rust
fn main() {
    let mut v = vec![1, 2, 3];
    let first = v[0];
    v.push(4);
    println!("{first}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20v%20%3D%20vec%21%5B1%2C%202%2C%203%5D%3B%0A%20%20%20%20let%20first%20%3D%20v%5B0%5D%3B%0A%20%20%20%20v.push%284%29%3B%0A%20%20%20%20println%21%28%22%7Bfirst%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
1
```

</details>

## 6. 最後一題

從頭跑一圈，看到 2 就刪掉。會印出什麼？

```python
a = [1, 2, 2, 3]

for x in a:
    if x == 2:
        a.remove(x)

print(a)
```

提示：這是不是同一個變數，一邊看，一邊改的感覺？為什麼，下一集講。

---

## 常見問題

### 每次 `push` 都會搬家嗎？

不一定。還有空位就不用搬；就算滿了，後面剛好有空間，也可能原地變大。下面這次，3 個的沒搬，1000 個的搬了。換一台機器可能不一樣：

```rust
fn moved(size: usize) -> bool {
    let mut v = vec![1; size]; // 剛好裝滿，再加一個就要換大的
    let _other = vec![9; size]; // 後面有別人佔著
    let before = v.as_ptr();
    v.push(4);
    before != v.as_ptr()
}

fn main() {
    println!("3 個，搬家了嗎：{}", moved(3));
    println!("1000 個，搬家了嗎：{}", moved(1000));
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20moved%28size%3A%20usize%29%20-%3E%20bool%20%7B%0A%20%20%20%20let%20mut%20v%20%3D%20vec%21%5B1%3B%20size%5D%3B%20%2F%2F%20%E5%89%9B%E5%A5%BD%E8%A3%9D%E6%BB%BF%EF%BC%8C%E5%86%8D%E5%8A%A0%E4%B8%80%E5%80%8B%E5%B0%B1%E8%A6%81%E6%8F%9B%E5%A4%A7%E7%9A%84%0A%20%20%20%20let%20_other%20%3D%20vec%21%5B9%3B%20size%5D%3B%20%2F%2F%20%E5%BE%8C%E9%9D%A2%E6%9C%89%E5%88%A5%E4%BA%BA%E4%BD%94%E8%91%97%0A%20%20%20%20let%20before%20%3D%20v.as_ptr%28%29%3B%0A%20%20%20%20v.push%284%29%3B%0A%20%20%20%20before%20%21%3D%20v.as_ptr%28%29%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20println%21%28%223%20%E5%80%8B%EF%BC%8C%E6%90%AC%E5%AE%B6%E4%BA%86%E5%97%8E%EF%BC%9A%7B%7D%22%2C%20moved%283%29%29%3B%0A%20%20%20%20println%21%28%221000%20%E5%80%8B%EF%BC%8C%E6%90%AC%E5%AE%B6%E4%BA%86%E5%97%8E%EF%BC%9A%7B%7D%22%2C%20moved%281000%29%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
3 個，搬家了嗎：false
1000 個，搬家了嗎：true
```

</details>

### 我先留好空位，保證不搬，就會過了吧？

還是不會過。它只看借的規則，不看裡面有沒有空位。

```rust
fn main() {
    let mut v = Vec::with_capacity(10);
    v.push(1);
    let first = &v[0];
    v.push(2);
    println!("{first}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20v%20%3D%20Vec%3A%3Awith_capacity%2810%29%3B%0A%20%20%20%20v.push%281%29%3B%0A%20%20%20%20let%20first%20%3D%20%26v%5B0%5D%3B%0A%20%20%20%20v.push%282%29%3B%0A%20%20%20%20println%21%28%22%7Bfirst%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
 --> src/main.rs:5:5
  |
4 |     let first = &v[0];
  |                  - immutable borrow occurs here
5 |     v.push(2);
  |     ^^^^^^^^^ mutable borrow occurs here
6 |     println!("{first}");
  |                ----- immutable borrow later used here

For more information about this error, try `rustc --explain E0502`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

### 可以同時借給兩個人看嗎？

可以，都只是看，幾個人都行。

```rust
fn main() {
    let n = 3;
    let a = &n;
    let b = &n;
    println!("{a} {b} {n}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20n%20%3D%203%3B%0A%20%20%20%20let%20a%20%3D%20%26n%3B%0A%20%20%20%20let%20b%20%3D%20%26n%3B%0A%20%20%20%20println%21%28%22%7Ba%7D%20%7Bb%7D%20%7Bn%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
3 3 3
```

</details>

### 借給兩個人改呢？

不行。

```rust
fn main() {
    let mut n = 3;
    let c = &mut n;
    let d = &mut n;
    *c = 4;
    *d = 5;
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20n%20%3D%203%3B%0A%20%20%20%20let%20c%20%3D%20%26mut%20n%3B%0A%20%20%20%20let%20d%20%3D%20%26mut%20n%3B%0A%20%20%20%20%2Ac%20%3D%204%3B%0A%20%20%20%20%2Ad%20%3D%205%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0499]: cannot borrow `n` as mutable more than once at a time
 --> src/main.rs:4:13
  |
3 |     let c = &mut n;
  |             ------ first mutable borrow occurs here
4 |     let d = &mut n;
  |             ^^^^^^ second mutable borrow occurs here
5 |     *c = 4;
  |     ------ first borrow later used here

For more information about this error, try `rustc --explain E0499`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

除非改的是不同的欄位：

```rust
fn main() {
    let mut p = (1, 2);
    let x = &mut p.0;
    let y = &mut p.1;
    *x += 10;
    *y += 10;
    println!("{p:?}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20p%20%3D%20%281%2C%202%29%3B%0A%20%20%20%20let%20x%20%3D%20%26mut%20p.0%3B%0A%20%20%20%20let%20y%20%3D%20%26mut%20p.1%3B%0A%20%20%20%20%2Ax%20%2B%3D%2010%3B%0A%20%20%20%20%2Ay%20%2B%3D%2010%3B%0A%20%20%20%20println%21%28%22%7Bp%3A%3F%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
(11, 12)
```

</details>

### `&mut` 傳進函式，就給出去了嗎？

這樣寫不會。它是暫時再借一次，函式結束就還你，所以可以傳兩次。

```rust
fn inc(x: &mut i32) {
    *x += 1;
}

fn main() {
    let mut n = 0;
    let r = &mut n;
    inc(r);
    inc(r);
    println!("{n}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20inc%28x%3A%20%26mut%20i32%29%20%7B%0A%20%20%20%20%2Ax%20%2B%3D%201%3B%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20n%20%3D%200%3B%0A%20%20%20%20let%20r%20%3D%20%26mut%20n%3B%0A%20%20%20%20inc%28r%29%3B%0A%20%20%20%20inc%28r%29%3B%0A%20%20%20%20println%21%28%22%7Bn%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
2
```

</details>

### `v.push(v.len())` 不是又看又改？為什麼會過？

編譯器對這種寫法有特別放行：先把 `v.len()` 算完，才真的開始改。

```rust
fn main() {
    let mut v = vec![1, 2, 3];
    v.push(v.len());
    println!("{v:?}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20v%20%3D%20vec%21%5B1%2C%202%2C%203%5D%3B%0A%20%20%20%20v.push%28v.len%28%29%29%3B%0A%20%20%20%20println%21%28%22%7Bv%3A%3F%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
[1, 2, 3, 3]
```

</details>

### 變數沒寫 `mut`，可以 `&mut` 嗎？

不行，主人自己要先說可以改。

```rust
fn main() {
    let a = vec![1, 2, 3];
    let b = &mut a;
    b.push(4);
    println!("{a:?}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20a%20%3D%20vec%21%5B1%2C%202%2C%203%5D%3B%0A%20%20%20%20let%20b%20%3D%20%26mut%20a%3B%0A%20%20%20%20b.push%284%29%3B%0A%20%20%20%20println%21%28%22%7Ba%3A%3F%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0596]: cannot borrow `a` as mutable, as it is not declared as mutable
 --> src/main.rs:3:13
  |
3 |     let b = &mut a;
  |             ^^^^^^ cannot borrow as mutable
  |
help: consider changing this to be mutable
  |
2 |     let mut a = vec![1, 2, 3];
  |         +++

For more information about this error, try `rustc --explain E0596`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

### 除了搬家，獨佔還有什麼好處？

看這段 C，同樣是「加兩次」，兩個指標指到同一個變數，答案就變了：

```c
#include <stdio.h>

void add_twice(int *dst, const int *src) {
    *dst += *src;
    *dst += *src;
}

int main(void) {
    int a = 1, b = 1;
    add_twice(&a, &b);
    printf("%d\n", a);

    a = 1;
    add_twice(&a, &a);
    printf("%d\n", a);
}
```

**[▶ 在 Compiler Explorer 執行](https://godbolt.org/clientstate/eyJzZXNzaW9ucyI6IFt7ImlkIjogMSwgImxhbmd1YWdlIjogImMiLCAic291cmNlIjogIiNpbmNsdWRlIDxzdGRpby5oPlxuXG52b2lkIGFkZF90d2ljZShpbnQgKmRzdCwgY29uc3QgaW50ICpzcmMpIHtcbiAgICAqZHN0ICs9ICpzcmM7XG4gICAgKmRzdCArPSAqc3JjO1xufVxuXG5pbnQgbWFpbih2b2lkKSB7XG4gICAgaW50IGEgPSAxLCBiID0gMTtcbiAgICBhZGRfdHdpY2UoJmEsICZiKTtcbiAgICBwcmludGYoXCIlZFxcblwiLCBhKTtcblxuICAgIGEgPSAxO1xuICAgIGFkZF90d2ljZSgmYSwgJmEpO1xuICAgIHByaW50ZihcIiVkXFxuXCIsIGEpO1xufVxuIiwgImNvbXBpbGVycyI6IFtdLCAiZXhlY3V0b3JzIjogW3siYXJndW1lbnRzIjogIiIsICJzdGRpbiI6ICIiLCAiY29tcGlsZXIiOiB7ImlkIjogImNnMTMyIiwgImxpYnMiOiBbXSwgIm9wdGlvbnMiOiAiLVdhbGwgLVdleHRyYSJ9fV19XX0%3D)**（打開就會自動跑；第一次會跳出隱私權說明，關掉就看得到結果）

<details><summary>看結果</summary>

```text
3
4
```

</details>

Rust 不讓你這樣傳：

```rust
fn add_twice(dst: &mut i32, src: &i32) {
    *dst += *src;
    *dst += *src;
}

fn main() {
    let mut a = 1;
    add_twice(&mut a, &a);
    println!("{a}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20add_twice%28dst%3A%20%26mut%20i32%2C%20src%3A%20%26i32%29%20%7B%0A%20%20%20%20%2Adst%20%2B%3D%20%2Asrc%3B%0A%20%20%20%20%2Adst%20%2B%3D%20%2Asrc%3B%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20a%20%3D%201%3B%0A%20%20%20%20add_twice%28%26mut%20a%2C%20%26a%29%3B%0A%20%20%20%20println%21%28%22%7Ba%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0502]: cannot borrow `a` as immutable because it is also borrowed as mutable
 --> src/main.rs:8:23
  |
8 |     add_twice(&mut a, &a);
  |     --------- ------  ^^ immutable borrow occurs here
  |     |         |
  |     |         mutable borrow occurs here
  |     mutable borrow later used by call

For more information about this error, try `rustc --explain E0502`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>
