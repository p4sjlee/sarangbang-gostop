#!/usr/bin/env python3
"""프로그램 아이콘 packaging/sarangbang-gostop.png, sarangbang-gostop.ico 를 그린다. Pillow 가 필요하다.
초록 담요 위에 매화 패와 팔광 패를 겹쳐 놓은 그림. 바탕화면과 작업표시줄에서 달라 보이지 않도록 모든 크기에 같은 그림을 쓴다.

  python3 tools/make_icon.py
"""
import math
import pathlib

from PIL import Image, ImageChops, ImageDraw, ImageFilter

ROOT = pathlib.Path(__file__).resolve().parent.parent
N = 1024  # 이 크기로 그려서 줄인다
RED, INK, PAPER = (214, 32, 40, 255), (24, 20, 20, 255), (253, 246, 228, 255)
GOLD, PINK = (247, 196, 60, 255), (226, 50, 84, 255)


def rounded(size, radius):
    mask = Image.new("L", size)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, size[0] - 1, size[1] - 1), radius, fill=255)
    return mask


def felt():
    """가운데가 밝은 초록 담요"""
    glow = Image.radial_gradient("L").resize((N, N))
    img = Image.composite(Image.new("RGBA", (N, N), (8, 62, 44, 255)), Image.new("RGBA", (N, N), (34, 142, 92, 255)), glow)
    img.putalpha(rounded((N, N), 210))
    return img


def card(w, h, edge, paint):
    """종이 테두리를 두른 패 한 장"""
    img = Image.new("RGBA", (w, h), PAPER)
    face = Image.new("RGBA", (w - 2 * edge, h - 2 * edge))
    paint(ImageDraw.Draw(face), *face.size)
    img.paste(face, (edge, edge), rounded(face.size, edge))
    img.putalpha(rounded((w, h), edge * 2))
    return img


def disc(d, x, y, r, c):
    d.ellipse((x - r, y - r, x + r, y + r), fill=c)


def moon(d, w, h):
    """팔광: 붉은 하늘, 보름달, 검은 산"""
    d.rectangle((0, 0, w, h), fill=RED)
    disc(d, w * 0.5, h * 0.34, w * 0.34, (255, 255, 255, 255))
    d.ellipse((-w * 0.45, h * 0.62, w * 1.45, h * 1.7), fill=INK)


def plum(d, w, h):
    """매화: 가지와 꽃 두 송이"""
    d.rectangle((0, 0, w, h), fill=(255, 226, 150, 255))
    d.line([(w * 0.1, h), (w * 0.3, h * 0.6), (w * 0.22, h * 0.3), (w * 0.6, 0)], fill=INK, width=int(w * 0.08), joint="curve")
    for cx, cy, r in ((w * 0.36, h * 0.24, w * 0.3), (w * 0.22, h * 0.66, w * 0.22)):
        for k in range(5):
            a = math.radians(72 * k - 90)
            disc(d, cx + math.cos(a) * r * 0.6, cy + math.sin(a) * r * 0.6, r * 0.46, PINK)
        disc(d, cx, cy, r * 0.32, GOLD)


def lay(base, piece, cx, cy, angle):
    """그림자를 깔고 기울여 놓는다"""
    layer = Image.new("RGBA", base.size)
    turned = piece.rotate(angle, Image.BICUBIC, expand=True)
    layer.paste(turned, (int(cx - turned.width / 2), int(cy - turned.height / 2)))
    shade = ImageChops.offset(layer.getchannel("A"), 0, 22).filter(ImageFilter.GaussianBlur(20)).point(lambda a: a * 0.5)
    dark = Image.new("RGBA", base.size, (0, 20, 10, 255))
    dark.putalpha(shade)
    clip = base.getchannel("A")
    out = Image.alpha_composite(Image.alpha_composite(base, dark), layer)
    out.putalpha(clip)
    return out


def icon():
    img = lay(felt(), card(430, 680, 26, plum), 350, 510, 14)
    return lay(img, card(470, 744, 28, moon), 610, 520, -9)


def fit(img, s):
    return img.convert("RGBa").resize((s, s), Image.LANCZOS).convert("RGBA")


art = icon()
fit(art, 256).save(ROOT / "packaging/sarangbang-gostop.png", optimize=True)
sizes = [16, 20, 24, 32, 40, 48, 64, 128, 256]
images = [fit(art, s) for s in sizes]
images[-1].save(ROOT / "packaging/sarangbang-gostop.ico", sizes=[(s, s) for s in sizes], append_images=images[:-1])
