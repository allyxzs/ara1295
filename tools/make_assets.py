#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Reflects the real UI: dark emerald storefront, striped awning, KPI panes
and yellow price tags for each shop process.
"""
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#10b981"
ACCENT2 = "#34d399"


def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else \
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    if os.path.exists(p):
        return ImageFont.truetype(p, size)
    return ImageFont.load_default()


def hx(c):
    return tuple(int(c[i:i + 2], 16) for i in (1, 3, 5))


TAGS = [("Checkout", 81.5), ("Customer care", 80.7), ("Delivery", 75.5),
        ("Window display", 70.0), ("Stockroom", 36.3)]


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (4, 18, 12))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(4 + int(4 * y / H), 18 + int(14 * y / H), 12 + int(8 * y / H)))
    d.ellipse([-180, -220, 420, 320], fill=hx(ACCENT) + (50,))
    d.ellipse([820, 420, 1360, 900], fill=hx(ACCENT2) + (38,))
    # top bar pills
    d.rounded_rectangle([48, 36, 580, 92], 28, fill=(255, 255, 255, 18), outline=(255, 255, 255, 45))
    d.text((72, 50), "ARA 1295 · Small Shop Manager", font=font(25, True), fill=(236, 253, 245))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x + 60, 92], 28, fill=hx(ACCENT) if i == 0 else (255, 255, 255, 20))
        d.text((x + 16, 52), lab, font=font(20, True), fill=(2, 44, 34) if i == 0 else (209, 250, 229))
    # striped awning
    for i in range(20):
        x = 48 + i * 56
        col = (5, 150, 105) if i % 2 == 0 else (236, 253, 245)
        d.rectangle([x, 112, min(x + 56, 1152), 158], fill=col)
        d.ellipse([x, 138, min(x + 56, 1152), 178], fill=col)
    d.text((52, 192), "Shop window indicators", font=font(30, True), fill=(240, 253, 246))
    # KPI panes
    panes = [("REVENUE", "$47200"), ("OVERALL MARGIN", "30.3%"), ("HEALTH", "68.8")]
    for i, (lab, val) in enumerate(panes):
        x = 48 + i * 238
        d.rounded_rectangle([x, 240, x + 222, 362], 24, fill=(16, 185, 129, 42), outline=(167, 243, 208, 90), width=2)
        d.text((x + 20, 258), lab, font=font(17, True), fill=hx(ACCENT2))
        d.text((x + 20, 292), val, font=font(40, True), fill=(255, 255, 255))
    # price tags on the shelf
    d.line([(48, 412), (1152, 412)], fill=(167, 243, 208, 120), width=4)
    for i, (name, health) in enumerate(TAGS):
        x = 48 + i * 224
        swing = int(6 * t) if i % 2 == 0 else -int(6 * t)
        d.line([(x + 100, 412), (x + 100 + swing, 448)], fill=(254, 249, 195, 200), width=3)
        d.polygon([(x + 28 + swing, 448), (x + 172 + swing, 448), (x + 200 + swing, 480),
                   (x + 200 + swing, 660), (x + swing, 660), (x + swing, 480)],
                  fill=(253, 230, 138) if health >= 40 else (254, 202, 202))
        d.ellipse([x + 88 + swing, 458, x + 112 + swing, 482], fill=(4, 18, 12))
        d.text((x + 18 + swing, 498), name, font=font(19, True), fill=(66, 32, 6))
        d.text((x + 18 + swing, 532), f"{health:.1f}", font=font(46, True), fill=(66, 32, 6))
        d.rounded_rectangle([x + 18 + swing, 606, x + 182 + swing, 626], 10, fill=(66, 32, 6, 60))
        w = 164 * health / 100 * (0.85 + 0.15 * t)
        d.rounded_rectangle([x + 18 + swing, 606, x + 18 + swing + w, 626], 10, fill=hx(ACCENT))
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.35).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
