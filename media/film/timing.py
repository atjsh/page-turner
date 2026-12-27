"""The film's one clock and picture size. Every other script reads them here."""

FPS = 60
SIZE = 854, 480
DRAWN = 2  # frames are rendered this much larger and shrunk, for smooth edges
SECONDS = 20
END = FPS * SECONDS

# The story is written in marks, 24 to a second. Frames fall between them.
MARKS = 24
CUTS = {"lift": 0, "reader": 47, "canyon": 153, "laptop": 279}
PRESSES = (128, "right"), (256, "right"), (363, "left")
REST = 458  # from here on the picture is the first one again

# Accents of the music, as frames with the key they were played for.
HITS = tuple(
    (at * FPS / MARKS, key) for at, key in ((240, 0), (293, 1), (341, 0), (363, 1))
)


def mark(frame):
    return frame * MARKS / FPS


def frames(start, stop):
    """Frames from one mark up to, not including, another."""
    return [n for n in range(END) if start <= mark(n) < stop]
