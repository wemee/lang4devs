# 第 1 集：懸賞五千美金壓縮一個檔案，你接不接？

影片裡的數字都是這支程式跑出來的。亂數固定種子，每次跑結果一樣，幾秒就跑完。

需要 Python 3.9 以上，還有 `zip` 和 `sh`（macOS 內建，Linux 多半也有）：

```
python3 實測.py
```

檔案都寫在暫存資料夾，跑完就刪。

影片一開始壓的文字檔是影片的講稿，沒有放上來。這裡改成壓程式自己，所以第一段的數字跟影片不同，其他都一樣。

## 影片裡的結果

```text
== 同一個檔案一直 zip
script.txt  18,779  5,528  5,636
random.bin  1,000,000  1,000,273  1,000,536

== 8 個 3 bit 的檔案，坐 7 張椅子
坐法 5,764,801 種，沒有人擠的 0 種

== 遇到 5 就切一刀
原本 3,145,728，裡面有 12,383 個 5
檔案 219 個（218 段＋1 個紀錄檔 17 byte），丟掉 217 個 5
壓縮檔 3,145,528＋還原程式 156＝3,145,684，比原本少 44
還原後一模一樣： True
```

## 程式

```python
"""這一集上片的數字都從這裡來。

用法：python3 實測.py      需要 zip、sh（macOS 內建）
影片壓的文字檔是 script.txt（影片的講稿，沒有公開）。沒有它就改壓這支程式自己，第一段的數字會跟影片不同，其他都一樣。
亂數固定種子，每次跑結果一樣。檔案都寫在暫存資料夾，跑完就刪。
"""
import itertools
import math
import random
import subprocess
import tempfile
from fractions import Fraction
from pathlib import Path

HERE = Path(__file__).resolve().parent
rng = random.Random(2001)


def run(*cmd, cwd):
    subprocess.run(cmd, cwd=cwd, check=True, capture_output=True)


def zip_again(name: str, data: bytes, times: int, cwd: Path):
    (cwd / name).write_bytes(data)
    sizes, last = [len(data)], name
    for n in range(1, times + 1):
        run("zip", "-q9", "-X", f"{n}.zip", last, cwd=cwd)
        last = f"{n}.zip"
        sizes.append((cwd / last).stat().st_size)
    return sizes


with tempfile.TemporaryDirectory() as temp:
    temp = Path(temp)
    print("== 同一個檔案一直 zip")
    words = next(p for p in (HERE / "script.txt", Path(__file__)) if p.is_file())
    for name, data in [(words.name, words.read_bytes()), ("random.bin", rng.randbytes(1_000_000))]:
        box = temp / name.split(".")[0]
        box.mkdir()
        print(name, *(f"{s:,}" for s in zip_again(name, data, 2, box)), sep="  ")

print("\n== 8 個 3 bit 的檔案，坐 7 張椅子")
ways = [len(set(seats)) for seats in itertools.product(range(7), repeat=8)]
print(f"坐法 {len(ways):,} 種，沒有人擠的 {ways.count(8)} 種")

print("\n== 一樣長（N byte）的檔案，能省 1 byte 以上的，最多占多少")
for n in (1, 2, 100):
    share = Fraction(sum(256 ** k for k in range(n)), 256 ** n)
    print(f"N={n}：1／{float(1 / share):.6f}　沒有超過 1／255：{share <= Fraction(1, 255)}")

print("\n== 沒有人變大，就沒有人變小（長度 0～2 bit 的 7 個檔案，窮舉所有還原得回來的壓法）")
files = ["".join(p) for size in range(3) for p in itertools.product("01", repeat=size)]
safe = [m for m in itertools.permutations(files) if all(len(b) <= len(a) for a, b in zip(files, m))]
print(f"沒有人變大的 {len(safe)} 種，其中有人變小的 {sum(any(len(b) < len(a) for a, b in zip(files, m)) for m in safe)} 種")

# 2001 年那個人的作法，還原程式照他網頁上的原文：https://www.patrickcraig.co.uk/other/compression.htm
DFI = r"""#!/bin/sh
i=0
f=`head -1 $1`
n=`tail -1 $1`
rm -f $f
while [ $i != $n ]; do
cat $1.$i >> $f
i=`expr $i + 1`
if [ $i != $n ]; then printf "5" >> $f; fi
done
"""
with tempfile.TemporaryDirectory() as temp:
    temp = Path(temp)
    print("\n== 遇到 5 就切一刀")
    original = rng.randbytes(3_145_728)
    parts = original.split(b"5", 217)
    (temp / "dfi").write_text(DFI)
    (temp / "comp").write_text(f"original.dat\n{len(parts)}\n")
    for n, part in enumerate(parts):
        (temp / f"comp.{n}").write_bytes(part)
    packed = sum(f.stat().st_size for f in temp.glob("comp*"))
    print(f"原本 {len(original):,}，裡面有 {original.count(b'5'):,} 個 5")
    print(f"檔案 {len(list(temp.glob('comp*')))} 個（{len(parts)} 段＋1 個紀錄檔 {(temp / 'comp').stat().st_size} byte），丟掉 {len(parts) - 1} 個 5")
    print(f"壓縮檔 {packed:,}＋還原程式 {len(DFI)}＝{packed + len(DFI):,}，比原本少 {len(original) - packed - len(DFI)}")
    print("前幾段的長度", *(f"comp.{n}={len(p):,}" for n, p in enumerate(parts[:6])))
    run("sh", "dfi", "comp", cwd=temp)
    print("還原後一模一樣：", (temp / "original.dat").read_bytes() == original)

p = 1 / 256  # 亂數檔裡，每個 byte 剛好是 5 的機率。一段多長是幾何分布
bits = -math.log2(p) - (1 - p) / p * math.log2(1 - p)
print(f"\n== 要自己記每一段多長：平均最少 {bits:.2f} bit，丟掉一個 5 只省 8 bit")
```

還原用的那段 shell 程式，照的是 2001 年原本那個人的作法：<https://www.patrickcraig.co.uk/other/compression.htm>
