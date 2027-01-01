# 寫給老手的程式語言

給已經會寫程式的人看的影片系列。每集打破一個直覺：先猜，再看實際跑出來的結果。

這裡放每一集的示範程式和執行結果。Rust 的都可以直接在瀏覽器執行，不用安裝任何東西；離散數學的要用 Python 或 Docker 跑，指令寫在每一集的頁面。

## Rust

| 集 | 題目 | 程式 |
|---|---|---|
| 1 | `let b = a;` 之後，a 就不能用了 | [rust/ep01](rust/ep01/) |
| 2 | 只是想借用一下：`&` | [rust/ep02](rust/ep02/) |
| 3 | 整數沒事，兩個 `i32` 的 struct 卻不行：`Copy` | [rust/ep03](rust/ep03/) |
| 4 | `fibo(13)`，同一份程式兩種結局 | [rust/ep04](rust/ep04/) |
| 5 | `&mut` 的重點不是能改，是獨佔 | [rust/ep05](rust/ep05/) |
| 6 | 邊跑迴圈邊刪元素 | [rust/ep06](rust/ep06/) |
| 7 | `"foo"` 不是 `String` | [rust/ep07](rust/ep07/) |
| 8 | 加了 `'a` 還是不過 | [rust/ep08](rust/ep08/) |
| 9 | 沒有 null、沒有 try/catch：`Option`、`Result`、`?` | [rust/ep09](rust/ep09/) |
| 10 | 兩個執行緒改同一個變數 | [rust/ep10](rust/ep10/) |

## 離散數學

| 集 | 題目 | 程式 |
|---|---|---|
| 1 | 懸賞五千美金壓縮一個檔案，你接不接？ | [dmath/ep01](dmath/ep01/) |
| 2 | 能不能寫一支程式，檢查別的程式會不會跑不完？ | [dmath/ep02](dmath/ep02/) |
| 3 | 套件互相依賴，要先裝誰？ | [dmath/ep03](dmath/ep03/) |

程式有錯，或跑出來跟頁面寫的不一樣，歡迎開 issue。
