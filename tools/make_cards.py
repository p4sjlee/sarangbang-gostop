#!/usr/bin/env python3
"""화투 앞면 48장을 위키미디어 공용의 SVG 에서 144x224 로 변환해 assets/cards.bin 으로 묶는다.
그림: Spenĉjo, CC BY-SA 4.0, https://commons.wikimedia.org/wiki/Category:SVG_Hwatu
Inkscape 와 Pillow 가 필요하다. 작업폴더에 이미 있는 SVG 는 다시 받지 않는다.

  python3 tools/make_cards.py [작업폴더]

형식: [색 수 n][RGBA 팔레트 n개][(반복 횟수 u8, 색 번호 u8)...], 48장 순서대로
"""
import concurrent.futures
import pathlib
import subprocess
import sys
import urllib.request

from PIL import Image

W, H = 144, 224  # src/cards.rs 의 TW, TH 와 같아야 한다
BIG = 4
ALPHAS = 16  # 둥근 모서리에 쓰는 투명도 단계
ROOT = pathlib.Path(__file__).resolve().parent.parent
WORK = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else ROOT / "target/cards")
URL = "https://commons.wikimedia.org/wiki/Special:FilePath/"

# src/game.rs 의 kind() 와 같은 순서
PLAIN = ["Tane", "Tanzaku", "Kasu_1", "Kasu_2"]
MONTHS = {
    "January": ["Hikari", "Tanzaku", "Kasu_1", "Kasu_2"],
    "February": PLAIN,
    "March": ["Hikari", "Tanzaku", "Kasu_1", "Kasu_2"],
    "April": ["Tane", "Tanzaku", "Kasu_1", "Kasu_2"],
    "May": PLAIN,
    "June": PLAIN,
    "July": PLAIN,
    "August": ["Hikari", "Tane", "Kasu_1", "Kasu_2"],
    "September": PLAIN,
    "October": PLAIN,
    "November": ["Hikari", "Kasu_2", "Kasu_1", "Kasu_3"],  # 둘째가 쌍피
    "December": ["Hikari", "Tane", "Tanzaku", "Kasu"],
}
NAMES = [f"Hwatu_{m}_{k}" for m, kinds in MONTHS.items() for k in kinds]


def render(name):
    svg, png = WORK / f"{name}.svg", WORK / f"{name}.png"
    if not svg.exists():
        req = urllib.request.Request(URL + svg.name, headers={"User-Agent": "make-cards/1.0"})
        svg.write_bytes(urllib.request.urlopen(req, timeout=60).read())
    subprocess.run(["inkscape", svg, "-w", str(W * BIG), "-h", str(H * BIG), "-o", png],
                   check=True, capture_output=True)
    return Image.open(png).convert("RGBA").resize((W, H), Image.BOX)


WORK.mkdir(parents=True, exist_ok=True)
with concurrent.futures.ThreadPoolExecutor(4) as pool:
    cards = list(pool.map(render, NAMES))
sheet = Image.new("RGBA", (W, H * len(cards)))
for i, card in enumerate(cards):
    sheet.paste(card, (0, i * H))

# 투명한 곳은 모두 바깥 테두리라 테두리 색 하나에 투명도만 달리한다
edge = cards[0].getpixel((W // 2, 3))[:3]
alpha = sheet.getchannel("A")
flat = Image.new("RGB", sheet.size, edge)
flat.paste(sheet.convert("RGB"), mask=alpha.point(lambda a: 255 * (a == 255)))
colors = flat.quantize(255 - ALPHAS, Image.Quantize.MEDIANCUT, kmeans=3, dither=Image.Dither.NONE)
used = len(colors.getcolors())
rgb = colors.getpalette()[: used * 3]
palette = [(*rgb[i * 3:i * 3 + 3], 255) for i in range(used)]
palette += [(*edge, round(255 * i / ALPHAS)) for i in range(ALPHAS)]
px = [c if a == 255 else used + min(a * ALPHAS // 255, ALPHAS - 1)
      for c, a in zip(colors.tobytes(), alpha.tobytes())]

out = bytearray([len(palette)]) + bytes(v for c in palette for v in c)
i = 0
while i < len(px):
    n = 1
    while n < 255 and i + n < len(px) and px[i + n] == px[i]:
        n += 1
    out += bytes([n, px[i]])
    i += n
(ROOT / "assets/cards.bin").write_bytes(out)
print(f"{len(cards)}장, {len(palette)}색, 테두리 {edge}, {len(out)}바이트")
