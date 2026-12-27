for n in range(6):
    match n:
        case 0 | 1:
            print("small")
        case 2 | 3 if n > 2:
            print("three")
        case _:
            print("other")
