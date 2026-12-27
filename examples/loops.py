scores = [12, 18, 20]
total = 0

for score in scores:
    if score >= 18:
        total += score

while total < 40:
    total += 1

print(f"Total: {total}")
print("Even", total % 2 == 0)
