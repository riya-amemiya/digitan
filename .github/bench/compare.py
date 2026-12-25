import subprocess
import sys

base, head, rounds = sys.argv[1], sys.argv[2], int(sys.argv[3])

UNITS = {"ns": 1.0, "us": 1e3, "ms": 1e6}


def nanos(cell):
    number, unit = cell.split()
    return float(number) * UNITS[unit]


def show(value):
    if value is None:
        return "-"
    for unit in ("ms", "us"):
        if value >= UNITS[unit]:
            return f"{value / UNITS[unit]:.2f} {unit}"
    return f"{value:.1f} ns"


def speed(slow, fast):
    return "-" if slow is None or fast is None else f"{slow / fast:.2f}"


def keep(best, name, side, value):
    row = best.setdefault(name, {})
    row[side] = min(value, row.get(side, value))


best = {}
for turn in range(rounds):
    sides = [("base", base), ("head", head)]
    if turn % 2:
        sides.reverse()
    for side, path in sides:
        out = subprocess.run([path], check=True, capture_output=True, text=True).stdout
        for line in out.splitlines()[2:]:
            name, ours, theirs, _ = (cell.strip() for cell in line.strip("|").split("|"))
            keep(best, name, side, nanos(ours))
            keep(best, name, "num-bigint", nanos(theirs))

print(f"Best of {rounds} runs of each side, run in turn. Above 1 means the head is faster.")
print()
print("| Operation | base | head | num-bigint | base / head | num-bigint / head |")
print("| --- | ---: | ---: | ---: | ---: | ---: |")
for name, row in best.items():
    old, new, other = row.get("base"), row.get("head"), row.get("num-bigint")
    cells = [name, show(old), show(new), show(other), speed(old, new), speed(other, new)]
    print(f"| {' | '.join(cells)} |")
