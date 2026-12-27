def multiply(a, b):
    return a * b

def greet(name: str) -> str:
    return f"Welcome, {name}"

profile = {"name": "Ashwin", "age": 22, "height": 178.5}
squares = [n * n for n in range(6) if n % 2 == 0]

print(greet("Ashwin"))
print(profile["height"])
print(len(profile))
print(squares)
print(multiply(sum(squares), 2))
