#!/usr/bin/env python3
"""Makes android/res: an adaptive launcher icon for each of Settings › App icon's icons
(src/appicon.rs), from the same ICO files. Run it again when an icon changes; it needs
Pillow and NumPy.

The ICOs are rounded squares and circles on a transparent canvas, but a launcher cuts an
icon to its own shape: so the transparent edge is filled from the nearest drawn pixel,
the artwork sits at 75 of the layer's 108 dp (the launcher shows about the middle 72),
and the layer's margin takes the artwork's edge colour.
"""
import io
import struct
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
RES = ROOT / "android" / "res"
# (id in src/appicon.rs, its ICO)
ICONS = [("classic", "assets/icon/icon.ico")] + [
    (v, f"assets/icon/variants/{v}.ico") for v in ["official", "smilering", "gear", "wave", "vinyl", "lyrics", "duet", "kawarp", "fluent"]
]
LAYER = 432  # 108 dp at xxxhdpi
ART = 300  # 75 dp


def largest_png(path: Path) -> Image.Image:
    b = path.read_bytes()
    best = None
    for i in range(struct.unpack_from("<H", b, 4)[0]):
        e = 6 + 16 * i
        w = b[e] or 256
        length, offset = struct.unpack_from("<II", b, e + 8)
        if best is None or w > best[0]:
            best = (w, b[offset : offset + length])
    return Image.open(io.BytesIO(best[1])).convert("RGBA")


def shift(a: np.ndarray, dy: int, dx: int) -> np.ndarray:
    """`a` moved by (dy, dx), zeros coming in at the edges (no wrapping round)."""
    out = np.zeros_like(a)
    h, w = a.shape[:2]
    out[max(dy, 0) : h + min(dy, 0), max(dx, 0) : w + min(dx, 0)] = a[max(-dy, 0) : h + min(-dy, 0), max(-dx, 0) : w + min(-dx, 0)]
    return out


def fill_edges(img: Image.Image) -> np.ndarray:
    """Every transparent pixel takes the colour of the drawn ones next to it, ring by ring."""
    a = np.asarray(img).astype(np.float32)
    rgb, alpha = a[..., :3] * (a[..., 3:] / 255.0), a[..., 3] / 255.0
    # Mostly opaque pixels are kept; the antialiased rim is redone with the rest.
    known = alpha > 0.9
    rgb = np.where(known[..., None], rgb / np.maximum(alpha, 1e-3)[..., None], 0.0)
    while not known.all():
        total = np.zeros_like(rgb)
        count = np.zeros(known.shape, np.float32)
        for dy, dx in [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (-1, 1), (1, -1), (1, 1)]:
            k = shift(known, dy, dx)
            total += shift(rgb, dy, dx) * k[..., None]
            count += k
        new = ~known & (count > 0)
        rgb[new] = total[new] / count[new][:, None]
        known |= new
    return rgb


def main() -> None:
    (RES / "mipmap-anydpi-v26").mkdir(parents=True, exist_ok=True)
    (RES / "drawable-nodpi").mkdir(parents=True, exist_ok=True)
    (RES / "values").mkdir(parents=True, exist_ok=True)
    colors = []
    for name, ico in ICONS:
        rgb = fill_edges(largest_png(ROOT / ico))
        edge = np.concatenate([rgb[0], rgb[-1], rgb[:, 0], rgb[:, -1]]).mean(0)
        art = Image.fromarray(rgb.clip(0, 255).astype(np.uint8), "RGB").resize((ART, ART), Image.LANCZOS)
        layer = Image.new("RGB", (LAYER, LAYER), tuple(int(c) for c in edge))
        layer.paste(art, ((LAYER - ART) // 2, (LAYER - ART) // 2))
        layer.save(RES / "drawable-nodpi" / f"ic_{name}_fg.png", optimize=True)
        hex_edge = "#%02X%02X%02X" % tuple(int(c) for c in edge)
        colors.append(f'    <color name="ic_{name}_bg">{hex_edge}</color>')
        (RES / "mipmap-anydpi-v26" / f"ic_{name}.xml").write_text(
            '<?xml version="1.0" encoding="utf-8"?>\n'
            '<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">\n'
            f'    <background android:drawable="@color/ic_{name}_bg" />\n'
            f'    <foreground android:drawable="@drawable/ic_{name}_fg" />\n'
            "</adaptive-icon>\n"
        )
    (RES / "values" / "icon_colors.xml").write_text('<?xml version="1.0" encoding="utf-8"?>\n<resources>\n' + "\n".join(colors) + "\n</resources>\n")
    print(f"{len(ICONS)} icons in {RES.relative_to(ROOT)}", file=sys.stderr)


if __name__ == "__main__":
    main()
