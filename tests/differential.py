"""Only fixed, reviewed programs and deterministic numeric cases. No user input."""
import json
import os
from pathlib import Path
import random
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
EXE = '.exe' if os.name == 'nt' else ''
CLI = ROOT / ('target/debug/oxidize' + EXE)
CASES = {
    'bindings': """a, b = 3, 7
a, b = b, a
print(a, b, ~a, a ^ b, a | b, a & b)
a //= 2
b **= 2
print(a,b)
print(1 in [1, 2], 'b' not in 'ace', 'x' in {'x': 9})
print([n for n in range(10) if n % 2 == 0 if n > 2])
a /= 2
print(a)
""",
    'recursion': """def fact(n):
    if n <= 1:
        return 1
    return n * fact(n-1)

def fib(n: int) -> int:
    if n < 2:
        return n
    else:
        return fib(n-1) + fib(n-2)

def compute(x):
    y = fact(x)
    return y + fib(x)

print(fact(5),fib(8),compute(6))
""",
    'aliases': """a = [10,20,30]
b = a
b[0] = 99
print(a)
c = a
a[-1] = b[0] + 1
b.append(6)
print(a,b,c)
d = a[:]
d[2] = 3
print(a,d)
""",
    'slices': """word = 'a\u03b2\U0001f680z'
print(len(word), word[0], word[-2], word[::-1], word[::2], word[-3:])
print(word[:-1:-1], word[10:-10:-2], word[1:1])
values = [1,2,3,4,5]
print(values[1::2], values[-1], values[::-1], values[:-1:-1])
print([1,'Rust',True][::-1])
print(''[::-1], [][:])
""",
    'loops': """for letter in range(5, -2, -3):
    print(letter)
else:
    print(letter)
print(letter)
x = 100
for x in range(3):
    print(x)
else:
    print(x)
print(x)
for x in range(0):
    print('never')
else:
    print(x)
for n in range(10,-1,-2):
    for i in range(3):
        if i == 1:
            break
    else:
        print('bad')
    print(n)
else:
    print('done')
while x:
    x -= 1
else:
    print(x)
while True:
    break
else:
    print('bad')
print([i*i for i in range(-4,6,2) if i])
""",
    'native': """marks = {'Ali': 3, 'Mike': 8}
print(marks['Ali'] * 2, marks)
""",
    'expressions': """x = 0
print(x != 0 and 10 / x > 2, True or False)
print(10 == 10.0, 9007199254740993 > 9007199254740992.0)
print(1.2 < 2 < 3.5 <= 4)
print(0 > 1 > [3][5])
print(True + True, False + 5, True * 10)
print(0 or 3, 2 and 5, 'a' or 'b')
if 5 and not 0:
    print('Rust' * 3, 2 * 'go', 'x' * -2)
print([1,2] + [3,4], 2**10)
x = 'Oxidise'
print(x)
x = 3.14
print(x)
""",
    'maps': """scores = {'z': 1, 'a': 2, 'z': 95}
print(scores['z'] + 2, len(scores))
print(scores)
print({'x': 'yes', 'y': 'no'})
print({'x': True, 'y': False})
print({'x': 1.5, 'y': 2.0})
print({'x': 'before', 'other': True, 'x': 3})
print({'x': 4, 'x': 2}['x'])
""",
}

rng = random.Random(42)
CASES['arguments'] = """def scale(x: int, /, factor: int = 2, *, offset: int = 1) -> int:
    return x * factor + offset

def greeting(name: str = 'Ashwin') -> str:
    return 'Hello ' + name

print(scale(3), scale(3, offset=4), scale(3, offset=5, factor=4))
print(greeting(), greeting(name='Rust'))
"""
CASES['builtins'] = """xs = [3, -2, 0, 8, 3]
print(abs(-7), abs(-2.5), min(9, 2, 4), max(1.5, 3.0, 2.0))
print(min(xs), max(xs), sorted(xs), list(reversed(xs)))
print(all(xs), any(xs), all([]), any([]))
"""
CASES['sets'] = """a = {3, 1, 3, 2}
b = set([2, 4])
c = frozenset(a)
print(sorted(a), sorted(b), sorted(c), len(a))
print(2 in a, 4 not in a)
print(sorted(a | b), sorted(a & b), sorted(a - b), sorted(a ^ b))
"""
CASES['match'] = """for n in range(6):
    match n:
        case 0 | 1:
            print('small')
        case 2 | 3 if n > 2:
            print('three')
        case _:
            print('other')
"""
CASES['signed'] = ''.join(f"print({x} // {y}, {x} % {y})\n"
    for x,y in [(rng.randrange(-300,301),rng.choice([-7,-3,-1,1,3,7])) for _ in range(64)])

def run(args):
    output = subprocess.run(args, capture_output=True, encoding='utf8', timeout=30)
    if output.returncode:
        raise RuntimeError(output.stderr[:2000])
    return output.stdout

def check(name, source, temp):
    py, rs, binary = temp/'case.py', temp/'case.rs', temp/('case'+EXE)
    py.write_text(source, encoding='utf8')
    translation = json.loads(run([CLI, py, '--json']))
    if name == 'native':
        assert 'PyDict' not in translation['rust'] and 'PyValue' not in translation['rust']
    rs.write_text(translation['rust'], encoding='utf8')
    run(['rustfmt','--edition','2021',rs])
    run(['rustc','--edition=2021',rs,'-o',binary])
    expected = run([sys.executable,'-I','-X','utf8',py])
    actual = run([binary])
    assert actual == expected, (name, expected, actual)
    assert translation['prediction'] == expected, (name, expected, translation['prediction'])
    print(name, 'OK',len(expected.splitlines()),'lines')

if __name__ == '__main__':
    with tempfile.TemporaryDirectory() as folder:
        for name, source in CASES.items():
            check(name,source,Path(folder))
