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
