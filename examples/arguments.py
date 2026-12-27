def scale(x: int, /, factor: int = 2, *, offset: int = 1) -> int:
    return x * factor + offset

print(scale(3), scale(3, offset=4), scale(3, offset=5, factor=4))
