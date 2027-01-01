# 프로그램 아이콘을 그린다. 모서리 둥근 배지에 적색-청록 적합도 그라데이션,
# 등고선 띠, 하얀 로지스틱 곡선, 하얀 출현 점을 넣고 ICO로 저장한다.
from PIL import Image, ImageDraw
import math, os

S = 512
img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
d = ImageDraw.Draw(img)

# 모서리 둥근 배지.
r = 96
d.rounded_rectangle([0, 0, S - 1, S - 1], radius=r, fill=(12, 61, 108, 255))

# 세로 그라데이션: 위는 짙은 남색, 아래는 청록.
grad = Image.new("RGBA", (S, S))
gd = ImageDraw.Draw(grad)
top = (10, 45, 96)
bot = (16, 140, 130)
for y in range(S):
    t = y / (S - 1)
    c = tuple(int(top[i] + (bot[i] - top[i]) * t) for i in range(3))
    gd.line([(0, y), (S, y)], fill=c + (255,))
mask = Image.new("L", (S, S), 0)
md = ImageDraw.Draw(mask)
md.rounded_rectangle([0, 0, S - 1, S - 1], radius=r, fill=255)
img.paste(grad, (0, 0), mask)
d = ImageDraw.Draw(img)

# 등고선 띠: 위아래로 굽은 띠를 밝은 톤으로 겹쳐 그린다.
for k, (yy, amp, col) in enumerate(
    [
        (150, 26, (30, 90, 140, 255)),
        (230, 34, (26, 110, 150, 255)),
        (310, 30, (24, 130, 150, 255)),
        (390, 24, (22, 150, 145, 255)),
    ]
):
    pts = []
    for x in range(0, S + 1, 8):
        y = yy + amp * math.sin(x / 70.0 + k * 1.3) + 0.5 * amp * math.sin(x / 31.0 + k)
        pts.append((x, y))
    d.line(pts, fill=col, width=26, joint="curve")

# 하얀 로지스틱 곡선.
pts = []
for x in range(40, S - 39, 4):
    t = (x - 40) / (S - 80)
    y = S - 90 - (S - 200) / (1 + math.exp(-9 * (t - 0.5)))
    pts.append((x, y))
d.line(pts, fill=(255, 255, 255, 255), width=18, joint="curve")

# 하얀 출현 점.
for x, y in [(150, 330), (200, 300), (250, 260), (310, 210), (360, 170)]:
    d.ellipse([x - 14, y - 14, x + 14, y + 14], fill=(255, 255, 255, 255))

out = os.path.dirname(os.path.abspath(__file__))
img.save(os.path.join(out, "icon.png"))
img.save(
    os.path.join(out, "icon.ico"),
    sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
)
# 창 아이콘은 원시 RGBA가 필요하므로 256x256 RGBA 바이트를 따로 저장한다.
with open(os.path.join(out, "icon.rgba"), "wb") as fh:
    fh.write(img.resize((256, 256), Image.LANCZOS).tobytes())
print(
    "저장",
    os.path.join(out, "icon.png"),
    os.path.join(out, "icon.ico"),
    os.path.join(out, "icon.rgba"),
)
