# readme-images

Takes the pictures of the main README from the real editor and panel, with made-up data. Run it again when their look changes.

```bash
cd panel && pnpm build && cd ../agent/editor && pnpm build && cd ../..
pip install pillow
node tools/readme-images/capture.mjs frames        # needs Node 22 and Chrome; CHROME=<path> if it is elsewhere
python tools/readme-images/make_images.py frames   # docs/assets/pc.gif, phone.gif and theme-*.png
```

Delete `frames` afterwards. `mock.js` stands in for the agent, so nothing from your PC shows up.
