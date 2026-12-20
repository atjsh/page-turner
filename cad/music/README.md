# Music

[Play theme.wav](../media/theme.wav) · [Score](score/) · [Sample credits](CREDITS.md)

20 s · 135 BPM · 48 kHz · 24-bit stereo

## Rebuild

From the repository root with Python 3.12 and FFmpeg on PATH.

```sh
music=cad/music
git submodule update --init -- "$music/instruments"
work=$(mktemp -d)
python3.12 -m venv "$work/venv"
py="$work/venv/bin/python"
"$py" -m pip install -r "$music/requirements.txt"
"$py" "$music/render.py" "$work/theme.wav"
"$py" "$music/verify.py" cad/media/theme.wav --rebuild
```

## [Key presses](../film/timing.py)

| Key | Frame | Seconds |
| --- | ---: | ---: |
| Left | 240 | 10.000 |
| Right | 293 | 12.208 |
| Left | 341 | 14.208 |
| Right | 363 | 15.125 |
