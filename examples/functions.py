def sum_even(values: list[int]) -> int:
    total = 0
    for value in values:
        if value % 2 == 0:
            total += value
    return total

numbers = [1, 2, 3, 4, 5, 6]
print(sum_even(numbers))
print(numbers)
