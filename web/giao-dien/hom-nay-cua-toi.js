/* QMystic, trang Hôm nay của tôi (đi cùng css/hom-nay-cua-toi.css). Lịch 14 ngày có sẵn trong trang; phần
   riêng của người đang đăng nhập lấy một lần từ /api/hom-nay-cua-toi (HTML do máy chủ dựng và thoát chữ),
   không giữ lại ở trình duyệt. Tệp này chỉ chuyển khối, đổi ngày đang xem và vẽ đường nối trên vòng. */
"use strict";
(() => {
  const { $, $$ } = window.QM;
  const trang = $(".hn-trang");
  if (!trang) return;
  const mau = $("#hn-mau").content, noi = $("#hn-noi"), ve = $("#hn-ve"), nut = $$(".o", trang);
  const LUC_HOP = [1, 0, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2];
  let ngay = 0;

  const nhan = (kq) => mau.querySelector(`[data-kq="${kq}"]`) || mau.querySelector("[data-kq]");

  function duong(tu, den, lop) {
    const l = document.createElementNS("http://www.w3.org/2000/svg", "line");
    [tu, den].forEach((chi, i) => {
      const a = chi * Math.PI / 6;
      l.setAttribute("x" + (i + 1), (100 + 77 * Math.sin(a)).toFixed(1));
      l.setAttribute("y" + (i + 1), (100 - 77 * Math.cos(a)).toFixed(1));
    });
    l.setAttribute("class", lop);
    return l;
  }

  function xem(i) {
    ngay = i;
    $$("[data-i]", trang).forEach((x) => {
      if (x.matches(".o")) x.setAttribute("aria-pressed", String(+x.dataset.i === i));
      else x.hidden = +x.dataset.i !== i;
    });
    ve.hidden = i === 0;
    const chi = +$(`.hn-ngay[data-i="${i}"]`, trang).dataset.chi;
    $$(".hn-vong .cung", trang).forEach((x, k) => x.classList.toggle("la-ngay", k === chi));
    $$(".hn-vong .chi", trang).forEach((x, k) => x.classList.toggle("la-ngay", k === chi));
    $$(".giua [data-chi]", trang).forEach((x) => { x.hidden = +x.dataset.chi !== chi; });
    // Người trên vòng: viền theo kết quả, nối tới chi của ngày.
    const day = [];
    $$(".nguoi[data-kq]", trang).forEach((x) => {
      const lop = nhan(x.dataset.kq[i]).className, c = +x.dataset.chi;
      x.classList.remove("xau", "tot", "vua");
      x.classList.add(lop);
      if (lop === "xau" || (lop === "tot" && (LUC_HOP[chi] === c || (c - chi) % 4 === 0))) day.push(duong(chi, c, lop));
    });
    noi.replaceChildren(...day);
    $$(".ng", trang).forEach((x) => {
      const n = nhan(x.dataset.kq[i]);
      $(".ng-k", x).replaceChildren(n.cloneNode(true));
      $(".o-dh .dh", x).className = "dh " + n.className;
    });
  }

  nut.forEach((b) => b.addEventListener("click", () => xem(+b.dataset.i)));
  ve.addEventListener("click", () => { xem(0); nut[0].focus(); });

  function dat(html) {
    const goc = new DOMParser().parseFromString(html, "text/html").querySelector("[data-nhac]");
    if (!goc) throw new Error("đoạn không đúng dạng");
    $$("[data-cho]", goc).forEach((x) => $(`[data-cho="${x.dataset.cho}"]`, trang).replaceChildren(...x.childNodes));
    const nhac = goc.dataset.nhac.split(" ");
    const kq = $$(".ng", trang).map((x) => x.dataset.kq);
    nut.forEach((b, i) => {
      $(".co-nhac", b).hidden = !nhac.includes(String(i));
      $(".co-xung", b).hidden = !kq.some((k) => k[i] === "x" || k[i] === "n");
    });
    xem(ngay);
  }

  async function tai() {
    try {
      const r = await fetch("/api/hom-nay-cua-toi", { cache: "no-store" });
      if (!r.ok) throw new Error(String(r.status));
      dat(await r.text());
    } catch (e) {
      const loi = mau.querySelector("[data-loi]").cloneNode(true);
      $("button", loi).addEventListener("click", tai);
      $('[data-cho="tin"]', trang).replaceChildren(loi);
    }
  }
  if (window.qid) window.qid.then((m) => { if (m.signed_in) tai(); });
})();
