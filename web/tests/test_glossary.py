"""Test chú giải: file được nạp, mỗi thuật ngữ có nghĩa và nguồn, không trùng, tra được theo tên và tên khác."""
from __future__ import annotations

import json
import re
import shutil
import subprocess
from pathlib import Path

import pytest

STATIC = Path(__file__).resolve().parents[1] / "static"
JS = STATIC / "glossary.js"

# Chạy phần dữ liệu và hàm tra (không cần DOM) trong Node.
PROBE = r"""
const fs = require("fs");
const src = fs.readFileSync(process.argv[1], "utf8");
const head = src.slice(0, src.indexOf("// Gắn ⓘ"));
const out = new Function(head + "; return { rows: GLOSS_ROWS, find: glossFind, plain: GLOSS_PLAIN };")();
const ask = JSON.parse(process.argv[2]);
console.log(JSON.stringify({
  rows: out.rows,
  plain: out.plain,
  found: Object.fromEntries(ask.map((q) => [q, (out.find(q) || {}).term || null])),
}));
"""


def test_index_loads_glossary_before_app():
    html = (STATIC / "index.html").read_text(encoding="utf-8")
    assert html.index('src="glossary.js"') < html.index('src="app.js"')
    app = (STATIC / "app.js").read_text(encoding="utf-8")
    assert 'key === "tu-dien"' in app and 'href: "#tu-dien"' in app


@pytest.mark.skipif(not shutil.which("node"), reason="cần node")
def test_rows_and_lookup():
    ask = ["Mệnh", "Thiên Ất Quý Nhân", "Kim Lâu", "Tam Tai", "Thất Sát · 七殺", "không có thuật ngữ này"]
    r = subprocess.run(["node", "-e", PROBE, str(JS), json.dumps(ask, ensure_ascii=False)],
                       capture_output=True, text=True, timeout=30, check=True)
    data = json.loads(r.stdout)
    rows = data["rows"]
    assert len(rows) >= 100
    keys = []
    for row in rows:
        group, term, definition, src = row[:4]
        assert group and term and len(definition) >= 10 and src, row
        assert len(definition) <= 260, term  # chú giải phải gọn
        keys += [(group, k.lower()) for k in [term, *row[4:]]]
    # Trong một nhóm không trùng tên. Khác nhóm thì được (trang chọn theo data-gloss-group), nhưng chỉ những tên đã duyệt.
    assert len(keys) == len(set(keys)), "trùng thuật ngữ hoặc tên khác trong một nhóm"
    from collections import Counter
    cross = sorted(k for k, n in Counter(k for _, k in keys).items() if n > 1)
    assert cross == ["hạ nguyên", "thượng nguyên", "trung nguyên"], cross
    found = data["found"]
    assert found["không có thuật ngữ này"] is None
    for q in ask[:-1]:
        assert found[q], q


def test_home_has_dismissible_guide():
    html = (STATIC / "index.html").read_text(encoding="utf-8")
    assert 'id="guide"' in html and 'id="guide-ok"' in html and 'id="guide-show"' in html and 'href="#tu-dien"' in html
    app = (STATIC / "app.js").read_text(encoding="utf-8")
    assert "GUIDE_KEY" in app and "store.set(GUIDE_KEY" in app


# Lời KHK không dùng khi nói với người xem (skills/khk-van-menh: không "chắc chắn", "định mệnh", "không tránh được").
BANNED = ("chắc chắn", "định mệnh", "không tránh được", "sẽ gặp", "sẽ bị", "số anh", "số chị")


@pytest.mark.skipif(not shutil.which("node"), reason="cần node")
def test_every_term_has_plain_line():
    """Mỗi thuật ngữ có đúng một câu lời thường, ngắn, không phán; thẻ chú giải hiện lời thường trước."""
    r = subprocess.run(["node", "-e", PROBE, str(JS), "[]"], capture_output=True, text=True, timeout=30, check=True)
    data = json.loads(r.stdout)
    terms = {row[1] for row in data["rows"]}
    plain = data["plain"]
    assert set(plain) == terms, (terms - set(plain), set(plain) - terms)
    for term, line in plain.items():
        assert 10 <= len(line) <= 180, term
        assert not any(b in line.lower() for b in BANNED), term
    src = JS.read_text(encoding="utf-8")
    assert "e.plain" in src and "Xem chi tiết" in src and "GLOSS_PLAIN[term]" in src
    # Sao phụ trong ô lá số cũng chạm được để xem nghĩa.
    assert ".tuvi .aux > span" in src
    for star in ("Tả Phù", "Văn Xương", "Lộc Tồn", "Kình Dương", "Địa Kiếp", "Long Trì", "Thiên Hỷ (sao)", "Tam phương tứ chính"):
        assert star in terms, star


