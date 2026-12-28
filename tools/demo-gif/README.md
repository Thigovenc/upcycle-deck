# demo-gif

Renders the animation used at the top of the main README.

```bash
pip install cairocffi
python3 make_demo_gif.py frames
ffmpeg -framerate 15 -i frames/f%04d.png \
  -vf "scale=800:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=128:stats_mode=diff[p];[b][p]paletteuse=dither=sierra2_4a:diff_mode=rectangle" \
  -loop 0 ../../docs/assets/demo.gif
```

Fonts: Archivo Black, DejaVu Sans Mono and Inter.
