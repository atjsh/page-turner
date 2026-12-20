# Film

[Watch](../media/film.mp4) · [Score](../music/README.md)

20 s · 1280 × 720 · 24 fps · Stereo AAC · [Key timing](timing.py)

The three opening shots each last three beats at 135 BPM. The close-ups start on beats 20, 25 and 30, counting from zero. Each key travels 2.8 mm and bottoms out on a piano accent. The three finishes return on beat 36 and come to rest on beat 44.

The edit interpolates only the slow camera moves in the lineup shots. Each distinct key pose is rendered in Blender. The check compares all 480 decoded frames with the edit and compares the decoded stereo track with the master.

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
ffmpeg -i "$work/frames/0469.png" -vf scale=1280:720 "$work/film-poster.png"
```