def test_beginner_guide_wired():
    """Hướng dẫn người mới: nạp đúng thứ tự, menu gọn, nút cỡ chữ, thẻ Cách đọc, bảng giải nghĩa từng ô."""
    html = (STATIC / "index.html").read_text(encoding="utf-8")
    assert html.index('src="glossary.js"') < html.index('src="huong-dan.js"') < html.index('src="app.js"')
    assert 'id="text-seg"' in html and 'id="help"' in html and 'class="tile-sub"' in html
    app = (STATIC / "app.js").read_text(encoding="utf-8")
    assert '"#cong-cu"' in app and "showCongCu" in app and "for (const m of MON) nav.append" not in app
    assert "setHelp(" in app and "palaceWire(grid, ctx)" in app and '"Đọc từng ô"' in app and "tuviTour(" in app
    guide = (STATIC / "huong-dan.js").read_text(encoding="utf-8")
    for key in ('"la-so"', '"chon-ngay"', '"chon-ngay-kq"', '"lich-van-nien"', '"tu-dien"', '"mai-hoa"', '"mai-hoa-kq"',
                "tuvi:", "battu:", "nha:", "so:"):
        assert key in guide, key
    # Có kết quả thì đổi thẻ "Cách dùng" thành thẻ "Cách đọc"; Sổ vận mệnh gấp theo mục; bấm lại menu thì về màn nhập.
    assert "function setHelpResult(" in guide and 'setHelpResult(mon.key === "tam-thuc"' in app
    assert 'setHelpResult("chon-ngay")' in (STATIC / "chon-ngay.js").read_text(encoding="utf-8")
    assert "renderMd(md.text, true)" in app and "ganzhiVi(" in app and 'nav.addEventListener("click"' in app
    assert "không phải lời đoán" in guide and not any(b in guide.lower() for b in BANNED)
    boot = (STATIC / "theme-boot.js").read_text(encoding="utf-8")
    assert '"khk.text"' in boot and "dataset.text" in boot and '"text-scale"' in boot
    assert '<html lang="vi" class="text-scale">' in html
    assert "text-scale" not in (STATIC / "hom-nay.html").read_text(encoding="utf-8")  # thẻ nhúng giữ cỡ gốc
    css = (STATIC / "style.css").read_text(encoding="utf-8")
    assert ':root[data-text="to"]' in css and ':root[data-text="rat-to"]' in css
    # Chữ trong trang to theo ba nút "A"; chỉ đầu trang (tên, hai cụm nút) giữ cỡ cố định.
    import re
    fixed = re.findall(r"^([^{\n]*)\{[^}]*font-size: \d+(?:\.\d+)?px", css, re.M)
    assert all(".seal" in sel or ".brand" in sel or "theme-btn" in sel or ".aa" in sel for sel in fixed), fixed
    # Bảng giải thích ô: thẻ chú giải nổi trên bảng; màn rộng bảng đứng cạnh phải (không che lá số và đường nối);
    # màn hẹp có thanh thu gọn; Escape đóng thẻ chú giải trước, bảng giữ nguyên.
    z = {sel: int(v) for sel, v in re.findall(r"^\.(gl-pop|pc-sheet|tour) \{[^}]*?z-index: (\d+)", css, re.M)}
    assert z["gl-pop"] > z["tour"] > z["pc-sheet"], z
    side = re.search(r"@media \(min-width: 1180px\) \{(.*?)\n\}", css, re.S).group(1)
    assert "right: 0" in side and "top: var(--head-h" in side and "margin-right: max(400px" in side and ".pc-fold { display: none; }" in side
    assert 'class: "pc-fold"' in guide and '"--head-h"' in guide and "e.defaultPrevented" in guide
    gloss = (STATIC / "glossary.js").read_text(encoding="utf-8")
    han = (STATIC / "han.js").read_text(encoding="utf-8")
    assert "glossClose(); b.focus({ preventScroll: true }); ev.preventDefault();" in gloss
    assert "hanClose(); b.focus({ preventScroll: true }); ev.preventDefault();" in han
    # Ô nhập đủ to để đọc (16px trở lên thì iOS không tự phóng trang khi chạm vào ô).
    assert re.search(r"^input, select, textarea \{[^}]*font-size: calc\(16px \* var\(--fs\)\)", css, re.M | re.S)


