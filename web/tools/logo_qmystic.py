"""Sinh logo QMystic (bát quái + âm dương, nét kim loại QHome, vòng chữ Q) ra web/static.

Chạy: python web/tools/logo_qmystic.py   -> ghi yinyang.svg (vành bát quái, đứng yên) và am-duong.svg (âm dương, xoay).
PNG favicon / apple-touch-icon chụp lại từ hai file SVG này bằng web/tools/logo_png.js (Playwright).
Màu kim loại lấy đúng bộ màu của logo QHome (web/static/assets/brand/qn-home.svg).
"""
from math import cos, radians, sin
from pathlib import Path

STATIC = Path(__file__).resolve().parents[1] / "static"
C = 64.0
GOLD = '<stop offset="0" stop-color="#FFF1B8"/><stop offset=".35" stop-color="#F6C552"/><stop offset=".7" stop-color="#D4952A"/><stop offset="1" stop-color="#8F520C"/>'
SILVER = '<stop offset="0" stop-color="#FFFFFF"/><stop offset=".35" stop-color="#E8EDF3"/><stop offset=".7" stop-color="#B8C3D0"/><stop offset="1" stop-color="#7C889A"/>'
INK = '<stop offset="0" stop-color="#2c2266"/><stop offset="1" stop-color="#0f0b2a"/>'

# Tám quẻ theo đúng thứ tự của logo cũ (góc 0 = trên, theo chiều kim đồng hồ); 1 = hào liền, 0 = hào đứt; hào trong cùng trước.
QUE = {0: (1, 0, 1), 45: (0, 0, 0), 90: (1, 1, 0), 135: (1, 1, 1), 180: (0, 1, 0), 225: (0, 0, 1), 270: (1, 0, 0), 315: (0, 1, 1)}
TAIL_DEG = 157.5   # đuôi chữ Q: giữa hai quẻ dưới phải, không che quẻ nào
GAPS = ((24, 40), (262, 278))  # hai chỗ hở của vòng Q, như vòng chữ Q của QHome; đuôi Q đè ngang qua vòng


def pt(r, deg):
    a = radians(deg)
    return C + r * sin(a), C - r * cos(a)


def arc(r, a0, a1):
    x0, y0 = pt(r, a0)
    x1, y1 = pt(r, a1)
    big = 1 if (a1 - a0) % 360 > 180 else 0
    return f"M{x0:.2f} {y0:.2f}A{r} {r} 0 {big} 1 {x1:.2f} {y1:.2f}"


def ring_segments(r):
    cuts = sorted(GAPS)
    segs = []
    for i, (_, end) in enumerate(cuts):
        nxt = cuts[(i + 1) % len(cuts)][0] + (360 if i == len(cuts) - 1 else 0)
        segs.append(arc(r, end, nxt))
    return "".join(segs)


def octagon(inset):
    s = 125.5 - inset
    a = 2.5 + inset
    k = (s - a) * 0.2929
    p = [(a + k, a), (s - k, a), (s, a + k), (s, s - k), (s - k, s), (a + k, s), (a, s - k), (a, a + k)]
    return " ".join(f"{x:.2f},{y:.2f}" for x, y in p)


def trigrams():
    out = []
    for deg, lines in QUE.items():
        rects = []
        for i, yang in enumerate(lines):
            y = 19.4 - 6 * i
            if yang:
                rects.append(f'<rect x="55" y="{y:.1f}" width="18" height="4.2" rx="1"/>')
            else:
                rects.append(f'<rect x="55" y="{y:.1f}" width="7.3" height="4.2" rx="1"/><rect x="65.7" y="{y:.1f}" width="7.3" height="4.2" rx="1"/>')
        out.append(f'<g transform="rotate({deg} 64 64)">{"".join(rects)}</g>')
    return "".join(out)


def tail(r0=30, r1=66.5):
    (x0, y0), (x1, y1) = pt(r0, TAIL_DEG), pt(r1, TAIL_DEG)
    return x0, y0, x1, y1


