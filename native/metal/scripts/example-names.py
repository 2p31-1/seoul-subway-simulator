#!/usr/bin/env python3
"""보기 프리셋 docs/metal-parity/example.railmarks를 만든다. 회사도 마크도 지어낸 것이다. Pillow가 필요하다."""
import base64, io, json, math
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

FINE = 4
FACE = '/System/Library/Fonts/Helvetica.ttc'


def png(image):
    out = io.BytesIO()
    image.resize([v // FINE for v in image.size], Image.LANCZOS).save(out, 'PNG', optimize=True)
    return base64.b64encode(out.getvalue()).decode()


def canvas(w, h):
    image = Image.new('RGBA', (w * FINE, h * FINE))
    return image, ImageDraw.Draw(image)


def ray(draw, x, y, r, ink):
    """한빛: 여덟 갈래로 퍼지는 빛."""
    for k in range(8):
        a = k * math.pi / 4
        for spread, at in [(0.2, 0.96)]:
            tip = [(x + at * r * math.cos(a + s), y + at * r * math.sin(a + s)) for s in (-spread, spread)]
            root = [(x + 0.48 * r * math.cos(a + s), y + 0.48 * r * math.sin(a + s)) for s in (spread, -spread)]
            draw.polygon(tip + root, fill=ink)
    draw.ellipse([x - 0.34 * r, y - 0.34 * r, x + 0.34 * r, y + 0.34 * r], fill=ink)


def peak(draw, x, y, r, ink):
    """가온: 가운데가 솟은 세 기둥."""
    for k, top in [(-1, -0.2), (0, -0.9), (1, -0.2)]:
        u = x + k * 0.6 * r
        draw.polygon([(u - 0.22 * r, y + 0.8 * r), (u - 0.22 * r, y + (top + 0.25) * r), (u, y + top * r),
                      (u + 0.22 * r, y + (top + 0.25) * r), (u + 0.22 * r, y + 0.8 * r)], fill=ink)


def marks(sign, word, ink, pale):
    out = {}
    for slot, colour in [('symbol', ink), ('symbolOnDark', pale)]:
        image, draw = canvas(256, 256)
        sign(draw, 128 * FINE, 128 * FINE, 124 * FINE, colour)
        out[slot] = png(image)
    for slot, colour in [('word', ink), ('wordOnDark', pale)]:
        font = ImageFont.truetype(FACE, 120 * FINE, index=1)
        width = int(font.getlength(word)) // FINE
        image, draw = canvas(170 + width, 160)
        sign(draw, 78 * FINE, 80 * FINE, 72 * FINE, colour)
        draw.text((164 * FINE, 80 * FINE), word, font=font, fill=colour, anchor='lm')
        out[slot] = png(image)
    return out


book = {'format': 'railmarks', 'version': 1, 'name': '한빛과 가온(보기)', 'operators': {
    'city': {'ko': '한빛도시철도', 'en': 'Hanbit City Rail', 'marks': marks(ray, 'Hanbit', '#7a2f8f', '#ffffff')},
    'rail': {'ko': '가온철도', 'en': 'Gaon Rail', 'marks': marks(peak, 'GAON', '#0c6b58', '#f4f7ee')},
}}
path = Path(__file__).resolve().parents[3] / 'docs/metal-parity/example.railmarks'
path.write_text(json.dumps(book, ensure_ascii=False, indent=1) + '\n')
print(path.name, path.stat().st_size)
