"""生成关于页的赞赏码：把中心图标换成鳄龟壳。

用法（在仓库根目录）：
    python design/tools/make-support-qr.py

原理：赞赏码中心本来是一块白色圆盘（放原 logo 的位置，不承载数据），
所以只在这块空白里换图，不动任何二维码模块，扫不出问题的风险为零。
若以后换了收款账号，直接换底图重跑本脚本即可。
"""

from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / 'design' / 'assets' / 'support-qr-base.png'   # 原始赞赏码（library 那张）
ICON = ROOT / 'web' / 'icons' / 'pwa-512.png'              # 应用图标，取其中的龟壳
OUT = ROOT / 'design' / 'assets' / 'support-qr.png'

PLATE_R = 46      # 中心白盘半径（原图白盘比这个大，46 是保守值）
SHELL_H = 54      # 龟壳高度，留出白边


def shell_from_icon() -> Image.Image:
    icon = Image.open(ICON).convert('RGBA')
    w, h = icon.size
    px = icon.load()
    mask = Image.new('L', (w, h), 0)
    mp = mask.load()
    for y in range(h):
        for x in range(w):
            r, g, b, a = px[x, y]
            if a > 40 and b > 140 and 90 < r < 200 and 80 < g < 170 and b - g > 55:
                mp[x, y] = 255
    # 四角的取景框也是同一色，用中心矩形裁掉
    keep = Image.new('L', (w, h), 0)
    ImageDraw.Draw(keep).rectangle([120, 110, 400, 400], fill=255)
    mask = Image.composite(mask, Image.new('L', (w, h), 0), keep)
    box = mask.getbbox()
    shell = icon.crop(box)
    shell.putalpha(mask.crop(box))
    return shell


def main() -> None:
    qr = Image.open(SRC).convert('RGBA')
    cx, cy = qr.size[0] // 2, qr.size[1] // 2

    shell = shell_from_icon()
    ratio = SHELL_H / shell.size[1]
    shell = shell.resize((max(1, round(shell.size[0] * ratio)), SHELL_H), Image.LANCZOS)

    ImageDraw.Draw(qr).ellipse(
        [cx - PLATE_R, cy - PLATE_R, cx + PLATE_R, cy + PLATE_R],
        fill=(255, 255, 255, 255),
    )
    qr.alpha_composite(shell, (cx - shell.size[0] // 2, cy - shell.size[1] // 2))
    qr.save(OUT)
    print(f'已生成 {OUT.relative_to(ROOT)} {qr.size}')


if __name__ == '__main__':
    main()