@pytest.mark.skipif(not shutil.which("node"), reason="cần node")
def test_every_fixed_gloss_resolves():
    """Chữ nào trang gắn sẵn data-gloss cũng phải tra được trong Từ điển (không có gạch chấm mà chạm vào không ra gì)."""
    import re
    terms = set()
    for f in STATIC.glob("*.js"):
        terms |= set(re.findall(r'"data-gloss": "([^"]+)"', f.read_text(encoding="utf-8")))
    terms = sorted(terms)
    assert terms
    r = subprocess.run(["node", "-e", PROBE, str(JS), json.dumps(terms, ensure_ascii=False)],
                       capture_output=True, text=True, timeout=30, check=True)
    found = json.loads(r.stdout)["found"]
    assert [t for t in terms if not found[t]] == []


def test_tool_pages_have_plain_help():
    """Trang công cụ chuyên sâu cũng có thẻ Cách dùng viết bằng lời thường, nói rõ người mới nên dùng trang nào."""
    hd = (STATIC / "huong-dan.js").read_text(encoding="utf-8")
    for key in ("luc-hao", "trach-nhat", "tam-thuc", "lich", "mai-hoa", "phong-thuy"):
        assert f'  "{key}": ["Cách dùng", [' in hd, key
    assert "Người mới nên dùng Chọn ngày" in hd and "Người mới nên dùng mục Lịch" in hd
    # Lục Hào không tự gán mặt đồng xu (các phái ghi khác nhau): chỉ nói "theo quy ước của cách gieo mình dùng".
    assert "theo quy ước của cách gieo mình dùng" in hd


def test_o_ngay_dung_chung():
    """Ô ngày dùng chung (29/11/2026): mọi chỗ nhập ngày dùng dateBox, không còn ô date của trình duyệt đứng riêng."""
    app = (STATIC / "app.js").read_text(encoding="utf-8")
    assert "function dateBox(o)" in app and "hid.khkSet = set;" in app and "native.showPicker()" in app
    # Lá số, form các môn (ngày, ngày giờ), Chọn ngày, Văn khấn đều gọi dateBox.
    assert 'dateBox({ parts: ["d", "m", "y"], required: true' in app and 'f.type === "date" || f.type === "datetime"' in app
    assert 'dateBox({ name: "pbirth"' in (STATIC / "chon-ngay.js").read_text(encoding="utf-8")
    # Văn khấn vẽ lại cả trang khi đổi ngày, nên chỉ báo khi gõ xong (lazy), không báo giữa chừng.
    assert 'dateBox({ value: r.ngay.duong, label: "Ngày cúng (dương lịch)", lazy: true,' in (STATIC / "van-khan.js").read_text(encoding="utf-8")
    assert "if (o.onchange && !o.lazy) o.onchange(v);" in app and 'el.addEventListener("focusout"' in app
    for f in ("app.js", "chon-ngay.js", "van-khan.js"):
        js = (STATIC / f).read_text(encoding="utf-8")
        assert js.count('type: "date"') == (3 if f == "app.js" else 0), f  # ô lịch ẩn trong dateBox và hai khai báo trường Trạch Nhật
    assert "1990-05-15 14:30\", hint: TIME_HINT" not in app
    css = (STATIC / "style.css").read_text(encoding="utf-8")
    # Thanh trượt của cụm nút đầu trang không còn lọt vào cụm Dương lịch / Âm lịch, Nam / Nữ (lỗi bóng thừa sau nút).
    assert ".seg[data-i]::before" in css and "\n.seg::before" not in css and ".datebox {" in css
    # Thẻ hướng dẫn chỉ mở sẵn lần đầu vào trang.
    guide = (STATIC / "huong-dan.js").read_text(encoding="utf-8")
    assert 'const first = store.get(key) === null;' in guide and "open: first" in guide


