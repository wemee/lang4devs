# 第 2 集：能不能寫一支程式，檢查別的程式會不會跑不完？

影片裡的程式都在這裡，可以自己跑。

## 1. 搗蛋鬼

檢查員不管回答會停還是不會停，都是錯的。後面順便印出開場那支程式從 26、27、28 開始各走幾步、最高到多少。

```
python3 搗蛋鬼.py
```

```python
"""搗蛋鬼：不管檢查員怎麼說，都跟他唱反調。後面是開場那支程式從 26、27、28 開始各走幾步、最高到多少。"""
import subprocess, sys
CODE = '''
def will_halt(program):   # 檢查員：這裡換成任何寫法都一樣
    return {answer}
def troll():
    if will_halt(troll):
        while True: pass  # 你說我會停，我就跑個沒完
    print("停了")          # 你說我不會停，我馬上停
troll()
'''
for answer in (True, False):
    try:
        out = subprocess.run([sys.executable, "-c", CODE.format(answer=answer)], capture_output=True, text=True, timeout=3).stdout.strip()
    except subprocess.TimeoutExpired:
        out = "跑了 3 秒還沒停"
    print(f"檢查員說會停：{answer}　→　{out}")
def collatz(n):
    steps = top = 0
    while n != 1:
        n = n // 2 if n % 2 == 0 else 3 * n + 1
        steps += 1; top = max(top, n)
    return steps, top
for n in (26, 27, 28): print(n, collatz(n))
```

```text
檢查員說會停：True　→　跑了 3 秒還沒停
檢查員說會停：False　→　停了
26 (10, 40)
27 (111, 9232)
28 (18, 52)
```

## 2. 交給 Linux 核心檢查

只交給核心檢查，不會真的執行。用 Docker 在小容器裡跑，跑完自動刪掉：

```
docker run --rm --network none --cap-drop ALL --cap-add BPF --cap-add PERFMON --cap-add NET_ADMIN \
  --security-opt seccomp=unconfined -v "$PWD/ebpf.py:/ebpf.py:ro" python:3.12-slim-bookworm python3 /ebpf.py
```

```python
"""把影片裡的小程式交給 Linux 核心，看它收不收。只交給它檢查，不會真的執行。需要 CAP_BPF，在用完就丟的容器裡跑。"""
import ctypes, os, platform, re, struct, time
libc = ctypes.CDLL(None, use_errno=True)
NR = {"aarch64": 280, "x86_64": 321}[platform.machine()]
def i(op, dst=0, src=0, off=0, imm=0): return struct.pack("<BBhi", op, dst | src << 4, off, imm)
MOV, MOVX, MOV32X, ADD, MUL, AND, RSH, JA, JEQ, JLT, JGT, CALL, EXIT = 0xb7, 0xbf, 0xbc, 0x07, 0x27, 0x57, 0x77, 0x05, 0x15, 0xa5, 0x25, 0x85, 0x95
PROGRAMS = {
    "數到 100 就停": [i(MOV), i(ADD, imm=1), i(JLT, off=-2, imm=100), i(EXIT)],
    "永遠不會停": [i(MOV), i(JEQ, off=-1, imm=0), i(EXIT)],
    "開場那支：偶數除以 2，奇數乘 3 加 1，到 1 就停": [
        i(CALL, imm=7), i(MOV32X, 0, 0), i(JEQ, off=9, imm=0),       # 隨機一個 32-bit 的數，0 就直接結束
        i(JEQ, off=8, imm=1), i(MOVX, 1, 0), i(AND, 1, imm=1), i(JEQ, 1, off=3, imm=0),
        i(MUL, imm=3), i(ADD, imm=1), i(JA, off=-7), i(RSH, imm=1), i(JA, off=-9), i(MOV), i(EXIT)],
}


def capped(most):
    """開場那支，多一個計步器：走滿 most 步就結束，所以一定會停"""
    return [i(CALL, imm=7), i(MOV32X, 0, 0), i(MOV, 6), i(JEQ, off=11, imm=0),
            i(JEQ, off=10, imm=1), i(ADD, 6, imm=1), i(JGT, 6, off=8, imm=most), i(MOVX, 1, 0), i(AND, 1, imm=1), i(JEQ, 1, off=3, imm=0),
            i(MUL, imm=3), i(ADD, imm=1), i(JA, off=-10), i(RSH, imm=1), i(JA, off=-12), i(MOV), i(EXIT)]


def check(code):
    """交給核心檢查。回傳（收不收、花幾秒、核心說的話）"""
    raw = ctypes.create_string_buffer(b"".join(code)); lic = ctypes.create_string_buffer(b"GPL")
    log = ctypes.create_string_buffer(1 << 26)
    attr = struct.pack("<IIQQIIQII", 1, len(code), ctypes.addressof(raw), ctypes.addressof(lic), 1, len(log), ctypes.addressof(log), 0, 0).ljust(144, b"\0")
    t = time.time(); fd = libc.syscall(NR, 5, ctypes.create_string_buffer(attr), 144); err = ctypes.get_errno()
    if fd >= 0: os.close(fd)
    return "收" if fd >= 0 else f"不收：{os.strerror(err)}", time.time() - t, log.value.decode(errors="replace").strip().split("\n")


print("Linux", platform.release(), platform.machine())
for name, code in PROGRAMS.items():
    answer, seconds, log = check(code)
    print(f"\n[{name}]", answer, f"{seconds:.2f} 秒"); print("   ", "\n    ".join(log[-4:]))
print("\n[開場那支，加上步數上限]")
for most in range(1, 21):
    answer, seconds, log = check(capped(most))
    print(f"最多 {most:2} 步　{answer}　檢查了 {int(re.search(r'processed (\d+)', log[-1])[1]):,} 個指令　{seconds:.2f} 秒" + (f"　{log[-2]}" if "不收" in answer else ""))
```

