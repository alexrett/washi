#!/usr/bin/env python3
"""Draws the demo notes' picture: blue-and-white tiles, like Lisbon's azulejos."""
import math, sys
from PIL import Image, ImageDraw

S = 4  # supersampling
T = 200 * S
W, H = 6, 3
img = Image.new("RGB", (W * T, H * T), (247, 244, 236))
d = ImageDraw.Draw(img)
BLUE = (29, 64, 140)
LIGHT = (120, 160, 214)
for ty in range(H):
    for tx in range(W):
        x0, y0 = tx * T, ty * T
        cx, cy = x0 + T / 2, y0 + T / 2
        # corner quarter-circles join into rings across tiles
        for (px_, py_) in ((x0, y0), (x0 + T, y0), (x0, y0 + T), (x0 + T, y0 + T)):
            r = T * 0.32
            d.ellipse((px_ - r, py_ - r, px_ + r, py_ + r), outline=BLUE, width=10 * S)
            r2 = T * 0.18
            d.ellipse((px_ - r2, py_ - r2, px_ + r2, py_ + r2), fill=LIGHT)
        # center flower: eight petals
        for k in range(8):
            a = k * math.pi / 4
            ex, ey = cx + math.cos(a) * T * 0.17, cy + math.sin(a) * T * 0.17
            r = T * 0.075
            d.ellipse((ex - r, ey - r, ex + r, ey + r), fill=BLUE)
        r = T * 0.07
        d.ellipse((cx - r, cy - r, cx + r, cy + r), fill=(247, 244, 236), outline=BLUE, width=5 * S)
        # diamond frame
        k = T * 0.36
        d.polygon([(cx, cy - k), (cx + k, cy), (cx, cy + k), (cx - k, cy)], outline=BLUE, width=4 * S)
        d.rectangle((x0, y0, x0 + T, y0 + T), outline=(210, 214, 222), width=2 * S)
img = img.resize((W * 200, H * 200), Image.LANCZOS)
img.save(sys.argv[1], optimize=True)
