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
