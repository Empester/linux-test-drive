"""The Empester brand mark: a white rounded-square tile with a black geometric E in the middle.

One geometry, two outputs, standard library only:

  * `MARK_DATA_URI` - the inline SVG the app shows in its title bar, boot screen and credits dialog
    (rewritten into the bundle by `sync_bundle_mark`, called from rebrand_frontend.py)
  * `src-tauri/icons/icon.png` - the window/desktop icon, rasterised here so it stays the same drawing
    as the inline SVG (no image library involved: coverage rendering + a small PNG writer)

    python3 -I scripts/brand_mark.py --write          # rewrite src-tauri/icons/icon.png
    python3 -I scripts/brand_mark.py --check          # fail if the PNG on disk is not this drawing
    python3 -I scripts/brand_mark.py --print-mark     # print the SVG data URI
"""
import base64
import math
import re
import struct
import sys
import zlib
from pathlib import Path

# ---------------------------------------------------------------- the drawing (all numbers are canvas units)
SIZE = 512            # square canvas, shared by the PNG and the SVG viewBox
RADIUS = 112          # corner radius of the tile (~22% of the side, the usual app-icon squircle)
TILE = "#ffffff"      # the tile is plain white ...
GLYPH = "#000000"     # ... and the E is plain black: two colours, so it stays crisp at 16 px

BAR = 64              # thickness of the three horizontal arms
GAP = 54              # space between them
ARM = 200             # length of the top and bottom arms
MID = 188             # length of the middle arm (a little shorter, as a drawn E is)
EH = 3 * BAR + 2 * GAP                     # total height of the E: 300
LEFT = (SIZE - ARM) // 2                   # 156, and the E is centred on the canvas
TOP = (SIZE - EH) // 2                     # 106
RIGHT = LEFT + ARM                         # 356
BOTTOM = TOP + EH                          # 406
STEM = LEFT + BAR                          # 220, right edge of the upright
MIDR = LEFT + MID                          # 320, right edge of the middle arm
Y1 = TOP + BAR                             # 170
Y2 = Y1 + GAP                              # 224
Y3 = Y2 + BAR                              # 288
Y4 = Y3 + GAP                              # 342

# The E as a polygon, clockwise. The rasteriser and the SVG path below are both read off this.
PTS = [
    (LEFT, TOP), (RIGHT, TOP), (RIGHT, Y1), (STEM, Y1),
    (STEM, Y2), (MIDR, Y2), (MIDR, Y3), (STEM, Y3),
    (STEM, Y4), (RIGHT, Y4), (RIGHT, BOTTOM), (LEFT, BOTTOM),
]
PATH = (f"M{LEFT} {TOP}H{RIGHT}V{Y1}H{STEM}V{Y2}H{MIDR}V{Y3}H{STEM}V{Y4}H{RIGHT}V{BOTTOM}H{LEFT}Z")
SVG = (
    f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {SIZE} {SIZE}">'
    f'<rect width="{SIZE}" height="{SIZE}" rx="{RADIUS}" fill="{TILE}"/>'
    f'<path d="{PATH}" fill="{GLYPH}"/></svg>'
)
MARK_DATA_URI = "data:image/svg+xml;base64," + base64.b64encode(SVG.encode()).decode()

# ---------------------------------------------------------------- the frontend's copy of the mark
# The bundle holds the mark as one inline constant whose value differs between releases; the
# minifier renames the constant too (alpha.24.3 `G0`, alpha.25 `a1`), so match by shape and keep
# whatever name the bundle uses.
MARK_RE = re.compile(r'([A-Za-z_$][\w$]{0,3})="data:image/[a-z+]+;base64,[A-Za-z0-9+/=]+"')
# the name the bundle declares for its mark; set by `sync_bundle_mark`, read by `rebrand_frontend.py`
MARK_NAME = "G0"


def sync_bundle_mark(text):
    """Point the bundle's brand-mark constant at MARK_DATA_URI.

    Returns (text, changed). A bundle that already carries this mark is returned untouched, so the
    caller can run this on an already-branded frontend and only write when something moved.
    """
    global MARK_NAME
    m = MARK_RE.search(text)
    if m and m.group(0) == f'{m.group(1)}="{MARK_DATA_URI}"':
        MARK_NAME = m.group(1)
        return text, False
    assert m, "brand mark: the bundle has no inline data-URI image constant"
    MARK_NAME = m.group(1)
    return text[: m.start()] + f'{MARK_NAME}="{MARK_DATA_URI}"' + text[m.end():], True


