a = {3, 1, 3, 2}
b = set([2, 4])
c = frozenset(a)
print(sorted(a), sorted(b), sorted(c), len(a))
print(2 in a, 4 not in a)
print(sorted(a | b), sorted(a & b), sorted(a - b))