影片裡的結果。核心版本不同，數字可能不一樣：

```text
Linux 7.0.14-linuxkit aarch64

[數到 100 就停] 收 0.00 秒
    processed 202 insns (limit 1000000) max_states_per_insn 4 total_states 6 peak_states 6 mark_read 0

[永遠不會停] 不收：Invalid argument 0.00 秒
    infinite loop detected at insn 1
    cur state: R0=0 R1=ctx() R10=fp0
    old state: R0=P0 R1=ctx() R10=fp0
    processed 9 insns (limit 1000000) max_states_per_insn 0 total_states 1 peak_states 1 mark_read 0

[開場那支：偶數除以 2，奇數乘 3 加 1，到 1 就停] 不收：Invalid argument 0.00 秒
    infinite loop detected at insn 3
    cur state: R0=scalar() R1=1 R10=fp0
    old state: R0=scalar() R1=1 R10=fp0
    processed 172 insns (limit 1000000) max_states_per_insn 3 total_states 5 peak_states 5 mark_read 0

[開場那支，加上步數上限]
最多  1 步　收　檢查了 29 個指令　0.00 秒
最多  2 步　收　檢查了 63 個指令　0.00 秒
最多  3 步　收　檢查了 110 個指令　0.00 秒
最多  4 步　收　檢查了 180 個指令　0.00 秒
最多  5 步　收　檢查了 292 個指令　0.00 秒
最多  6 步　收　檢查了 434 個指令　0.00 秒
最多  7 步　收　檢查了 722 個指令　0.00 秒
最多  8 步　收　檢查了 1,144 個指令　0.00 秒
最多  9 步　收　檢查了 2,677 個指令　0.00 秒
最多 10 步　收　檢查了 3,694 個指令　0.00 秒
最多 11 步　收　檢查了 7,439 個指令　0.00 秒
最多 12 步　收　檢查了 18,302 個指令　0.01 秒
最多 13 步　收　檢查了 37,001 個指令　0.02 秒
最多 14 步　收　檢查了 69,789 個指令　0.04 秒
最多 15 步　收　檢查了 170,118 個指令　0.09 秒
最多 16 步　收　檢查了 286,544 個指令　0.15 秒
最多 17 步　收　檢查了 665,226 個指令　0.35 秒
最多 18 步　不收：Argument list too long　檢查了 1,000,001 個指令　0.53 秒　BPF program is too large. Processed 1000001 insn
最多 19 步　不收：Argument list too long　檢查了 1,000,001 個指令　0.53 秒　BPF program is too large. Processed 1000001 insn
最多 20 步　不收：Argument list too long　檢查了 1,000,001 個指令　0.53 秒　BPF program is too large. Processed 1000001 insn
```

照開場的三條規則，0 除以 2 還是 0，永遠不會停。所以送進核心的那支先處理了 0：收到 0 就直接結束。

## 3. 32-bit 的數字全部跑一次

1 到 4,294,967,295，每一個都會停。這支會吃滿 CPU，2 核心跑了 43 秒。

```c
// 32-bit 的每一個數字，照「偶數除以 2，奇數乘 3 加 1」走，是不是都會到 1。
// 只要走到比自己小的數字就可以停：比它小的前面都驗證過了。偶數第一步就變小，所以只跑奇數。
// gcc -O3 全部跑一次.c -o all && ./all 從第幾份 總共幾份
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
int main(int argc, char **argv) {
    uint64_t part = atoi(argv[1]), parts = atoi(argv[2]), top = 1, at = 1, count = 0;
    for (uint64_t n = 3 + 2 * part; n < (1ULL << 32); n += 2 * parts) {
        uint64_t x = n;
        while (x >= n) {
            if (x & 1) {
                if (x > (UINT64_MAX - 1) / 3) { printf("%llu 超過 64-bit\n", (unsigned long long)n); return 1; }
                x = 3 * x + 1;
                if (x > top) { top = x; at = n; }
            } else x >>= 1;
        }
        count++;
    }
    printf("第 %llu 份：%llu 個奇數都會停。最高到 %llu（從 %llu 開始）\n", (unsigned long long)part, (unsigned long long)count, (unsigned long long)top, (unsigned long long)at);
}
```
