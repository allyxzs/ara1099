#!/usr/bin/env python3
"""Generate print.png and demo.gif for ARA 1099 (PIL only, offline)."""
import os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2], 16) for i in (1, 3, 5))
LIME, CYAN = hx("#a3e635"), hx("#22d3ee")
def grad(d, x0, y0, x1, y1, r=14):
    for x in range(x0, x1):
        t = (x - x0) / max(1, x1 - x0)
        c = tuple(int(LIME[i] + (CYAN[i] - LIME[i]) * t) for i in range(3))
        d.line([(x, y0 + r), (x, y1 - r)], fill=c)
    d.rounded_rectangle([x0, y0, x1, y1], r, outline=(255, 255, 255, 60), width=2)

CARDS = [("1000", "Monitor de Rios", "Rios · Monitor"), ("1010", "Monitor de Oceanos", "Oceanos · Monitor"),
         ("1020", "Monitor de Qualidade do Ar", "Ar · Monitor"), ("1045", "Monitor de Água Potável", "Água · Monitor"),
         ("1065", "Monitor de Transporte Público", "Transporte · Monitor"), ("1075", "Monitor de Pontes", "Pontes · Monitor"),
         ("1085", "Monitor de Iluminação Pública", "Iluminação · Monitor"), ("1095", "Monitor de Agricultura Urbana", "Agricultura · Monitor"),
         ("1099", "Central Suprema Mundo Físico", "Hub da família")]
def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (7, 19, 13)); d = ImageDraw.Draw(img, "RGBA")
    d.ellipse([-220, -260, 460, 300], fill=LIME + (52,))
    d.ellipse([820, 430, 1400, 920], fill=CYAN + (44,))
    d.rounded_rectangle([48, 34, 300, 90], 28, fill=(255, 255, 255, 18), outline=(255, 255, 255, 45))
    d.text((74, 49), "ARA 1099 · Hub 10xx", font=font(24, True), fill=(236, 253, 245))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        if i == 0: grad(d, x, 34, x + 60, 90, 28)
        else: d.rounded_rectangle([x, 34, x + 60, 90], 28, fill=(255, 255, 255, 20))
        d.text((x + 15, 50), lab, font=font(20, True), fill=(5, 46, 22) if i == 0 else (217, 242, 227))
    d.text((52, 112), "Physical World Supreme Central", font=font(40, True), fill=(236, 253, 245))
    stats = [("99", "AGENTS"), ("20", "THEMES"), ("5+1", "ROLES + HUB"), (str(int(99 * min(1, 0.25 + t))), "SHOWN")]
    for i, (v, lab) in enumerate(stats):
        x = 48 + i * 282
        d.rounded_rectangle([x, 172, x + 262, 268], 24, fill=(255, 255, 255, 16), outline=(255, 255, 255, 45))
        d.text((x + 22, 186), v, font=font(46, True), fill=LIME if i % 2 == 0 else CYAN)
        d.text((x + 22, 240), lab, font=font(16, True), fill=(167, 196, 181))
    d.rounded_rectangle([48, 288, 760, 344], 28, fill=(0, 0, 0, 90), outline=(255, 255, 255, 55))
    d.text((76, 303), "Search name, function or number…", font=font(21), fill=(167, 196, 181))
    roles = ["All", "Monitor", "Guide", "Atlas", "Guardian", "Lab"]
    x = 48
    for i, lab in enumerate(roles):
        w = 34 + len(lab) * 13
        if i == 1: grad(d, x, 360, x + w, 404, 22)
        else: d.rounded_rectangle([x, 360, x + w, 404], 22, fill=(255, 255, 255, 18), outline=(255, 255, 255, 45))
        d.text((x + 17, 371), lab, font=font(18, True), fill=(5, 46, 22) if i == 1 else (217, 242, 227))
        x += w + 12
    shown = max(3, int(3 + 6 * t))
    for i, (num, name, tag) in enumerate(CARDS[:shown]):
        cx, cy = 48 + (i % 3) * 372, 428 + (i // 3) * 104
        d.rounded_rectangle([cx, cy, cx + 352, cy + 92], 20, fill=(255, 255, 255, 15), outline=(163, 230, 53, 150) if i == shown - 1 else (255, 255, 255, 40), width=2)
        d.text((cx + 18, cy + 12), num, font=font(28, True), fill=LIME)
        d.text((cx + 104, cy + 16), name[:30], font=font(18, True), fill=(236, 253, 245))
        d.text((cx + 104, cy + 48), tag, font=font(15), fill=CYAN)
    return img

if __name__ == "__main__":
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(1.0).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=220, loop=0)
    print("wrote assets/print.png assets/demo.gif")
