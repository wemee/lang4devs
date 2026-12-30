# 第 6 集：邊跑迴圈邊刪元素

影片裡的程式都在這裡，可以自己改、自己跑。結果預設收起來，**先猜再打開**。

下面的結果是 2026-12-30 用 Rust 1.101.0（edition 2024）、Python 3.14、Java 22、Ruby 3.4 和 Node.js 24 實際跑出來的。Rust Playground 會一直更新到最新的 stable，日後錯誤訊息的字句可能略有不同。

## 1. 先猜

把裡面的 2 全部刪掉。用 Python 寫，從頭跑一圈，看到 2 就刪：

```python
a = [1, 2, 2, 3]

for x in a:
    if x == 2:
        a.remove(x)

print(a)
```

- A：`[1, 3]`
- B：`[1, 2, 3]`
- C：當掉

<details><summary>看結果</summary>

```text
[1, 2, 3]
```

</details>

JavaScript 和 Ruby 也這樣寫：

```js
const a = [1, 2, 2, 3];
for (const x of a) {
  if (x === 2) a.splice(a.indexOf(x), 1);
}
console.log(a);
```

<details><summary>看結果</summary>

```text
[ 1, 2, 3 ]
```

</details>

```ruby
a = [1, 2, 2, 3]
a.each { |x| a.delete_at(a.index(x)) if x == 2 }
p a
```

<details><summary>看結果</summary>

```text
[1, 2, 3]
```

</details>

## 2. 迴圈是照位置走的

刪掉一個，後面的就往前補。可是下一圈，看的還是下一格。

那兩個 2 不要連在一起呢？

```python
a = [1, 2, 3, 2]

for x in a:
    if x == 2:
        a.remove(x)

print(a)
```

<details><summary>看結果</summary>

```text
[1, 3]
```

</details>

## 3. 一樣的寫法，換成 Rust

`iter` 就是借來一個一個看。`i` 是位置，`x` 是東西。

