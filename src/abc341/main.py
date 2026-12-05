import math
import random as rnd


h = 500
w = 500
n = 500
t = []
for a in range(500):
    c = rnd.randint(1, 4)
    if c == 1:
        t.append("L")
    elif c == 2:
        t.append("R")
    elif c == 3:
        t.append("U")
    else:
        t.append("D")

s = [["." for _ in range(500)] for _ in range(500)]

print(f"{h} {w} {n}")
print("".join(t))
for i in range(500):
    print("".join(s[i]))