def test_doc_theo_thu_tu():
    """Đọc theo thứ tự (11/12/2026): ngoài thẻ "Cách đọc" (trên màn hình có gì), Tử Vi và Bát Tự có thẻ chỉ xem ô nào trước,
    ô nào sau theo lời sách. Câu chữ Hán chép đúng nguyên văn; phần chỉ trên lá số không đoán tốt xấu thay người xem."""
    hd = (STATIC / "huong-dan.js").read_text(encoding="utf-8")
    app = (STATIC / "app.js").read_text(encoding="utf-8")
    assert "function runTour(root, back, label, raw)" in hd and "function tuviDoc(root, back, ctx)" in hd
    assert '"data-cung": p.name_vi' in app and "tuviDoc(wrap, docBtn, ctx)" in app and "HELP_DOC.battu" in app
    # Nguyên văn Tử Vi Đẩu Số Toàn Thư (quyển 1, quyển 3) và Uyên Hải Tử Bình.
    for q in ("男命先看身命", "次看财帛宫禄迁移，俱要庙旺为吉，落陷聚凶为凶", "三看福德", "又看田宅奴仆疾厄宫吉凶",
              "女命先看身命吉凶", "次看福德宫吉凶", "三看夫君", "四看子媳财帛田宅",
              "如宫分星缠全吉庙旺得地，无擎羊陀罗火铃空劫者，主十年安静", "加凑大小岁月日时五者参详吉凶推断",
              "祸福不可一途而惟，吉凶不可一例而断", "身命得星為要，限度遇吉為榮", "四正吉星定為貴，三方殺拱少為奇",
              "须要仔细参详，方可断人祸福荣辱", "月为提纲", "大运看支，岁君看干"):
        assert q in hd, q
    cards = (STATIC.parents[1] / "knowledge" / "cards.yaml").read_text(encoding="utf-8")
    assert "月为提纲" in cards and "大运看支，岁君看干" in cards
    # Bước Nhật chủ: câu mở đầu bài Thiên can (滴天髓) theo can ngày, chép từ thẻ bt_nhat_chu_*.
    nhat = re.findall(r'^    (.): \["([^"]+)"', hd, re.M)
    assert len(nhat) == 10 and all(q in cards for _, q in nhat), nhat
    assert not any(b in hd.lower() for b in BANNED)
    # Nhân ra các mục khác: Bát Tự chỉ từng cột, Mai Hoa chỉ từng bước, Chọn ngày và Lục Hào có thẻ thứ tự đọc.
    assert "function battuDoc(root, back)" in hd and "function maihoaDoc(root, back)" in hd and "function docCard(key)" in hd
    assert "battuDoc(btn.closest" in app
    for key in ('"chon-ngay-kq": ["Đọc theo thứ tự nào"', '"mai-hoa-kq": ["Đọc theo thứ tự nào"', '"luc-hao-kq": ["Đọc theo thứ tự nào"'):
        assert key in hd, key
    # Nguyên văn Mai Hoa Dịch Số (trang chính và quyển 2).
    for q in ("體卦為主，用卦為事，互卦為事之中應，變卦為事之末應",
              "用克體不宜，體克用則吉。用生體有進益之喜，體生用有耗失之患。體用比和，謀為吉利"):
        assert q in hd, q
    css = (STATIC / "style.css").read_text(encoding="utf-8")
    assert ".tour-jump" in css and ".tour-src" in css and ".touring .tuvi > *" in css


def test_ky_mon_doc_theo_thu_tu():
    """Kỳ Môn (12/12/2026): thứ tự theo 奇門遁甲統宗 (符使 trước), từng bước theo 寶鑑, 元靈經, 煙波釣叟歌.
    Thẻ chỉ hiện với bàn Kỳ Môn, không hiện với Thái Ất, Thất Chính."""
    hd = (STATIC / "huong-dan.js").read_text(encoding="utf-8")
    app = (STATIC / "app.js").read_text(encoding="utf-8")
    ref = (STATIC.parents[1] / "skills" / "khk-tam-thuc" / "references" / "reading-order.md").read_text(encoding="utf-8")
    ge = (STATIC.parents[1] / "skills" / "khk-tam-thuc" / "data" / "yanbo_diaosou_ge.wikisource.txt").read_text(encoding="utf-8").replace("\n", "")
    assert '"ky-mon-kq": ["Đọc theo thứ tự nào", [' in hd and '"ky-mon-kq": ["Cách đọc bàn Kỳ Môn", [' in hd
    assert '"ky-mon": kymonDoc' in hd and 'mon.key === "tam-thuc" && body.system === "qimen" ? "ky-mon" : mon.key' in app
    assert '"data-cung": p.palace_vi' in app and '" zhifu"' in app and '"qm-sao"' in app and '"qm-cach"' in app
    for q in ("先观符使两宫是何格局，有无生克，是否刑墓，然后搜寻其吉凶而详断之", "正时推占重时位，符为我兮使为配",
              "凡占升迁，以开门决之", "选择以奇门会合为上吉。若有门无奇犹为可用，有奇无门则当另择矣"):
        assert q in hd and q in ref, q
    for q in ("假令凶宿得奇門，萬事皆凶不堪使", "吉門偶合爾三奇，萬事開三萬事宜。更合從旁加檢點，餘宮不可有微疵"):
        assert q in hd and q in ge, q
    # 統宗 chú 「急從神」 là thuật 神機, không phải tám thần: không đưa vào hướng dẫn.
    assert "急從神" not in hd
    assert not any(b in hd.lower() for b in BANNED)
