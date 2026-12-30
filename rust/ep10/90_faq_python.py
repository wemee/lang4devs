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