```rust
fn main() {
    let mut a = vec![1, 2, 2, 3];
    for (i, x) in a.iter().enumerate() {
        if *x == 2 { a.remove(i); }
    }
    println!("{a:?}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20a%20%3D%20vec%21%5B1%2C%202%2C%202%2C%203%5D%3B%0A%20%20%20%20for%20%28i%2C%20x%29%20in%20a.iter%28%29.enumerate%28%29%20%7B%0A%20%20%20%20%20%20%20%20if%20%2Ax%20%3D%3D%202%20%7B%20a.remove%28i%29%3B%20%7D%0A%20%20%20%20%7D%0A%20%20%20%20println%21%28%22%7Ba%3A%3F%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0502]: cannot borrow `a` as mutable because it is also borrowed as immutable
 --> src/main.rs:4:22
  |
3 |       for (i, x) in a.iter().enumerate() {
  |       -             --------------------
  |       |             |
  |       |             immutable borrow occurs here
  |  _____|             immutable borrow later used here
  | |
4 | |         if *x == 2 { a.remove(i); }
  | |                      ^^^^^^^^^^^ mutable borrow occurs here
5 | |     }
  | |_____- this for loop borrows `a` immutably, preventing mutation within its body
  |
  = help: consider using an index-based loop instead, or collecting modifications into a separate collection

For more information about this error, try `rustc --explain E0502`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

這就是上一集那條規則：有人在看，就不能改。

## 4. 照編譯器的建議改

錯誤訊息最下面的 `help` 給了兩個建議：改用位置來跑，或是把要改的先另外記下來。先試第一個，編譯會過。你猜這次對不對？

```rust
fn main() {
    let mut a = vec![1, 2, 2, 3];
    for i in 0..a.len() {
        if a[i] == 2 { a.remove(i); }
    }
    println!("{a:?}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20a%20%3D%20vec%21%5B1%2C%202%2C%202%2C%203%5D%3B%0A%20%20%20%20for%20i%20in%200..a.len%28%29%20%7B%0A%20%20%20%20%20%20%20%20if%20a%5Bi%5D%20%3D%3D%202%20%7B%20a.remove%28i%29%3B%20%7D%0A%20%20%20%20%7D%0A%20%20%20%20println%21%28%22%7Ba%3A%3F%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
thread 'main' (14) panicked at src/main.rs:4:13:
index out of bounds: the len is 3 but the index is 3
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

</details>

迴圈一開始，就算好要跑四圈了。那就不要先算好，每一圈都重新看還有幾格：

```rust
fn main() {
    let mut a = vec![1, 2, 2, 3];
    let mut i = 0;
    while i < a.len() {
        if a[i] == 2 { a.remove(i); }
        i += 1;
    }
    println!("{a:?}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20a%20%3D%20vec%21%5B1%2C%202%2C%202%2C%203%5D%3B%0A%20%20%20%20let%20mut%20i%20%3D%200%3B%0A%20%20%20%20while%20i%20%3C%20a.len%28%29%20%7B%0A%20%20%20%20%20%20%20%20if%20a%5Bi%5D%20%3D%3D%202%20%7B%20a.remove%28i%29%3B%20%7D%0A%20%20%20%20%20%20%20%20i%20%2B%3D%201%3B%0A%20%20%20%20%7D%0A%20%20%20%20println%21%28%22%7Ba%3A%3F%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
[1, 2, 3]
```

</details>

這兩支 Rust 都沒有擋。`a[i]` 看一眼就還了，要刪的時候已經沒有人在看，所以不違規。你自己把位置算錯，它不管。

## 5. 只講要留下什麼

不要想刪第幾格，就不會算錯。Rust 有一個現成的，叫 `retain`，就是留下：

```rust
fn main() {
    let mut a = vec![1, 2, 2, 3];
    a.retain(|x| *x != 2);
    println!("{a:?}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20a%20%3D%20vec%21%5B1%2C%202%2C%202%2C%203%5D%3B%0A%20%20%20%20a.retain%28%7Cx%7C%20%2Ax%20%21%3D%202%29%3B%0A%20%20%20%20println%21%28%22%7Ba%3A%3F%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
[1, 3]
```

</details>

Python 也一樣，做一個新的，只放不是 2 的：

```python
a = [1, 2, 2, 3]
a = [x for x in a if x != 2]
print(a)
```

<details><summary>看結果</summary>

```text
[1, 3]
```

</details>

## 6. 最後一題

一個字串，放進字串型別的變數。Java 這樣寫，天經地義：

```java
class Main {
    public static void main(String[] args) {
        String name = "foo";
        System.out.println(name);
    }
}
```

換成 Rust，一樣的意思，會不會過？

```rust
fn main() {
    let name: String = "foo";
    println!("{name}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20name%3A%20String%20%3D%20%22foo%22%3B%0A%20%20%20%20println%21%28%22%7Bname%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

提示：這個字串，你沒有去要過記憶體。那它放在哪裡？主人是誰？為什麼，下一集講。

---

## 常見問題

### Java 也會少刪嗎？

會不會提醒你，要看資料。第一次是 `[1, 2, 2, 3]`，第二次是 `[1, 2, 3]`：

```java
import java.util.*;

class Main {
    static void remove2(Integer... items) {
        List<Integer> a = new ArrayList<>(List.of(items));
        try {
            for (Integer x : a) {
                if (x == 2) a.remove(x);
            }
            System.out.println(a);
        } catch (ConcurrentModificationException e) {
            System.out.println("ConcurrentModificationException");
        }
    }

    public static void main(String[] args) {
        remove2(1, 2, 2, 3);
        remove2(1, 2, 3);
    }
}
```

<details><summary>看結果</summary>

```text
ConcurrentModificationException
[1, 3]
```

</details>

### 我就是想用位置來跑，怎麼寫才對？

有刪掉的那一圈，不要往下走：

```rust
fn main() {
    let mut a = vec![1, 2, 2, 3];
    let mut i = 0;
    while i < a.len() {
        if a[i] == 2 { a.remove(i); } else { i += 1; }
    }
    println!("{a:?}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20a%20%3D%20vec%21%5B1%2C%202%2C%202%2C%203%5D%3B%0A%20%20%20%20let%20mut%20i%20%3D%200%3B%0A%20%20%20%20while%20i%20%3C%20a.len%28%29%20%7B%0A%20%20%20%20%20%20%20%20if%20a%5Bi%5D%20%3D%3D%202%20%7B%20a.remove%28i%29%3B%20%7D%20else%20%7B%20i%20%2B%3D%201%3B%20%7D%0A%20%20%20%20%7D%0A%20%20%20%20println%21%28%22%7Ba%3A%3F%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
[1, 3]
```

</details>

或是從後面往前跑，刪掉的不會影響還沒看的：

```rust
fn main() {
    let mut a = vec![1, 2, 2, 3];
    for i in (0..a.len()).rev() {
        if a[i] == 2 { a.remove(i); }
    }
    println!("{a:?}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20a%20%3D%20vec%21%5B1%2C%202%2C%202%2C%203%5D%3B%0A%20%20%20%20for%20i%20in%20%280..a.len%28%29%29.rev%28%29%20%7B%0A%20%20%20%20%20%20%20%20if%20a%5Bi%5D%20%3D%3D%202%20%7B%20a.remove%28i%29%3B%20%7D%0A%20%20%20%20%7D%0A%20%20%20%20println%21%28%22%7Ba%3A%3F%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
[1, 3]
```

</details>

### Rust 要怎麼做一個新的？

```rust
fn main() {
    let a = vec![1, 2, 2, 3];
    let b: Vec<i32> = a.into_iter().filter(|x| *x != 2).collect();
    println!("{b:?}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20a%20%3D%20vec%21%5B1%2C%202%2C%202%2C%203%5D%3B%0A%20%20%20%20let%20b%3A%20Vec%3Ci32%3E%20%3D%20a.into_iter%28%29.filter%28%7Cx%7C%20%2Ax%20%21%3D%202%29.collect%28%29%3B%0A%20%20%20%20println%21%28%22%7Bb%3A%3F%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
[1, 3]
```

</details>

### 不用 `iter().enumerate()`，寫 `for x in &a` 呢？

一樣是借來看，一樣不過。

```rust
fn main() {
    let mut a = vec![1, 2, 2, 3];
    for x in &a {
        if *x == 2 { a.remove(1); }
    }
    println!("{a:?}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20a%20%3D%20vec%21%5B1%2C%202%2C%202%2C%203%5D%3B%0A%20%20%20%20for%20x%20in%20%26a%20%7B%0A%20%20%20%20%20%20%20%20if%20%2Ax%20%3D%3D%202%20%7B%20a.remove%281%29%3B%20%7D%0A%20%20%20%20%7D%0A%20%20%20%20println%21%28%22%7Ba%3A%3F%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0502]: cannot borrow `a` as mutable because it is also borrowed as immutable
 --> src/main.rs:4:22
  |
3 |       for x in &a {
  |       -        --
  |       |        |
  |       |        immutable borrow occurs here
  |  _____|        immutable borrow later used here
  | |
4 | |         if *x == 2 { a.remove(1); }
  | |                      ^^^^^^^^^^^ mutable borrow occurs here
5 | |     }
  | |_____- this for loop borrows `a` immutably, preventing mutation within its body
  |
  = help: consider using an index-based loop instead, or collecting modifications into a separate collection

For more information about this error, try `rustc --explain E0502`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

### 所以迴圈裡面，完全不能改嗎？

改完馬上 `break` 就可以，因為後面沒有人要看了。

```rust
fn main() {
    let mut a = vec![1, 2, 2, 3];
    for x in &a {
        if *x == 2 { a.push(9); break; }
    }
    println!("{a:?}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=fn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20a%20%3D%20vec%21%5B1%2C%202%2C%202%2C%203%5D%3B%0A%20%20%20%20for%20x%20in%20%26a%20%7B%0A%20%20%20%20%20%20%20%20if%20%2Ax%20%3D%3D%202%20%7B%20a.push%289%29%3B%20break%3B%20%7D%0A%20%20%20%20%7D%0A%20%20%20%20println%21%28%22%7Ba%3A%3F%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
[1, 2, 2, 3, 9]
```

</details>

### Python 的 dict 也會默默少刪嗎？

不會，dict 會直接噴錯。

```python
d = {"a": 1, "b": 2}
for k in d:
    if d[k] == 1:
        del d[k]
```

<details><summary>看結果</summary>

```text
Traceback (most recent call last):
  File "/app/output.s", line 2, in <module>
    for k in d:
             ^
RuntimeError: dictionary changed size during iteration
```

</details>

### Python 一定要做一個新的 list 嗎？

也可以拿複製的來跑，刪原本的。`a[:]` 就是複製一份。

```python
a = [1, 2, 2, 3]

for x in a[:]:
    if x == 2:
        a.remove(x)

print(a)
```

<details><summary>看結果</summary>

```text
[1, 3]
```

</details>