def metal_ring(r, w, segs=True):
    """Vòng vàng kiểu QHome: thân vàng, viền sáng trong, viền tối ngoài; segs=True thì có chỗ hở chữ Q."""
    d = (lambda rr: ring_segments(rr)) if segs else (lambda rr: f"M{C - rr} {C}a{rr} {rr} 0 1 0 {2 * rr} 0a{rr} {rr} 0 1 0 {-2 * rr} 0")
    return (f'<path d="{d(r)}" fill="none" stroke="url(#gd)" stroke-width="{w}"/>'
            f'<path d="{d(r - w * .38)}" fill="none" stroke="url(#hi)" stroke-width="{w * .18:.2f}"/>'
            f'<path d="{d(r + w * .47)}" fill="none" stroke="#000" stroke-opacity=".3" stroke-width=".6"/>')


def metal_tail(r0, r1, w=6.6):
    x0, y0, x1, y1 = tail(r0, r1)
    return (f'<line x1="{x0:.2f}" y1="{y0:.2f}" x2="{x1:.2f}" y2="{y1:.2f}" stroke="url(#tl)" stroke-width="{w}"/>'
            f'<line x1="{x0:.2f}" y1="{y0:.2f}" x2="{x1:.2f}" y2="{y1:.2f}" stroke="#fff" stroke-opacity=".45" stroke-width=".9" transform="translate(-1.5 -.6)"/>')


# Ba kiểu nét chữ Q (MAU):
#   vong-trong: vòng Q quanh âm dương, đuôi chéo ra góc dưới phải.
#   vong-ngoai: vòng Q lớn chạy quanh cả tám quẻ, đuôi cắt qua vòng ra góc; vòng nhỏ quanh âm dương giữ liền.
#   vong-o:      như vong-ngoai nhưng bỏ đuôi, vòng lớn hở hai chỗ như vòng QHome (chọn 17/12/2026).
#   vong-o-lien: vòng lớn liền, không hở.
#   bao-que:    vòng Q quanh âm dương, đuôi thành khung bo góc bao trọn quẻ Càn (dưới phải).
MAU = "vong-o"


def q_part(mau):
    if mau == "vong-ngoai":
        return metal_ring(35.5, 2.2, segs=False) + metal_ring(56.6, 3.2) + metal_tail(47, 66.5, 5.6)
    if mau == "vong-o":
        return metal_ring(35.5, 2.2, segs=False) + metal_ring(56.6, 3.2)
    if mau == "vong-o-lien":
        return metal_ring(35.5, 2.2, segs=False) + metal_ring(56.6, 3.2, segs=False)
    if mau == "bao-que":
        khung = ('<g transform="rotate(135 64 64)">'
                 '<rect x="51.4" y="6.4" width="25.2" height="31" rx="4.5" fill="none" stroke="url(#gd)" stroke-width="2.6"/>'
                 '<rect x="52.4" y="7.4" width="23.2" height="29" rx="3.8" fill="none" stroke="url(#hi)" stroke-width=".5" opacity=".7"/></g>')
        return metal_ring(35.5, 5) + khung
    return metal_ring(35.5, 5) + metal_tail(30, 66.5)


