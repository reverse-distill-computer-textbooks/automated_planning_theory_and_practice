import sys
from collections import deque

# Collect sheets, fold them, and place an optional label. Bits are monotone.
ACTIONS = ((0, 1), (1, 2), (1, 4), (6, 8))

def search(start, goal, backward=False):
    todo = deque([(goal if backward else start, 0)])
    seen = {todo[0][0]}
    while todo:
        mask, depth = todo.popleft()
        target = start if backward else mask
        need = mask if backward else goal
        if target & need == need:
            return depth
        for pre, add in ACTIONS:
            if backward:
                if not mask & add:
                    continue
                nxt = (mask & ~add) | pre
            else:
                if mask & pre != pre:
                    continue
                nxt = mask | add
            if nxt not in seen:
                seen.add(nxt)
                todo.append((nxt, depth + 1))
    return None

def feasible(edges):
    # x[v] - x[u] <= bound. Zero initialization represents a super-source.
    d = [0] * 3
    for _ in range(3):
        changed = False
        for u, v, bound in edges:
            if d[v] > d[u] + bound:
                d[v] = d[u] + bound
                changed = True
        if not changed:
            return True
    return False

def constraints(p, q, deadline):
    # Time zero, fold complete, label complete. Each duration is fixed.
    return [(0, 1, p), (1, 0, -p), (1, 2, q), (2, 1, -q), (0, 2, deadline)]

def brute(start, goal):
    from itertools import product
    for length in range(5):
        for sequence in product(ACTIONS, repeat=length):
            mask = start
            for pre, add in sequence:
                if mask & pre != pre:
                    break
                mask |= add
            else:
                if mask & goal == goal:
                    return length
    return None

def test():
    for start in range(16):
        for goal in range(16):
            assert search(start, goal) == search(start, goal, True) == brute(start, goal)
    for p in range(5):
        for q in range(5):
            for deadline in range(10):
                oracle = any(x == p and y - x == q and y <= deadline
                             for x in range(9) for y in range(9))
                assert feasible(constraints(p, q, deadline)) == oracle
    print("256 planning comparisons; 250 temporal comparisons")

if __name__ == "__main__":
    if "--test" in sys.argv:
        test()
    else:
        print(f"Paper-kit steps: forward={search(0, 8)}, backward={search(0, 8, True)}")
        print("Craft schedule: deadline 5 feasible; deadline 4 infeasible")
        assert feasible(constraints(2, 3, 5)) and not feasible(constraints(2, 3, 4))
