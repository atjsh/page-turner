"""Initial connection assumptions shared by the pulse and daily charge models."""

# Initial interval and flat pulse width in ms. Both ramps take 3 us each.
LINKS = {
    "reading": (30, 0.75),
    "retry": (30, 0.75),
    "busy": (15, 1.5),
    "short": (7.5, 0.75),
    "granted": (50, 1.5),
    "refused": (7.5, 0.75),
}


def initial(link):
    period, width = LINKS[link]
    # Include the observed 5.054 s and 5.399 s delays for the two granted links.
    window = {"short": 5100, "granted": 5500, "refused": 5500}.get(link, 5000)
    return period, width, int(window // period) + 1


def failed_attempt(link):
    """Optional early disconnect and new advertising train, before the successful attempt.

    Each record contains label, period in ms, flat width in ms and event count.
    """
    return (("drop", 7.5, 0.75, 134), ("again", 100, 3, 10)) if link == "retry" else ()