def ring_svg(nho=False, mau=None):
    mau = mau or MAU
    x0, y0, x1, y1 = tail()
    rim_w, rim_in = (3.2, 1.6) if mau == "vong-trong" else (2.2, 1.1)
    que = trigrams()
    if mau.startswith("vong-") and mau != "vong-trong":
        que = f'<g transform="translate(64 64) scale(.92) translate(-64 -64)">{que}</g>'
    return f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128" role="img" aria-label="QMystic">
  <defs>
    <linearGradient id="gd" gradientUnits="userSpaceOnUse" x1="8" y1="8" x2="120" y2="120">{GOLD}</linearGradient>
    <linearGradient id="tl" gradientUnits="userSpaceOnUse" x1="{x0:.2f}" y1="{y0:.2f}" x2="{x1:.2f}" y2="{y1:.2f}"><stop offset="0" stop-color="#FFF1B8"/><stop offset=".45" stop-color="#F6C552"/><stop offset="1" stop-color="#8F520C"/></linearGradient>
    <radialGradient id="fd" cx=".38" cy=".3" r=".85"><stop offset="0" stop-color="#271d5c"/><stop offset="1" stop-color="#0c0922"/></radialGradient>
    <linearGradient id="gl" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".22"/><stop offset=".5" stop-color="#fff" stop-opacity=".04"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>
    <linearGradient id="hi" gradientUnits="userSpaceOnUse" x1="10" y1="10" x2="100" y2="100"><stop offset="0" stop-color="#fff" stop-opacity=".9"/><stop offset=".55" stop-color="#fff" stop-opacity=".2"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>
    <filter id="sd" x="-20%" y="-20%" width="140%" height="140%"><feDropShadow dx="0" dy="1.4" stdDeviation="1.3" flood-color="#000" flood-opacity=".5"/></filter>
    <clipPath id="oc"><polygon points="{octagon(0)}"/></clipPath>
  </defs>
  <polygon points="{octagon(0)}" fill="url(#fd)"/>
  <polygon points="{octagon(0)}" fill="url(#gl)" clip-path="url(#oc)"/>
  <polygon points="{octagon(rim_in)}" fill="none" stroke="url(#gd)" stroke-width="{rim_w}" stroke-linejoin="round"/>
  <polygon points="{octagon(0.6)}" fill="none" stroke="url(#hi)" stroke-width=".8" stroke-linejoin="round"/>
  {"" if mau != "vong-trong" else f'<polygon points="{octagon(5.2)}" fill="none" stroke="#F6C552" stroke-opacity=".22" stroke-width=".8" stroke-linejoin="round"/>'}
  {"" if nho else f'<g fill="url(#gd)" filter="url(#sd)">{que}</g>'}
  <g filter="url(#sd)">{q_part(mau)}</g>
</svg>
'''


def core_svg():
    return f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="32.5 32.5 63.0 63.0" aria-hidden="true">
  <defs>
    <linearGradient id="sv" gradientUnits="userSpaceOnUse" x1="36" y1="34" x2="92" y2="94">{SILVER}</linearGradient>
    <radialGradient id="ik" cx=".35" cy=".3" r=".9">{INK}</radialGradient>
  </defs>
  <circle cx="64" cy="64" r="31" fill="url(#sv)"/>
  <path d="M64 33a31 31 0 0 1 0 62a15.5 15.5 0 0 1 0-31a15.5 15.5 0 0 0 0-31z" fill="url(#ik)"/>
  <circle cx="64" cy="48.5" r="4.43" fill="url(#ik)"/>
  <circle cx="64" cy="79.5" r="4.43" fill="url(#sv)"/>
  <circle cx="64" cy="64" r="30.6" fill="none" stroke="#fff" stroke-opacity=".35" stroke-width=".8"/>
</svg>
'''


if __name__ == "__main__":
    import sys
    if len(sys.argv) > 2 and sys.argv[1] == "--nho":
        # Bản 16 px cho favicon: bỏ tám quẻ (nhỏ quá thành nhòe), giữ vành, vòng Q và âm dương.
        Path(sys.argv[2]).write_text(ring_svg(nho=True), encoding="utf-8")
        raise SystemExit(0)
    if len(sys.argv) > 2 and sys.argv[1] == "--mau":
        # Xem thử một kiểu: --mau <kiểu> <thư mục ra>, ghi <kiểu>.svg, không đụng web/static.
        Path(sys.argv[3], sys.argv[2] + ".svg").write_text(ring_svg(mau=sys.argv[2]), encoding="utf-8")
        raise SystemExit(0)
    (STATIC / "yinyang.svg").write_text(ring_svg(), encoding="utf-8")
    (STATIC / "am-duong.svg").write_text(core_svg(), encoding="utf-8")
    print("ok: yinyang.svg, am-duong.svg")
