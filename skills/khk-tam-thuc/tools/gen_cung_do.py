"""Sinh cột kinh độ của CUNG_SACH trong scripts/khk_qizheng.py và in bảng kiểm (chỉ chạy khi cần tạo lại).

Sách: 元史 卷五十四 (授時曆經上) 黃道十二次宿度, ví dụ 「斗，三度七十六分八十五秒。入星紀之次，辰在丑。」
張果星宗, 星學大成, 星命總括 chép lại bảng này, làm tròn tới độ.

Cách tính: với mỗi ranh (tú, độ cổ), lấy xích kinh năm 1281 của 距星 (pyswisseph, sefstars.txt), hạ theo vòng giờ
xuống hoàng đạo (tan λ = tan α / cos ε; đây là cách Thụ Thời lịch đo 黃道宿度), rồi cộng độ cổ × 360/365,25.
Bảng kiểm in ra: (1) bề rộng 28 tú đo kiểu này so với 黃道宿度 của sách, lệch dưới 0,35 độ cổ;
(2) mười hai ranh đổi lại xích kinh cách đều nhau 30°, lệch dưới 0,25°.

    pip install pyswisseph==2.10.3.2
    python tools/gen_cung_do.py stars_dir      # stars_dir chứa sefstars.txt của Swiss Ephemeris
"""
import math
import os
import sys

from gen_qizheng_tables import EXTRA_STARS, JUXING

# 元史 卷五十四 黃道宿度 (độ cổ, vòng trời 365,25 độ), thứ tự 角 … 軫.
SHOUSHI_HUANGDAO = [12.87, 9.56, 16.40, 5.48, 6.27, 17.95, 9.59, 23.47, 6.90, 11.12, 9.0075, 15.95, 18.32, 9.34,
                    17.87, 12.36, 15.81, 11.08, 16.50, 0.05, 10.28, 31.03, 2.11, 13.00, 6.31, 17.79, 20.09, 18.75]
BOUND = [("丑", "斗", 3.7685), ("子", "女", 2.0638), ("亥", "危", 12.6491), ("戌", "奎", 1.7363), ("酉", "胃", 3.7456),
         ("申", "畢", 6.8805), ("未", "井", 8.3494), ("午", "柳", 3.8680), ("巳", "張", 15.2606), ("辰", "軫", 10.0797),
         ("卯", "氐", 1.1452), ("寅", "尾", 3.0115)]
K = 360 / 365.25


def main(stars_dir: str) -> None:
    import swisseph as swe
    path = os.path.join(stars_dir, "sefstars.txt")
    with open(path, encoding="latin-1") as f:
        if ",35Ari," not in f.read():
            with open(path, "a", encoding="latin-1") as g:
                g.write(EXTRA_STARS)
    swe.set_ephe_path(stars_dir)
    jd = swe.julday(1281, 1, 1, 0.0, swe.JUL_CAL)
    eps = math.radians(swe.calc_ut(jd, swe.ECL_NUT)[0][0])
    to_lon = lambda a: math.degrees(math.atan2(math.sin(math.radians(a)), math.cos(math.radians(a)) * math.cos(eps))) % 360  # noqa: E731
    to_ra = lambda l: math.degrees(math.atan2(math.sin(math.radians(l)) * math.cos(eps), math.cos(math.radians(l)))) % 360  # noqa: E731
    pol = {h: to_lon(swe.fixstar2_ut("," + n, jd, swe.FLG_EQUATORIAL | swe.FLG_SWIEPH)[0][0]) for h, n in JUXING}
    names = [h for h, _ in JUXING]
    print(f"ε(1281) = {math.degrees(eps):.4f}")
    for i, h in enumerate(names):
        w = ((pol[names[(i + 1) % 28]] - pol[h] + 180) % 360 - 180) / K
        print(f"{h}  đo {w:6.2f}  sách {SHOUSHI_HUANGDAO[i]:6.2f}  lệch {w - SHOUSHI_HUANGDAO[i]:+.2f}")
    for k, (br, x, d) in enumerate(BOUND):
        lam = (pol[x] + d * K) % 360
        print(f'("{br}", "{x}", {d}, {lam:.3f})   xích kinh {to_ra(lam):8.3f}  trừ {30 * k:3d}° còn {(to_ra(lam) - 30 * k) % 360:.3f}')


if __name__ == "__main__":
    main(sys.argv[1])
