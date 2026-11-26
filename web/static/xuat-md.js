/* Xuất kết quả thành file Markdown: gọi api/xuat-md rồi cho tải về hoặc chép. Máy chủ không lưu gì. */
"use strict";

// kind: "la-so" | "mai-hoa"; input: đúng dữ liệu đã gửi cho môn ấy. Trả về một thẻ gắn dưới kết quả.
function xuatMdBar(kind, input) {
  const msg = h("small", { class: "hint xuat-msg", role: "status" });
  const fig = h("input", { type: "checkbox", checked: true });
  let cache = null, cacheKey = "";
  const say = (t) => { msg.textContent = t; };
  const fetchMd = async () => {
    const key = String(fig.checked);
    if (cache && cacheKey === key) return cache;
    say("Đang soạn file…");
    const r = await api("api/xuat-md", { kind, input, mermaid: fig.checked });
    if (!r.ok) { say((r.error && r.error.message) || "Chưa soạn được file."); return null; }
    cache = r; cacheKey = key;
    return r;
  };
  const save = async () => {
    const r = await fetchMd();
    if (!r) return;
    const url = URL.createObjectURL(new Blob([r.text], { type: "text/markdown;charset=utf-8" }));
    const a = h("a", { href: url, download: r.filename, hidden: true });
    document.body.append(a); a.click(); a.remove();
    setTimeout(() => URL.revokeObjectURL(url), 4000);
    say(`Đã tải ${r.filename}`);
  };
  const copy = async () => {
    const r = await fetchMd();
    if (!r) return;
    try { await navigator.clipboard.writeText(r.text); say("Đã chép nội dung. Dán vào ghi chú hoặc app đọc Markdown."); }
    catch { say("Máy không cho chép. Hãy dùng nút Tải file."); }
  };
  return h("section", { class: "card xuat-md", "aria-label": "Lưu kết quả" },
    h("div", { class: "xuat-txt" }, h("strong", { class: "serif" }, "Lưu lại để đọc"),
      h("small", { class: "hint" }, "File Markdown (.md): mở được bằng Obsidian, Typora, VS Code, GitHub.")),
    h("div", { class: "xuat-act" },
      h("button", { type: "button", class: "small", onclick: save }, "Tải file .md"),
      h("button", { type: "button", class: "ghost small", onclick: copy }, "Chép nội dung"),
      h("label", { class: "xuat-opt", title: "Bỏ chọn nếu app đọc của anh chị không vẽ được Mermaid; nội dung vẫn đủ ở dạng bảng." }, fig, h("span", {}, "Kèm hình vẽ Mermaid"))),
    msg);
}
