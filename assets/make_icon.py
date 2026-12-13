from pathlib import Path
from PIL import Image, ImageDraw

root = Path(__file__).resolve().parent.parent
assets = root / "assets"
res = root / "res"

S = 1024
img = Image.new("RGBA", (S, S), (0, 0, 0, 0))

# vertical gradient background
grad = Image.new("RGBA", (S, S))
top = (37, 78, 160, 255)
bot = (9, 14, 26, 255)
px = grad.load()
for y in range(S):
    t = y / (S - 1)
    r = int(top[0] + (bot[0] - top[0]) * t)
    g = int(top[1] + (bot[1] - top[1]) * t)
    b = int(top[2] + (bot[2] - top[2]) * t)
    for x in range(S):
        px[x, y] = (r, g, b, 255)

# rounded-square mask
mask = Image.new("L", (S, S), 0)
md = ImageDraw.Draw(mask)
md.rounded_rectangle([0, 0, S - 1, S - 1], radius=int(S * 0.22), fill=255)
img.paste(grad, (0, 0), mask)

d = ImageDraw.Draw(img)
white = (240, 246, 255, 255)
accent = (56, 189, 248, 255)

d.rounded_rectangle([6, 6, S - 7, S - 7], radius=int(S * 0.21), outline=(255, 255, 255, 26), width=6)

pw, ph = int(S * 0.36), int(S * 0.56)
px0 = int(S * 0.20)
py0 = int(S * 0.22)
d.rounded_rectangle([px0, py0, px0 + pw, py0 + ph], radius=int(S * 0.055), outline=white, width=int(S * 0.022))

d.rounded_rectangle(
    [px0 + int(pw * 0.36), py0 + int(S * 0.028), px0 + int(pw * 0.64), py0 + int(S * 0.042)],
    radius=int(S * 0.008), fill=white)

cx, cy = px0 + pw // 2, py0 + ph // 2
tw, th = int(pw * 0.30), int(ph * 0.26)
d.polygon([(cx - tw // 2, cy - th // 2), (cx - tw // 2, cy + th // 2), (cx + tw // 2, cy)], fill=accent)

ox, oy = px0 + int(pw * 0.92), py0 + int(ph * 0.80)
d.ellipse([ox - int(S * 0.018), oy - int(S * 0.018), ox + int(S * 0.018), oy + int(S * 0.018)], fill=accent)
for r in [int(S * 0.075), int(S * 0.135), int(S * 0.195)]:
    d.arc([ox - r, oy - r, ox + r, oy + r], start=270, end=360, fill=white, width=int(S * 0.016))

d.rounded_rectangle(
    [px0 + int(pw * 0.25), py0 + ph + int(S * 0.035), px0 + int(pw * 0.75), py0 + ph + int(S * 0.048)],
    radius=int(S * 0.006), fill=(255, 255, 255, 90))

img.save(assets / "icon_1024.png")
img.resize((256, 256), Image.LANCZOS).save(assets / "icon_256.png")
sizes = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]
img.save(res / "icon.ico", sizes=sizes)
print("icon ok:", res / "icon.ico")
