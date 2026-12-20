# Film

[Watch](../media/film.mp4) · [Piano theme](../media/theme.wav) · [Score](../music/README.md) · [Credits](../music/CREDITS.md)

20 s · 1280 × 720 · 24 fps · Stereo AAC · [Key timing](timing.py)

## Rebuild

Run from `cad/` with Blender 5.3.1, Python 3.12 and FFmpeg on PATH.

```sh
work=$(mktemp -d)
python3.12 -m venv "$work/venv"
py="$work/venv/bin/python"
"$py" -m pip install numpy soundfile opencv-python-headless
blender -b --factory-startup --python-exit-code 1 -P film/render.py -- "$work/frames" --selected
"$py" film/edit.py "$work/frames" media/theme.wav "$work/film.mp4"
"$py" film/check.py "$work/film.mp4" "$work/frames" media/theme.wav
ffmpeg -i "$work/frames/0456.png" -vf scale=1280:720 "$work/film-poster.png"
```