# ---------------------------------------------------------------- rasteriser (analytic in x, sampled in y)
SS = 8  # sub-rows per output row; each one is exact horizontally, which is plenty of antialiasing


def _tile_span(y):
    """Solid x range of the rounded tile at height y (the tile is convex, always one interval)."""
    if y <= 0 or y >= SIZE:
        return None
    dy = min(y, SIZE - y)  # height above the nearest horizontal edge
    if dy >= RADIUS:
        return (0.0, float(SIZE))
    dx = RADIUS - math.sqrt(RADIUS * RADIUS - (RADIUS - dy) ** 2)
    return (dx, SIZE - dx)


def _glyph_spans(y):
    """x ranges covered by the E at height y (even-odd pairing of the edges it crosses)."""
    xs = []
    for i, (x1, y1) in enumerate(PTS):
        x2, y2 = PTS[(i + 1) % len(PTS)]
        if y1 == y2:
            continue
        if y1 <= y < y2 or y2 <= y < y1:
            xs.append(x1 + (y - y1) * (x2 - x1) / (y2 - y1))
    xs.sort()
    return [(xs[i], xs[i + 1]) for i in range(0, len(xs) - 1, 2)]


def _add(acc, span):
    """Add the horizontal coverage of `span` to per-pixel accumulators."""
    x0, x1 = span
    if x1 <= x0:
        return
    for x in range(max(0, int(math.floor(x0))), min(SIZE, int(math.ceil(x1)))):
        left, right = max(x0, x), min(x1, x + 1)
        if right > left:
            acc[x] += right - left


def rgba_rows():
    """Scanlines (each with a leading PNG filter byte) of the finished icon."""
    out = bytearray()
    inv = 1.0 / SS
    for y in range(SIZE):
        tile = [0.0] * SIZE
        glyph = [0.0] * SIZE
        for k in range(SS):
            yy = y + (k + 0.5) / SS
            span = _tile_span(yy)
            if span:
                _add(tile, span)
            for s in _glyph_spans(yy):
                _add(glyph, s)
        row = bytearray(1 + SIZE * 4)  # filter type 0 (None)
        o = 1
        for x in range(SIZE):
            a = tile[x] * inv
            e = min(glyph[x] * inv, a)
            if a > 0:
                # white tile, black E: unpremultiplied colour and straight alpha
                v = int(round(255 * (a - e) / a))
                row[o] = row[o + 1] = row[o + 2] = v
                row[o + 3] = int(round(255 * a))
            o += 4
        out += row
    return bytes(out)


def _chunk(kind, data):
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)


def png_bytes():
    """A deterministic 512x512 RGBA PNG of the mark (no timestamps, no ancillary chunks)."""
    ihdr = struct.pack(">IIBBBBB", SIZE, SIZE, 8, 6, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + _chunk(b"IHDR", ihdr)
        + _chunk(b"IDAT", zlib.compress(rgba_rows(), 9))
        + _chunk(b"IEND", b"")
    )


# ---------------------------------------------------------------- command line
ICON = Path(__file__).resolve().parent.parent / "src-tauri/icons/icon.png"


def main(argv):
    cmd = argv[1] if len(argv) > 1 else "--print-mark"
    if cmd == "--print-mark":
        print(MARK_DATA_URI)
        return 0
    if cmd == "--write":
        data = png_bytes()
        target = Path(argv[2]) if len(argv) > 2 else ICON
        target.write_bytes(data)
        print(f"wrote {target} ({SIZE}x{SIZE}, {len(data)} bytes)")
        return 0
    if cmd == "--check":
        data = png_bytes()
        have = ICON.read_bytes() if ICON.is_file() else b""
        if have != data:
            w, h = struct.unpack(">II", have[16:24]) if len(have) > 24 else (0, 0)
            print(f"{ICON}: {w}x{h}, {len(have)} bytes; expected {SIZE}x{SIZE}, {len(data)} bytes")
            return 1
        print(f"{ICON}: {SIZE}x{SIZE}, {len(data)} bytes, matches this drawing")
        return 0
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
