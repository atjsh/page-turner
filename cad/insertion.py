from single import build, shift, switch_names


def sequence(parts):
    caps = ["Left plateau", "Right plateau"]
    nuts = ["M2 nut 0", "M2 nut 1"]
    screws = ["M2 screw 0", "M2 screw 1"]
    base = ["Base", "Foot 0", "Foot 1", "Pressure pad"]
    base.extend(n for n in parts if n.startswith("Shim "))
    switches = [f"{name} {i}" for name in switch_names for i in range(2)]
    steps = [
        (1, nuts),
        (1, ["Switch plate"]),
        (1, switches),
        (-1, ["Slider"]),
        (-1, ["Collar"]),
        (1, caps),
        (-1, ["Cell insulation"]),
        (-1, ["CR2032"]),
        (-1, base),
        (-1, screws),
    ]
    board = sorted(set(parts).difference(["Sleeve"], *(group for _, group in steps)))
    assert {"Board", "Radio", "USB", "Switch body", "BT1", "BT2"} <= set(board)
    steps.insert(1, (-1, board))
    return steps


def check(parts):
    fixed = {"Sleeve"}
    tests = 0
    for direction, group in sequence(parts):
        assert not fixed.intersection(group)
        for name in group:
            moving = parts[name]
            a = moving.bounding_box()
            for other in sorted(fixed):
                obstacle = parts[other]
                b = obstacle.bounding_box()
                if any(a[j + 3] <= b[j] or b[j + 3] <= a[j] for j in range(2)):
                    continue
                for step in range(201):
                    dz = direction * step / 10
                    if a[5] + dz <= b[2] or b[5] <= a[2] + dz:
                        continue
                    tests += 1
                    volume = (shift(moving, z=dz) ^ obstacle).volume()
                    assert volume < 0.0001, (name, other, dz, volume)
        fixed.update(group)
        print("Key side" if direction == 1 else "Base side", ", ".join(group))
    assert fixed == set(parts)
    print(len(parts), "solids,", tests, "overlapping bounding boxes tested")


if __name__ == "__main__":
    check({name: obj for name, (obj, _) in build("squircle").items()})
