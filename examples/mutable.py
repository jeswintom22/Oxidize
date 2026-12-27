def add_bonus(points: list[int]) -> int:
    points.append(5)
    return sum(points)

scores = [12, 18, 20]
result = add_bonus(scores)

print(result)
print(scores)
