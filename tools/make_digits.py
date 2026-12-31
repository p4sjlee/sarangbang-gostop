#!/usr/bin/env python3
"""피 개수 배지에 쓰는 숫자 0~9 를 League Spartan(SIL OFL 1.1) 글꼴에서 뽑아 assets/digits.bin 으로 만든다.
  python3 tools/make_digits.py 글꼴파일
형식: 숫자마다 [너비 u8][너비 x HEIGHT 의 투명도]
"""
import pathlib
import sys

from PIL import Image, ImageDraw, ImageFont

HEIGHT = 36  # src/scenery.rs 의 DIGIT_H 와 같아야 한다
BIG = 8

font = ImageFont.truetype(sys.argv[1], 400)
try:
    font.set_variation_by_axes([650])
except OSError:
    pass  # 굵기가 고정된 글꼴
boxes = [font.getbbox(d) for d in "0123456789"]
top, bottom = min(b[1] for b in boxes), max(b[3] for b in boxes)
scale = (HEIGHT - 2) / (bottom - top)
out = b""
for d, (left, _, right, _) in zip("0123456789", boxes):
    w = round((right - left) * scale) + 2
    im = Image.new("L", (right - left + round(2 / scale), bottom - top + round(2 / scale)))
    ImageDraw.Draw(im).text((1 / scale - left, 1 / scale - top), d, 255, font)
    out += bytes([w]) + im.resize((w, HEIGHT), Image.LANCZOS).tobytes()
(pathlib.Path(__file__).resolve().parent.parent / "assets/digits.bin").write_bytes(out)
