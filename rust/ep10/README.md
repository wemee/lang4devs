# 第 10 集：兩個執行緒改同一個變數

影片裡的程式都在這裡，可以自己改、自己跑。結果預設收起來，**先猜再打開**。

下面的結果是 2026-12-30 用 Rust 1.101.0（edition 2024）、gcc 13.2（`-Wall -Wextra`）、Python 3.14 和 Ruby 3.4 實際跑出來的。Rust Playground 會一直更新到最新的 stable，日後錯誤訊息的字句可能略有不同。

## 1. 先猜

一個變數 `n`，從 0 開始。兩個執行緒，一起幫它加一，各加一百萬次。先用 C 寫：

```c
#include <pthread.h>
#include <stdio.h>

int n = 0;
void *add(void *arg) {
    for (int i = 0; i < 1000000; i++) n++;
    return arg;
}

int main(void) {
    pthread_t a, b;
    pthread_create(&a, NULL, add, NULL);
    pthread_create(&b, NULL, add, NULL);
    pthread_join(a, NULL);
    pthread_join(b, NULL);
    printf("%d\n", n);
}
```

**[▶ 在 Compiler Explorer 執行](https://godbolt.org/clientstate/eyJzZXNzaW9ucyI6IFt7ImlkIjogMSwgImxhbmd1YWdlIjogImMiLCAic291cmNlIjogIiNpbmNsdWRlIDxwdGhyZWFkLmg%2BXG4jaW5jbHVkZSA8c3RkaW8uaD5cblxuaW50IG4gPSAwO1xudm9pZCAqYWRkKHZvaWQgKmFyZykge1xuICAgIGZvciAoaW50IGkgPSAwOyBpIDwgMTAwMDAwMDsgaSsrKSBuKys7XG4gICAgcmV0dXJuIGFyZztcbn1cblxuaW50IG1haW4odm9pZCkge1xuICAgIHB0aHJlYWRfdCBhLCBiO1xuICAgIHB0aHJlYWRfY3JlYXRlKCZhLCBOVUxMLCBhZGQsIE5VTEwpO1xuICAgIHB0aHJlYWRfY3JlYXRlKCZiLCBOVUxMLCBhZGQsIE5VTEwpO1xuICAgIHB0aHJlYWRfam9pbihhLCBOVUxMKTtcbiAgICBwdGhyZWFkX2pvaW4oYiwgTlVMTCk7XG4gICAgcHJpbnRmKFwiJWRcXG5cIiwgbik7XG59XG4iLCAiY29tcGlsZXJzIjogW10sICJleGVjdXRvcnMiOiBbeyJhcmd1bWVudHMiOiAiIiwgInN0ZGluIjogIiIsICJjb21waWxlciI6IHsiaWQiOiAiY2cxMzIiLCAibGlicyI6IFtdLCAib3B0aW9ucyI6ICItV2FsbCAtV2V4dHJhIn19XX1dfQ%3D%3D)**（打開就會自動跑；第一次會跳出隱私權說明，關掉就看得到結果）

- A：2000000
- B：每次都不一樣

<details><summary>看結果</summary>

```text
1889203
```

</details>

<details><summary>跟影片裡的數字不一樣？</summary>

影片裡的 999846、1023792、1006871，是在 Mac 上沒開最佳化，連跑 10 次的前三次。

你自己跑，也可能剛剛好是 2000000。開了 `-O2` 也是：編譯器把一百萬次併成一次加完，剛好沒撞到。不是修好了，錯還在，只是你看不到了。

</details>

## 2. `n++` 其實是三步

讀出來，加一，寫回去。現在 `n` 是 5，兩個人同時來讀，都讀到 5。各自加一，都是 6。都寫回去，加了兩次，只多了一。

## 3. 換成 Rust，照它說的改

```rust
use std::thread;

fn main() {
    let mut n = 0;
    let a = thread::spawn(|| {
        for _ in 0..1_000_000 { n += 1; }
    });
    let b = thread::spawn(|| {
        for _ in 0..1_000_000 { n += 1; }
    });
    a.join().unwrap();
    b.join().unwrap();
    println!("{n}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=use%20std%3A%3Athread%3B%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20n%20%3D%200%3B%0A%20%20%20%20let%20a%20%3D%20thread%3A%3Aspawn%28%7C%7C%20%7B%0A%20%20%20%20%20%20%20%20for%20_%20in%200..1_000_000%20%7B%20n%20%2B%3D%201%3B%20%7D%0A%20%20%20%20%7D%29%3B%0A%20%20%20%20let%20b%20%3D%20thread%3A%3Aspawn%28%7C%7C%20%7B%0A%20%20%20%20%20%20%20%20for%20_%20in%200..1_000_000%20%7B%20n%20%2B%3D%201%3B%20%7D%0A%20%20%20%20%7D%29%3B%0A%20%20%20%20a.join%28%29.unwrap%28%29%3B%0A%20%20%20%20b.join%28%29.unwrap%28%29%3B%0A%20%20%20%20println%21%28%22%7Bn%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0373]: closure may outlive the current function, but it borrows `n`, which is owned by the current function
 --> src/main.rs:5:27
  |
5 |     let a = thread::spawn(|| {
  |                           ^^ may outlive borrowed value `n`
6 |         for _ in 0..1_000_000 { n += 1; }
  |                                 - `n` is borrowed here
  |
note: function requires argument type to outlive `'static`
 --> src/main.rs:5:13
  |
5 |       let a = thread::spawn(|| {
  |  _____________^
6 | |         for _ in 0..1_000_000 { n += 1; }
7 | |     });
  | |______^
help: to force the closure to take ownership of `n` (and any other referenced variables), use the `move` keyword
  |
5 |     let a = thread::spawn(move || {
  |                           ++++

error[E0499]: cannot borrow `n` as mutable more than once at a time
   --> src/main.rs:8:27
    |
  5 |       let a = thread::spawn(|| {
    |               -             -- first mutable borrow occurs here
    |  _____________|
    | |
  6 | |         for _ in 0..1_000_000 { n += 1; }
    | |                                 - first borrow occurs due to use of `n` in closure
  7 | |     });
    | |______- argument requires that `n` is borrowed for `'static`
  8 |       let b = thread::spawn(|| {
    |                             ^^ second mutable borrow occurs here
  9 |           for _ in 0..1_000_000 { n += 1; }
    |                                   - second borrow occurs due to use of `n` in closure
    |
note: requirement that the value outlives `'static` introduced here
   --> /playground/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/functions.rs:128:15
    |
128 |     F: Send + 'static,
    |               ^^^^^^^

error[E0373]: closure may outlive the current function, but it borrows `n`, which is owned by the current function
  --> src/main.rs:8:27
   |
 8 |     let b = thread::spawn(|| {
   |                           ^^ may outlive borrowed value `n`
 9 |         for _ in 0..1_000_000 { n += 1; }
   |                                 - `n` is borrowed here
   |
note: function requires argument type to outlive `'static`
  --> src/main.rs:8:13
   |
 8 |       let b = thread::spawn(|| {
   |  _____________^
 9 | |         for _ in 0..1_000_000 { n += 1; }
10 | |     });
   | |______^
help: to force the closure to take ownership of `n` (and any other referenced variables), use the `move` keyword
   |
 8 |     let b = thread::spawn(move || {
   |                           ++++

error[E0502]: cannot borrow `n` as immutable because it is also borrowed as mutable
   --> src/main.rs:13:16
    |
  5 |       let a = thread::spawn(|| {
    |               -             -- mutable borrow occurs here
    |  _____________|
    | |
  6 | |         for _ in 0..1_000_000 { n += 1; }
    | |                                 - first borrow occurs due to use of `n` in closure
  7 | |     });
    | |______- argument requires that `n` is borrowed for `'static`
...
 13 |       println!("{n}");
    |                  ^ immutable borrow occurs here
    |
note: requirement that the value outlives `'static` introduced here
   --> /playground/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/functions.rs:128:15
    |
128 |     F: Send + 'static,
    |               ^^^^^^^

Some errors have detailed explanations: E0373, E0499, E0502.
For more information about an error, try `rustc --explain E0373`.
error: could not compile `playground` (bin "playground") due to 4 previous errors
```

</details>

`n` 是跟 main 借的，main 先走，`n` 就沒了。它教你加一個 `move`，意思是：裡面用到的變數，不要用借的，直接交給它。照做，過了。印出多少？

```rust
use std::thread;

fn main() {
    let mut n = 0;
    let a = thread::spawn(move || {
        for _ in 0..1_000_000 { n += 1; }
    });
    let b = thread::spawn(move || {
        for _ in 0..1_000_000 { n += 1; }
    });
    a.join().unwrap();
    b.join().unwrap();
    println!("{n}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=use%20std%3A%3Athread%3B%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20n%20%3D%200%3B%0A%20%20%20%20let%20a%20%3D%20thread%3A%3Aspawn%28move%20%7C%7C%20%7B%0A%20%20%20%20%20%20%20%20for%20_%20in%200..1_000_000%20%7B%20n%20%2B%3D%201%3B%20%7D%0A%20%20%20%20%7D%29%3B%0A%20%20%20%20let%20b%20%3D%20thread%3A%3Aspawn%28move%20%7C%7C%20%7B%0A%20%20%20%20%20%20%20%20for%20_%20in%200..1_000_000%20%7B%20n%20%2B%3D%201%3B%20%7D%0A%20%20%20%20%7D%29%3B%0A%20%20%20%20a.join%28%29.unwrap%28%29%3B%0A%20%20%20%20b.join%28%29.unwrap%28%29%3B%0A%20%20%20%20println%21%28%22%7Bn%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

- A：2000000
- B：每次都不一樣
- C：0

<details><summary>看結果</summary>

```text
0

warning: value captured by `n` is never read
 --> src/main.rs:9:33
  |
9 |         for _ in 0..1_000_000 { n += 1; }
  |                                 ^
  |
  = help: did you mean to capture by reference instead?
  = note: `#[warn(unused_assignments)]` (part of `#[warn(unused)]`) on by default

warning: value assigned to `n` is never read
 --> src/main.rs:9:33
  |
9 |         for _ in 0..1_000_000 { n += 1; }
  |                                 ^^^^^^
  |
  = help: maybe it is overwritten before being read?

warning: value captured by `n` is never read
 --> src/main.rs:6:33
  |
6 |         for _ in 0..1_000_000 { n += 1; }
  |                                 ^
  |
  = help: did you mean to capture by reference instead?

warning: value assigned to `n` is never read
 --> src/main.rs:6:33
  |
6 |         for _ in 0..1_000_000 { n += 1; }
  |                                 ^^^^^^
  |
  = help: maybe it is overwritten before being read?

warning: `playground` (bin "playground") generated 4 warnings
```

</details>

第 3 集講過，整數是 `Copy`，交出去的是複製的一份。讓兩個執行緒把自己那一份交回來，看看各是多少，最後一行是 main 的 `n`：

```rust
use std::thread;

fn main() {
    let mut n = 0;
    let a = thread::spawn(move || {
        for _ in 0..1_000_000 { n += 1; }
        n
    });
    let b = thread::spawn(move || {
        for _ in 0..1_000_000 { n += 1; }
        n
    });
    println!("{} {}", a.join().unwrap(), b.join().unwrap());
    println!("{n}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=use%20std%3A%3Athread%3B%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20n%20%3D%200%3B%0A%20%20%20%20let%20a%20%3D%20thread%3A%3Aspawn%28move%20%7C%7C%20%7B%0A%20%20%20%20%20%20%20%20for%20_%20in%200..1_000_000%20%7B%20n%20%2B%3D%201%3B%20%7D%0A%20%20%20%20%20%20%20%20n%0A%20%20%20%20%7D%29%3B%0A%20%20%20%20let%20b%20%3D%20thread%3A%3Aspawn%28move%20%7C%7C%20%7B%0A%20%20%20%20%20%20%20%20for%20_%20in%200..1_000_000%20%7B%20n%20%2B%3D%201%3B%20%7D%0A%20%20%20%20%20%20%20%20n%0A%20%20%20%20%7D%29%3B%0A%20%20%20%20println%21%28%22%7B%7D%20%7B%7D%22%2C%20a.join%28%29.unwrap%28%29%2C%20b.join%28%29.unwrap%28%29%29%3B%0A%20%20%20%20println%21%28%22%7Bn%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
1000000 1000000
0
```

</details>

照它說的改到會過，不代表它做的，就是你要的事。

## 4. 那就真的用借的

`thread::scope` 開的執行緒，大括號結束之前一定都做完，`n` 不會先不見，就可以借了。

```rust
use std::thread;

fn main() {
    let mut n = 0;
    thread::scope(|s| {
        s.spawn(|| {
            for _ in 0..1_000_000 { n += 1; }
        });
        s.spawn(|| {
            for _ in 0..1_000_000 { n += 1; }
        });
    });
    println!("{n}");
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=use%20std%3A%3Athread%3B%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20n%20%3D%200%3B%0A%20%20%20%20thread%3A%3Ascope%28%7Cs%7C%20%7B%0A%20%20%20%20%20%20%20%20s.spawn%28%7C%7C%20%7B%0A%20%20%20%20%20%20%20%20%20%20%20%20for%20_%20in%200..1_000_000%20%7B%20n%20%2B%3D%201%3B%20%7D%0A%20%20%20%20%20%20%20%20%7D%29%3B%0A%20%20%20%20%20%20%20%20s.spawn%28%7C%7C%20%7B%0A%20%20%20%20%20%20%20%20%20%20%20%20for%20_%20in%200..1_000_000%20%7B%20n%20%2B%3D%201%3B%20%7D%0A%20%20%20%20%20%20%20%20%7D%29%3B%0A%20%20%20%20%7D%29%3B%0A%20%20%20%20println%21%28%22%7Bn%7D%22%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0499]: cannot borrow `n` as mutable more than once at a time
   --> src/main.rs:9:17
    |
  5 |       thread::scope(|s| {
    |                      - has type `&'1 Scope<'1, '_>`
  6 |           s.spawn(|| {
    |           -       -- first mutable borrow occurs here
    |  _________|
    | |
  7 | |             for _ in 0..1_000_000 { n += 1; }
    | |                                     - first borrow occurs due to use of `n` in closure
  8 | |         });
    | |__________- argument requires that `n` is borrowed for `'1`
  9 |           s.spawn(|| {
    |                   ^^ second mutable borrow occurs here
 10 |               for _ in 0..1_000_000 { n += 1; }
    |                                       - second borrow occurs due to use of `n` in closure
    |
note: requirement that the value outlives `'1` introduced here
   --> /playground/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/scoped.rs:203:35
    |
203 |         F: FnOnce() -> T + Send + 'scope,
    |                                   ^^^^^^

For more information about this error, try `rustc --explain E0499`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

跟第 5 集是同一條規則：有人在改，別人就不能碰。

## 5. 那就排隊

用 `Mutex` 把 `n` 包起來。要改，先 `lock`，別人就得等，改完會自動放開。

```rust
use std::{sync::Mutex, thread};

fn main() {
    let n = Mutex::new(0);
    thread::scope(|s| {
        s.spawn(|| {
            for _ in 0..1_000_000 { *n.lock().unwrap() += 1; }
        });
        s.spawn(|| {
            for _ in 0..1_000_000 { *n.lock().unwrap() += 1; }
        });
    });
    println!("{}", n.lock().unwrap());
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=use%20std%3A%3A%7Bsync%3A%3AMutex%2C%20thread%7D%3B%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20n%20%3D%20Mutex%3A%3Anew%280%29%3B%0A%20%20%20%20thread%3A%3Ascope%28%7Cs%7C%20%7B%0A%20%20%20%20%20%20%20%20s.spawn%28%7C%7C%20%7B%0A%20%20%20%20%20%20%20%20%20%20%20%20for%20_%20in%200..1_000_000%20%7B%20%2An.lock%28%29.unwrap%28%29%20%2B%3D%201%3B%20%7D%0A%20%20%20%20%20%20%20%20%7D%29%3B%0A%20%20%20%20%20%20%20%20s.spawn%28%7C%7C%20%7B%0A%20%20%20%20%20%20%20%20%20%20%20%20for%20_%20in%200..1_000_000%20%7B%20%2An.lock%28%29.unwrap%28%29%20%2B%3D%201%3B%20%7D%0A%20%20%20%20%20%20%20%20%7D%29%3B%0A%20%20%20%20%7D%29%3B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20n.lock%28%29.unwrap%28%29%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
2000000
```

</details>

忘了鎖呢？

```rust
use std::{sync::Mutex, thread};

fn main() {
    let n = Mutex::new(0);
    thread::scope(|s| {
        s.spawn(|| {
            for _ in 0..1_000_000 { n += 1; }
        });
        s.spawn(|| {
            for _ in 0..1_000_000 { n += 1; }
        });
    });
    println!("{}", n.lock().unwrap());
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=use%20std%3A%3A%7Bsync%3A%3AMutex%2C%20thread%7D%3B%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20n%20%3D%20Mutex%3A%3Anew%280%29%3B%0A%20%20%20%20thread%3A%3Ascope%28%7Cs%7C%20%7B%0A%20%20%20%20%20%20%20%20s.spawn%28%7C%7C%20%7B%0A%20%20%20%20%20%20%20%20%20%20%20%20for%20_%20in%200..1_000_000%20%7B%20n%20%2B%3D%201%3B%20%7D%0A%20%20%20%20%20%20%20%20%7D%29%3B%0A%20%20%20%20%20%20%20%20s.spawn%28%7C%7C%20%7B%0A%20%20%20%20%20%20%20%20%20%20%20%20for%20_%20in%200..1_000_000%20%7B%20n%20%2B%3D%201%3B%20%7D%0A%20%20%20%20%20%20%20%20%7D%29%3B%0A%20%20%20%20%7D%29%3B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20n.lock%28%29.unwrap%28%29%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0368]: binary assignment operation `+=` cannot be applied to type `std::sync::Mutex<{integer}>`
   --> src/main.rs:7:37
    |
  7 |             for _ in 0..1_000_000 { n += 1; }
    |                                     -^^^^^
    |                                     |
    |                                     cannot use `+=` on type `std::sync::Mutex<{integer}>`
    |
note: `std::sync::Mutex<{integer}>` does not implement `AddAssign<{integer}>`
   --> /playground/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sync/poison/mutex.rs:227:1
    |
227 | pub struct Mutex<#[rustc_assert_variance(invariant)] T: ?Sized> {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ `std::sync::Mutex<{integer}>` is defined in another crate

error[E0368]: binary assignment operation `+=` cannot be applied to type `std::sync::Mutex<{integer}>`
   --> src/main.rs:10:37
    |
 10 |             for _ in 0..1_000_000 { n += 1; }
    |                                     -^^^^^
    |                                     |
    |                                     cannot use `+=` on type `std::sync::Mutex<{integer}>`
    |
note: `std::sync::Mutex<{integer}>` does not implement `AddAssign<{integer}>`
   --> /playground/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sync/poison/mutex.rs:227:1
    |
227 | pub struct Mutex<#[rustc_assert_variance(invariant)] T: ?Sized> {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ `std::sync::Mutex<{integer}>` is defined in another crate

For more information about this error, try `rustc --explain E0368`.
error: could not compile `playground` (bin "playground") due to 2 previous errors
```

</details>

## 6. 有鎖，就一定不會少嗎？

鎖起來，讀出來，放開。再鎖一次，加一，寫回去：

```rust
use std::{sync::Mutex, thread};

fn add(n: &Mutex<i32>) {
    for _ in 0..1_000_000 {
        let old = *n.lock().unwrap();
        *n.lock().unwrap() = old + 1;
    }
}

fn main() {
    let n = Mutex::new(0);
    thread::scope(|s| {
        s.spawn(|| add(&n));
        s.spawn(|| add(&n));
    });
    println!("{}", n.lock().unwrap());
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=use%20std%3A%3A%7Bsync%3A%3AMutex%2C%20thread%7D%3B%0A%0Afn%20add%28n%3A%20%26Mutex%3Ci32%3E%29%20%7B%0A%20%20%20%20for%20_%20in%200..1_000_000%20%7B%0A%20%20%20%20%20%20%20%20let%20old%20%3D%20%2An.lock%28%29.unwrap%28%29%3B%0A%20%20%20%20%20%20%20%20%2An.lock%28%29.unwrap%28%29%20%3D%20old%20%2B%201%3B%0A%20%20%20%20%7D%0A%7D%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20n%20%3D%20Mutex%3A%3Anew%280%29%3B%0A%20%20%20%20thread%3A%3Ascope%28%7Cs%7C%20%7B%0A%20%20%20%20%20%20%20%20s.spawn%28%7C%7C%20add%28%26n%29%29%3B%0A%20%20%20%20%20%20%20%20s.spawn%28%7C%7C%20add%28%26n%29%29%3B%0A%20%20%20%20%7D%29%3B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20n.lock%28%29.unwrap%28%29%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
1518091
```

</details>

這個數字也是每次都不一樣。Rust 擋的，是沒排隊就一起改。排隊的方法不對，它不管，你要自己顧。

## 7. 你卡在哪裡？

從第 1 集到現在，它問來問去，就三件事：東西是誰的，誰在看，誰在改。

你學 Rust，卡在哪裡？到影片底下留言跟我說。

---

## 常見問題

### Python、Ruby 也會少嗎？

下面這兩支，我們跑出來都是 2000000，所以影片只拿 C 來對照。

```python
import threading

n = 0

def add():
    global n
    for _ in range(1_000_000):
        n += 1

a = threading.Thread(target=add)
b = threading.Thread(target=add)
a.start(); b.start()
a.join(); b.join()
print(n)
```

<details><summary>看結果</summary>

```text
2000000
```

</details>

```ruby
n = 0
2.times.map { Thread.new { 1_000_000.times { n += 1 } } }.each(&:join)
puts n
```

<details><summary>看結果</summary>

```text
2000000
```

</details>

### 不是要用 `Arc` 嗎？

用 `thread::scope` 就不用。用 `thread::spawn`，執行緒可能活得比 main 還久，不能用借的，才需要 `Arc`：

```rust
use std::{sync::{Arc, Mutex}, thread};

fn main() {
    let n = Arc::new(Mutex::new(0));
    let hands: Vec<_> = (0..2)
        .map(|_| {
            let n = Arc::clone(&n);
            thread::spawn(move || {
                for _ in 0..1_000_000 { *n.lock().unwrap() += 1; }
            })
        })
        .collect();
    for h in hands { h.join().unwrap(); }
    println!("{}", n.lock().unwrap());
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=use%20std%3A%3A%7Bsync%3A%3A%7BArc%2C%20Mutex%7D%2C%20thread%7D%3B%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20n%20%3D%20Arc%3A%3Anew%28Mutex%3A%3Anew%280%29%29%3B%0A%20%20%20%20let%20hands%3A%20Vec%3C_%3E%20%3D%20%280..2%29%0A%20%20%20%20%20%20%20%20.map%28%7C_%7C%20%7B%0A%20%20%20%20%20%20%20%20%20%20%20%20let%20n%20%3D%20Arc%3A%3Aclone%28%26n%29%3B%0A%20%20%20%20%20%20%20%20%20%20%20%20thread%3A%3Aspawn%28move%20%7C%7C%20%7B%0A%20%20%20%20%20%20%20%20%20%20%20%20%20%20%20%20for%20_%20in%200..1_000_000%20%7B%20%2An.lock%28%29.unwrap%28%29%20%2B%3D%201%3B%20%7D%0A%20%20%20%20%20%20%20%20%20%20%20%20%7D%29%0A%20%20%20%20%20%20%20%20%7D%29%0A%20%20%20%20%20%20%20%20.collect%28%29%3B%0A%20%20%20%20for%20h%20in%20hands%20%7B%20h.join%28%29.unwrap%28%29%3B%20%7D%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20n.lock%28%29.unwrap%28%29%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
2000000
```

</details>

### 只是加一，有沒有不用鎖的寫法？

有，用 `AtomicI32`，讀、加、寫併成一步：

```rust
use std::{sync::atomic::{AtomicI32, Ordering}, thread};

fn main() {
    let n = AtomicI32::new(0);
    thread::scope(|s| {
        for _ in 0..2 {
            s.spawn(|| {
                for _ in 0..1_000_000 { n.fetch_add(1, Ordering::Relaxed); }
            });
        }
    });
    println!("{}", n.into_inner());
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=use%20std%3A%3A%7Bsync%3A%3Aatomic%3A%3A%7BAtomicI32%2C%20Ordering%7D%2C%20thread%7D%3B%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20n%20%3D%20AtomicI32%3A%3Anew%280%29%3B%0A%20%20%20%20thread%3A%3Ascope%28%7Cs%7C%20%7B%0A%20%20%20%20%20%20%20%20for%20_%20in%200..2%20%7B%0A%20%20%20%20%20%20%20%20%20%20%20%20s.spawn%28%7C%7C%20%7B%0A%20%20%20%20%20%20%20%20%20%20%20%20%20%20%20%20for%20_%20in%200..1_000_000%20%7B%20n.fetch_add%281%2C%20Ordering%3A%3ARelaxed%29%3B%20%7D%0A%20%20%20%20%20%20%20%20%20%20%20%20%7D%29%3B%0A%20%20%20%20%20%20%20%20%7D%0A%20%20%20%20%7D%29%3B%0A%20%20%20%20println%21%28%22%7B%7D%22%2C%20n.into_inner%28%29%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
2000000
```

</details>

### 一個看，一個改呢？

也不行，跟第 5 集一樣。

```rust
use std::thread;

fn main() {
    let mut n = 0;
    thread::scope(|s| {
        s.spawn(|| n += 1);
        s.spawn(|| println!("{n}"));
    });
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=use%20std%3A%3Athread%3B%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20mut%20n%20%3D%200%3B%0A%20%20%20%20thread%3A%3Ascope%28%7Cs%7C%20%7B%0A%20%20%20%20%20%20%20%20s.spawn%28%7C%7C%20n%20%2B%3D%201%29%3B%0A%20%20%20%20%20%20%20%20s.spawn%28%7C%7C%20println%21%28%22%7Bn%7D%22%29%29%3B%0A%20%20%20%20%7D%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0502]: cannot borrow `n` as immutable because it is also borrowed as mutable
   --> src/main.rs:7:17
    |
  5 |     thread::scope(|s| {
    |                    - has type `&'1 Scope<'1, '_>`
  6 |         s.spawn(|| n += 1);
    |         ------------------
    |         |       |  |
    |         |       |  first borrow occurs due to use of `n` in closure
    |         |       mutable borrow occurs here
    |         argument requires that `n` is borrowed for `'1`
  7 |         s.spawn(|| println!("{n}"));
    |                 ^^            - second borrow occurs due to use of `n` in closure
    |                 |
    |                 immutable borrow occurs here
    |
note: requirement that the value outlives `'1` introduced here
   --> /playground/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/scoped.rs:203:35
    |
203 |         F: FnOnce() -> T + Send + 'scope,
    |                                   ^^^^^^

For more information about this error, try `rustc --explain E0502`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

兩個都只是看，就可以：

```rust
use std::thread;

fn main() {
    let n = 5;
    thread::scope(|s| {
        s.spawn(|| println!("{n}"));
        s.spawn(|| println!("{n}"));
    });
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=use%20std%3A%3Athread%3B%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20n%20%3D%205%3B%0A%20%20%20%20thread%3A%3Ascope%28%7Cs%7C%20%7B%0A%20%20%20%20%20%20%20%20s.spawn%28%7C%7C%20println%21%28%22%7Bn%7D%22%29%29%3B%0A%20%20%20%20%20%20%20%20s.spawn%28%7C%7C%20println%21%28%22%7Bn%7D%22%29%29%3B%0A%20%20%20%20%7D%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
5
5
```

</details>

### 兩把鎖互相等，它會擋嗎？

不會，編譯照過，然後兩個都卡住。

```rust
use std::{sync::{Arc, Barrier, Mutex, mpsc}, thread, time::Duration};

fn main() {
    let x = Arc::new(Mutex::new(0));
    let y = Arc::new(Mutex::new(0));
    let both = Arc::new(Barrier::new(2));
    let (done, wait) = mpsc::channel();
    for flip in [false, true] {
        let (x, y, both, done) = (x.clone(), y.clone(), both.clone(), done.clone());
        thread::spawn(move || {
            let (first, second) = if flip { (y, x) } else { (x, y) };
            let _a = first.lock().unwrap();
            both.wait(); // 兩邊都拿到第一把鎖了
            let _b = second.lock().unwrap();
            done.send(()).unwrap();
        });
    }
    match wait.recv_timeout(Duration::from_secs(2)) {
        Ok(()) => println!("做完了"),
        Err(_) => println!("兩個都卡住"),
    }
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=use%20std%3A%3A%7Bsync%3A%3A%7BArc%2C%20Barrier%2C%20Mutex%2C%20mpsc%7D%2C%20thread%2C%20time%3A%3ADuration%7D%3B%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20x%20%3D%20Arc%3A%3Anew%28Mutex%3A%3Anew%280%29%29%3B%0A%20%20%20%20let%20y%20%3D%20Arc%3A%3Anew%28Mutex%3A%3Anew%280%29%29%3B%0A%20%20%20%20let%20both%20%3D%20Arc%3A%3Anew%28Barrier%3A%3Anew%282%29%29%3B%0A%20%20%20%20let%20%28done%2C%20wait%29%20%3D%20mpsc%3A%3Achannel%28%29%3B%0A%20%20%20%20for%20flip%20in%20%5Bfalse%2C%20true%5D%20%7B%0A%20%20%20%20%20%20%20%20let%20%28x%2C%20y%2C%20both%2C%20done%29%20%3D%20%28x.clone%28%29%2C%20y.clone%28%29%2C%20both.clone%28%29%2C%20done.clone%28%29%29%3B%0A%20%20%20%20%20%20%20%20thread%3A%3Aspawn%28move%20%7C%7C%20%7B%0A%20%20%20%20%20%20%20%20%20%20%20%20let%20%28first%2C%20second%29%20%3D%20if%20flip%20%7B%20%28y%2C%20x%29%20%7D%20else%20%7B%20%28x%2C%20y%29%20%7D%3B%0A%20%20%20%20%20%20%20%20%20%20%20%20let%20_a%20%3D%20first.lock%28%29.unwrap%28%29%3B%0A%20%20%20%20%20%20%20%20%20%20%20%20both.wait%28%29%3B%20%2F%2F%20%E5%85%A9%E9%82%8A%E9%83%BD%E6%8B%BF%E5%88%B0%E7%AC%AC%E4%B8%80%E6%8A%8A%E9%8E%96%E4%BA%86%0A%20%20%20%20%20%20%20%20%20%20%20%20let%20_b%20%3D%20second.lock%28%29.unwrap%28%29%3B%0A%20%20%20%20%20%20%20%20%20%20%20%20done.send%28%28%29%29.unwrap%28%29%3B%0A%20%20%20%20%20%20%20%20%7D%29%3B%0A%20%20%20%20%7D%0A%20%20%20%20match%20wait.recv_timeout%28Duration%3A%3Afrom_secs%282%29%29%20%7B%0A%20%20%20%20%20%20%20%20Ok%28%28%29%29%20%3D%3E%20println%21%28%22%E5%81%9A%E5%AE%8C%E4%BA%86%22%29%2C%0A%20%20%20%20%20%20%20%20Err%28_%29%20%3D%3E%20println%21%28%22%E5%85%A9%E5%80%8B%E9%83%BD%E5%8D%A1%E4%BD%8F%22%29%2C%0A%20%20%20%20%7D%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
兩個都卡住
```

</details>

### 什麼東西不能交給別的執行緒？

例如 `Rc`，編譯就擋下來：

```rust
use std::{rc::Rc, thread};

fn main() {
    let n = Rc::new(1);
    let a = thread::spawn(move || println!("{n}"));
    a.join().unwrap();
}
```

**[▶ 在 Rust Playground 執行](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=use%20std%3A%3A%7Brc%3A%3ARc%2C%20thread%7D%3B%0A%0Afn%20main%28%29%20%7B%0A%20%20%20%20let%20n%20%3D%20Rc%3A%3Anew%281%29%3B%0A%20%20%20%20let%20a%20%3D%20thread%3A%3Aspawn%28move%20%7C%7C%20println%21%28%22%7Bn%7D%22%29%29%3B%0A%20%20%20%20a.join%28%29.unwrap%28%29%3B%0A%7D%0A)**（打開後按 RUN）

<details><summary>看結果</summary>

```text
error[E0277]: `Rc<i32>` cannot be sent between threads safely
   --> src/main.rs:5:27
    |
  5 |     let a = thread::spawn(move || println!("{n}"));
    |             ------------- -------^^^^^^^^^^^^^^^^
    |             |             |
    |             |             `Rc<i32>` cannot be sent between threads safely
    |             |             within this `{closure@src/main.rs:5:27: 5:34}`
    |             required by a bound introduced by this call
    |
    = help: within `{closure@src/main.rs:5:27: 5:34}`, the trait `Send` is not implemented for `Rc<i32>`
note: required because `n` is used within this closure
   --> src/main.rs:5:46
    |
  5 |     let a = thread::spawn(move || println!("{n}"));
    |                                              ^
note: required by a bound in `spawn`
   --> /playground/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/functions.rs:128:8
    |
125 | pub fn spawn<F, T>(f: F) -> JoinHandle<T>
...
128 |     F: Send + 'static,
    |        ^^^^ required by this bound in `spawn`

For more information about this error, try `rustc --explain E0277`.
error: could not compile `playground` (bin "playground") due to 1 previous error
```

</details>

### C 也有 Mutex 吧？

有，記得鎖就對了。差在忘了鎖的時候，C 照樣編譯過，就是第 1 段那支。

```c
#include <pthread.h>
#include <stdio.h>

int n = 0;
pthread_mutex_t lock = PTHREAD_MUTEX_INITIALIZER;
void *add(void *arg) {
    for (int i = 0; i < 1000000; i++) {
        pthread_mutex_lock(&lock);
        n++;
        pthread_mutex_unlock(&lock);
    }
    return arg;
}

int main(void) {
    pthread_t a, b;
    pthread_create(&a, NULL, add, NULL);
    pthread_create(&b, NULL, add, NULL);
    pthread_join(a, NULL);
    pthread_join(b, NULL);
    printf("%d\n", n);
}
```

**[▶ 在 Compiler Explorer 執行](https://godbolt.org/clientstate/eyJzZXNzaW9ucyI6IFt7ImlkIjogMSwgImxhbmd1YWdlIjogImMiLCAic291cmNlIjogIiNpbmNsdWRlIDxwdGhyZWFkLmg%2BXG4jaW5jbHVkZSA8c3RkaW8uaD5cblxuaW50IG4gPSAwO1xucHRocmVhZF9tdXRleF90IGxvY2sgPSBQVEhSRUFEX01VVEVYX0lOSVRJQUxJWkVSO1xudm9pZCAqYWRkKHZvaWQgKmFyZykge1xuICAgIGZvciAoaW50IGkgPSAwOyBpIDwgMTAwMDAwMDsgaSsrKSB7XG4gICAgICAgIHB0aHJlYWRfbXV0ZXhfbG9jaygmbG9jayk7XG4gICAgICAgIG4rKztcbiAgICAgICAgcHRocmVhZF9tdXRleF91bmxvY2soJmxvY2spO1xuICAgIH1cbiAgICByZXR1cm4gYXJnO1xufVxuXG5pbnQgbWFpbih2b2lkKSB7XG4gICAgcHRocmVhZF90IGEsIGI7XG4gICAgcHRocmVhZF9jcmVhdGUoJmEsIE5VTEwsIGFkZCwgTlVMTCk7XG4gICAgcHRocmVhZF9jcmVhdGUoJmIsIE5VTEwsIGFkZCwgTlVMTCk7XG4gICAgcHRocmVhZF9qb2luKGEsIE5VTEwpO1xuICAgIHB0aHJlYWRfam9pbihiLCBOVUxMKTtcbiAgICBwcmludGYoXCIlZFxcblwiLCBuKTtcbn1cbiIsICJjb21waWxlcnMiOiBbXSwgImV4ZWN1dG9ycyI6IFt7ImFyZ3VtZW50cyI6ICIiLCAic3RkaW4iOiAiIiwgImNvbXBpbGVyIjogeyJpZCI6ICJjZzEzMiIsICJsaWJzIjogW10sICJvcHRpb25zIjogIi1XYWxsIC1XZXh0cmEifX1dfV19)**（打開就會自動跑；第一次會跳出隱私權說明，關掉就看得到結果）

<details><summary>看結果</summary>

```text
2000000
```

</details>
