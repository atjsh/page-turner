"""Generated interleavings against the actual C policy, independent of Zephyr timing."""

import sys
from collections import deque
from ctypes import CDLL

from hypothesis import given, settings
from hypothesis import strategies as st

policy = CDLL(sys.argv[1])
power = st.tuples(
    st.sampled_from([-1, 0, 1184, 1234, 1283, 1308, 1480, 4095]),
    st.sampled_from([-1, 1900, 2250, 2350, 2450, 2750, 3300]),
    st.booleans(),
)
event = st.one_of(
    st.sampled_from(["disconnected", "BLE", "USB", "suspend", "drain", "wake"]),
    st.tuples(st.integers(0, 2), st.booleans()),
    power,
)
runs = actions = 0


@settings(max_examples=500, deadline=None, derandomize=True)
@given(st.integers(0, 3), st.lists(event, min_size=5, max_size=64))
def events(start_held, trace):
    global runs, actions
    runs += 1
    actions += len(trace)
    policy.reset(False, False, start_held)
    held = {p for p in (0, 1) if start_held & (1 << p)}
    queue = deque()
    stopped = False
    link = "disconnected"
    generation = 1

    def active():
        return not stopped and link in ("USB", "BLE")

    def drain():
        while queue:
            pos, down, received = queue.popleft()
            expected = (
                active()
                and received == generation
                and pos < 2
                and down
                and pos not in held
            )
            result = policy.edge(pos, down, received, generation if active() else 0)
            assert result == expected
            if pos < 2:
                (held.add if down else held.discard)(pos)

    for item in trace:
        if item == "drain":
            drain()
        elif item == "wake":
            policy.reset(False, True, 0)
            generation += 1
            held.clear()
            queue.clear()
            stopped = False
            link = "USB"
        elif isinstance(item, str):
            generation += 1
            link = item
        elif len(item) == 2:
            queue.append((*item, generation if active() else 0))
        else:
            raw, rail, warning = item
            usb = link in ("USB", "suspend")
            result = policy.power(raw, rail, usb, warning)
            assert 0 <= result & 255 <= 100
            assert bool(result & 512) == (not stopped and bool(result & 256))
            if stopped or (not usb and (warning or 0 <= rail < 2250)):
                assert result & 256
            if usb and not stopped:
                assert not result & 256
            stopped = bool(result & 256)
        # No warm boot, intermittent link or held input may arm setup.
        assert policy.setup(link == "USB", 3) == 0
    drain()


@settings(max_examples=200, deadline=None, derandomize=True)
@given(st.booleans(), st.booleans(), st.integers(0, 3), power, st.integers(0, 3))
def recovery(cold, usb, held, sample, repeat):
    raw, rail, warning = sample
    policy.reset(cold, usb, held)
    policy.power(raw, rail, usb, warning)
    for _ in range(5):
        assert policy.setup(usb, 0) == 0
    for _ in range(19):
        assert policy.setup(usb, repeat) == 0
    action = policy.setup(usb, repeat)
    if action:
        assert cold and held == repeat
    if action == 1:
        assert held == 3 and not usb and not warning
        assert 2650 <= round(raw * 8300 / 4096) <= 3500 and rail >= 2400


events()
recovery()
if runs != 500 or actions < 2500:
    raise RuntimeError("Missing generated input coverage")
print(f"{runs} traces / {actions} events, 200 startup sequences")
