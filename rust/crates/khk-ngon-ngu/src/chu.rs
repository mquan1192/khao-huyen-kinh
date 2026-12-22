//! Dịch một đoạn chữ: tra cả đoạn, tách câu, khớp câu mẫu, tách vế, ghép tên riêng.

use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap};

use crate::Ngu;
use crate::bang::{self, Bang, Loai, Mau};

/// Bộ dịch của một lần gửi: nhớ các đoạn đã dịch trong cùng trang.
#[derive(Debug)]
pub struct Bo {
    ngu: Ngu,
    bang: &'static Bang,
    nho: HashMap<String, Option<String>>,
    /// Các vế chưa có trong bảng, khi cần soát độ phủ.
    pub(crate) thieu: Option<BTreeSet<String>>,
    /// Các câu còn giữ tiếng Việt vì có vế thiếu.
    pub(crate) thieu_cau: Option<BTreeSet<String>>,
    /// Các câu còn thiếu ở lần [`Self::dich_du`] gần nhất, để ghi đúng câu trọn khi soát độ phủ.
    pub(crate) thieu_ghep: BTreeSet<String>,
    /// Ngữ cảnh của chữ sắp dịch, đặt trước câu tra trong bảng ("gioi:Nam" là nam giới, "Nam" là phương).
    pub(crate) canh: Option<&'static str>,
}

/// Dấu tách theo thứ tự thử: (dấu trong câu Việt, dấu trong câu Nhật).
const TACH: [&[(&str, &str)]; 6] = [
    &[(" · ", " · "), (" → ", " → "), (" | ", " | ")],
    &[(". ", "。"), ("? ", "？"), ("! ", "！"), ("… ", "… ")],
    &[("; ", "；")],
    &[(": ", "：")],
    &[(", ", "、")],
    &[
        (", ", "、"),
        (" (", "（"),
        (") ", "）"),
        (" [", "［"),
        ("] ", "］"),
        (" / ", " / "),
        ("–", "–"),
        (" + ", " + "),
    ],
];

/// Dấu ở hai đầu một vế, không thuộc câu tra.
const DAU_RIA: &[char] = &[
    '.', ',', ';', ':', '!', '?', '…', '(', ')', '[', ']', '·', '→', '←', '↗', '›', '‹', '“', '”',
    '"', '+', '|', '/', '*', '•', '–', '-', ' ', '°', '#', '>', '`', '{', '}',
];

fn co_chu(s: &str) -> bool {
    s.chars().any(|c| c.is_alphabetic() && !la_han(c))
}

fn la_han(c: char) -> bool {
    matches!(u32::from(c), 0x2E80..=0x9FFF | 0xF900..=0xFAFF | 0x20000..=0x3FFFF)
}

/// Có chữ mang dấu tiếng Việt.
fn co_dau_viet(s: &str) -> bool {
    s.chars().any(|c| {
        matches!(u32::from(c), 0x00C0..=0x00FF | 0x0102..=0x0103 | 0x0110..=0x0111 | 0x0128..=0x0129 | 0x0168..=0x0169 | 0x01A0..=0x01B0 | 0x1EA0..=0x1EF9)
    })
}

fn la_so(s: &str) -> bool {
    s.chars().any(|c| c.is_ascii_digit())
        && s.chars().all(|c| {
            c.is_ascii_digit()
                || matches!(c, '.' | ',' | ':' | '/' | '-' | '–' | '°' | '%' | '+' | '−')
        })
}

/// Số viết theo lối Việt sang lối chung: `187,5` → `187.5`; ngày `22/12/2026` → `2026-12-22`, `22/12` → `12/22`.
fn doi_so(s: &str) -> Cow<'_, str> {
    let so = |x: &str| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit());
    let cot: Vec<_> = s.split('/').collect();
    if let [d, m, y] = cot[..]
        && so(d)
        && so(m)
        && so(y)
        && y.len() == 4
    {
        return Cow::Owned(format!("{y}-{m:0>2}-{d:0>2}"));
    }
    let toi = |x: &str, het: u8| x.parse::<u8>().is_ok_and(|v| (1..=het).contains(&v));
    if let [d, m] = cot[..]
        && toi(d, 31)
        && toi(m, 12)
    {
        return Cow::Owned(format!("{m}/{d}"));
    }
    let tran = s.trim_end_matches(['°', '%']);
    if let Some((a, b)) = tran.split_once(',')
        && so(a.trim_start_matches(['-', '−', '+']))
        && so(b)
    {
        return Cow::Owned(s.replacen(',', ".", 1));
    }
    Cow::Borrowed(s)
}

/// Bản Nhật: hai dấu của một cặp ngoặc cùng cỡ. Dấu mở có dấu đóng nằm ở thẻ khác thì dùng cỡ hẹp, vì
/// dấu đóng ấy đứng riêng nên giữ nguyên.
fn can_ngoac(s: &str) -> String {
    let mut chu: Vec<char> = s.chars().collect();
    let mut mo = Vec::new();
    for i in 0..chu.len() {
        match chu[i] {
            '(' | '（' | '［' => mo.push(i),
            ')' | '）' if mo.last().is_some_and(|m| chu[*m] != '［') => {
                let rong = mo.pop().is_some_and(|m| chu[m] == '（');
                chu[i] = if rong { '）' } else { ')' };
            }
            ']' if mo.last().is_some_and(|m| chu[*m] == '［') => {
                mo.pop();
                chu[i] = '］';
            }
            _ => {}
        }
    }
    for m in mo {
        if chu[m] == '（' {
            chu[m] = '(';
        }
    }
    chu.into_iter().collect()
}

/// Bản Nhật: "Khôn (坤)" thành "坤（坤）", nên ngoặc chỉ lặp lại chữ đứng ngay trước thì bỏ.
fn bo_ngoac_lap(s: &str) -> String {
    let mut ra = String::with_capacity(s.len());
    let mut con = s;
    while let Some(i) = con.find(['(', '（']) {
        let (truoc, sau) = con.split_at(i);
        ra.push_str(truoc);
        let mo = if sau.starts_with('(') {
            1
        } else {
            '（'.len_utf8()
        };
        let trong = &sau[mo..];
        let het = trong.find([')', '）']).filter(|h| {
            let han = &trong[..*h];
            !han.is_empty() && han.chars().all(la_han) && ra.trim_end().ends_with(han)
        });
        if let Some(h) = het {
            let dong = trong[h..].chars().next().map_or(0, char::len_utf8);
            ra.truncate(ra.trim_end().len());
            con = &trong[h + dong..];
        } else {
            ra.push_str(&sau[..mo]);
            con = trong;
        }
    }
    ra.push_str(con);
    ra
}

/// Ngoặc tròn trong cụm mở và đóng đủ cặp.
fn du_ngoac(s: &str) -> bool {
    s.matches('(').count() == s.matches(')').count()
}

fn hoa_dau(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map_or_else(String::new, |d| d.to_uppercase().chain(c).collect())
}

fn thuong_dau(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map_or_else(String::new, |d| d.to_lowercase().chain(c).collect())
}

fn la_hoa(s: &str) -> bool {
    s.chars().next().is_some_and(char::is_uppercase)
}

impl Bo {
    /// Bộ dịch tới `ngu`.
    pub fn new(ngu: Ngu) -> Self {
        Self {
            ngu,
            bang: bang::bang(),
            nho: HashMap::new(),
            thieu: None,
            thieu_cau: None,
            thieu_ghep: BTreeSet::new(),
            canh: None,
        }
    }

    pub(crate) fn ngu(&self) -> Ngu {
        self.ngu
    }

    /// Dịch một đoạn chữ, giữ khoảng trắng hai đầu. Câu nào chưa có trong bảng thì giữ tiếng Việt.
    pub fn dich<'a>(&mut self, chu: &'a str) -> Cow<'a, str> {
        let giua = chu.trim();
        // Dấu câu đứng riêng sau một thẻ.
        if self.ngu == Ngu::Ja && matches!(giua, "." | ",") {
            return Cow::Borrowed(if giua == "." { "。" } else { "、" });
        }
        if giua.is_empty() || !co_chu(giua) && !giua.contains(['/', ',']) {
            return Cow::Borrowed(chu);
        }
        // Văn bản nhiều dòng (bản Markdown để tải): dịch từng dòng, giữ chỗ xuống dòng.
        if giua.contains('\n') {
            let dong: Vec<_> = chu.split('\n').map(|d| self.dich(d).into_owned()).collect();
            return Cow::Owned(dong.join("\n"));
        }
        let dau = &chu[..chu.len() - chu.trim_start().len()];
        let cuoi = &chu[chu.trim_end().len()..];
        let gon = giua.split_whitespace().collect::<Vec<_>>().join(" ");
        let ra = if let Some(t) = self.theo_canh(&gon) {
            t
        } else if self.ngu == Ngu::Ja {
            bo_ngoac_lap(&can_ngoac(&self.doan_nhat(&gon)))
        } else {
            self.doan(&gon, 0)
        };
        Cow::Owned(format!("{dau}{ra}{cuoi}"))
    }

    /// Câu có dòng riêng cho ngữ cảnh đang đứng.
    fn theo_canh(&mut self, s: &str) -> Option<String> {
        let canh = self.canh?;
        let khoa = format!("{canh}:{s}");
        if let Some(d) = self.bang.cau.get(khoa.as_str()) {
            return Some(d.theo(self.ngu).to_owned());
        }
        let bang = self.bang;
        bang.mau
            .iter()
            .filter(|m| {
                m.khuc[0]
                    .strip_prefix(canh)
                    .is_some_and(|c| c.starts_with(':'))
            })
            .find_map(|m| self.khop(m, &khoa))
    }

    /// Bản Nhật: bỏ tên lặp rồi dịch. Câu trong bảng viết đủ cả ngoặc thì bản đã bỏ không khớp nữa, nên
    /// khi còn thiếu thì thử lại với chuỗi nguyên.
    fn doan_nhat(&mut self, s: &str) -> String {
        let gon = self.bo_ten_lap(s);
        if gon == s {
            return self.doan(s, 0);
        }
        let ve = self.thieu.take();
        let truoc = self.thieu_cau.replace(BTreeSet::new());
        let mut du = |x: &str| {
            let ra = self.doan(x, 0);
            let con = self.thieu_cau.replace(BTreeSet::new());
            con.is_none_or(|t| t.is_empty()).then_some(ra)
        };
        let ra = du(&gon).or_else(|| du(s));
        self.thieu = ve;
        self.thieu_cau = truoc;
        ra.unwrap_or_else(|| self.doan(&gon, 0))
    }

    /// Bản Nhật: "地水師 (Địa Thủy Sư)" dịch ra hai lần cùng một tên, nên chỉ giữ tên đã dịch.
    fn bo_ten_lap(&mut self, s: &str) -> String {
        let mut ra = String::new();
        let mut con = s;
        while let Some(mo) = con.find(" (") {
            let dong = con[mo..].find(')').map(|d| mo + d);
            let (truoc, han) = con[..mo]
                .rsplit_once(' ')
                .map_or(("", &con[..mo]), |(t, h)| (t, h));
            if let Some(dong) = dong
                && !han.is_empty()
                && han.chars().all(la_han)
                && let Some(t) = self.cau(&con[mo + 2..dong])
                && t.chars().all(la_han)
            {
                ra.push_str(truoc);
                if !truoc.is_empty() {
                    ra.push(' ');
                }
                ra.push_str(&t);
                con = &con[dong + 1..];
            } else {
                ra.push_str(&con[..mo + 2]);
                con = &con[mo + 2..];
            }
        }
        ra.push_str(con);
        ra
    }

    /// Như [`Self::dich`], nhưng chỉ trả về khi mọi câu trong chuỗi đều có bản dịch.
    pub(crate) fn dich_du(&mut self, chu: &str) -> Option<String> {
        let truoc = self.thieu_cau.replace(BTreeSet::new());
        let ve = self.thieu.take();
        let ra = self.dich(chu).into_owned();
        self.thieu = ve;
        let thieu = std::mem::replace(&mut self.thieu_cau, truoc).unwrap_or_default();
        if thieu.is_empty() {
            return Some(ra);
        }
        self.thieu_ghep = thieu;
        None
    }

    /// Bậc 0 và 1 (các mẩu cách nhau bằng dấu chấm giữa, các câu) dịch riêng từng phần: phần thiếu giữ
    /// tiếng Việt, phần khác vẫn dịch.
    fn doan(&mut self, s: &str, bac: usize) -> String {
        if let Some(t) = self.tra(s) {
            return t;
        }
        // Nhãn đứng đầu mục Từ điển, phần sau dịch như một đoạn riêng.
        if let Some((nhan, con)) = s.split_once(": ")
            && matches!(nhan, "Chi tiết" | "Nguồn")
            && let Some(t) = self.tra(nhan)
        {
            let dau = if self.ngu == Ngu::Ja { "：" } else { ": " };
            return format!("{t}{dau}{}", self.doan(con, bac));
        }
        // `An táng 安葬`: dịch phần Việt; bản Nhật bỏ chữ Hán đi kèm khi đã trùng.
        if let Some((viet, han)) = s.rsplit_once(' ')
            && !han.is_empty()
            && han.chars().all(la_han)
            && let Some(t) = self.tra(viet).or_else(|| self.ghep_ten(viet))
        {
            return if self.ngu == Ngu::Ja {
                t
            } else {
                format!("{t} {han}")
            };
        }
        // Câu có chữ người dùng gõ: khớp cả đoạn trước khi tách, vì chữ đó có thể có dấu chấm.
        if bac == 0 {
            let bang = self.bang;
            let gon = s.trim_end_matches('.');
            for m in bang.mau.iter().filter(|m| m.o.contains(&Loai::Go)) {
                if let Some(ra) = self.khop(m, gon) {
                    return format!("{ra}{}", self.dau_cuoi(&s[gon.len()..]));
                }
            }
        }
        if bac < 2 {
            let (phan, dau) = tach(s, TACH[bac]);
            if phan.len() == 1 {
                return self.doan(s, bac + 1);
            }
            let phan: Vec<_> = phan.iter().map(|p| self.doan(p, bac + 1)).collect();
            return self.noi(&phan, &dau);
        }
        self.cau(s).unwrap_or_else(|| {
            if let Some(t) = &mut self.thieu_cau {
                t.insert(s.to_owned());
            }
            s.to_owned()
        })
    }

    fn noi(&self, phan: &[String], dau: &[(&str, &str)]) -> String {
        let mut ra = String::new();
        for (i, p) in phan.iter().enumerate() {
            ra.push_str(p);
            if let Some((vi, ja)) = dau.get(i) {
                ra.push_str(if self.ngu == Ngu::Ja && !co_dau_viet(p) {
                    ja
                } else {
                    vi
                });
            }
        }
        ra
    }

    /// Một câu: đúng câu trong bảng, câu mẫu, rồi tách vế. `None` khi còn vế chưa dịch được.
    fn cau(&mut self, s: &str) -> Option<String> {
        if let Some(r) = self.nho.get(s) {
            return r.clone();
        }
        let r = self.cau_moi(s);
        self.nho.insert(s.to_owned(), r.clone());
        r
    }

    fn cau_moi(&mut self, s: &str) -> Option<String> {
        if let Some(t) = self.tra(s) {
            return Some(t);
        }
        if !co_chu(s) {
            return Some(doi_so(s).into_owned());
        }
        let bang = self.bang;
        let (truoc, loi, sau) = lot(s);
        // Vế thiếu của một nhánh thử không tính là thiếu của câu.
        let giu = self.thieu.take();
        let bo_cham = s.trim_end_matches('.');
        let muc = bo_dau_muc(s);
        for (chuoi, t, c) in [
            (s, "", ""),
            (bo_cham, "", &s[bo_cham.len()..]),
            (muc, &s[..s.len() - muc.len()], ""),
            (loi, truoc, sau),
            // Câu đứng sau "Tử Vi: " viết thường chữ đầu.
            (&hoa_dau(loi), truoc, sau),
        ] {
            for m in &bang.mau {
                if let Some(ra) = self.khop(m, chuoi) {
                    self.thieu = giu;
                    return Some(format!("{t}{ra}{}", self.dau_cuoi(c)));
                }
            }
        }
        self.thieu = giu;
        for bo in &TACH[2..] {
            let (phan, dau) = tach(s, bo);
            if phan.len() > 1 {
                let mut ra = Vec::new();
                let mut du = true;
                for p in &phan {
                    match self.cau(p) {
                        Some(x) => ra.push(x),
                        None => du = false,
                    }
                }
                if du {
                    return Some(self.noi(&ra, &dau));
                }
            }
        }
        if let Some(t) = self.ghep_ten(loi) {
            return Some(format!("{truoc}{t}{}", self.dau_cuoi(sau)));
        }
        if let Some(t) = &mut self.thieu {
            t.insert(loi.to_owned());
        }
        (!co_dau_viet(s)).then(|| s.to_owned())
    }

    /// Tra nguyên văn, rồi bỏ dấu hai đầu, rồi đổi hoa thường chữ đầu.
    fn tra(&self, s: &str) -> Option<String> {
        let lay = |k: &str| self.bang.cau.get(k).map(|d| d.theo(self.ngu));
        if let Some(t) = lay(s) {
            return Some(t.to_owned());
        }
        // Câu kết thúc bằng ngoặc hay nháy rồi mới tới dấu câu: chỉ bỏ dấu câu.
        let tran = s.trim_end_matches(['.', ':', ';', ',']);
        if tran.len() < s.len()
            && let Some(t) = lay(tran)
        {
            return Some(format!("{t}{}", self.dau_cuoi(&s[tran.len()..])));
        }
        // Dấu đầu mục ("### ", "- ", "▲ ") trước một câu kết thúc bằng ngoặc: chỉ bỏ dấu đầu mục.
        let muc = bo_dau_muc(s);
        if muc.len() < s.len()
            && let Some(t) = self.tra(muc)
        {
            return Some(format!("{}{t}", &s[..s.len() - muc.len()]));
        }
        let (truoc, loi, sau) = lot(s);
        let t = lay(loi)
            .map(str::to_owned)
            .or_else(|| lay(&thuong_dau(loi)).map(hoa_dau))
            .or_else(|| {
                (!la_hoa(loi))
                    .then(|| lay(&hoa_dau(loi)).map(str::to_owned))
                    .flatten()
            })?;
        Some(format!("{truoc}{t}{}", self.dau_cuoi(sau)))
    }

    fn dau_cuoi(&self, sau: &str) -> String {
        if self.ngu == Ngu::Ja {
            sau.replace('.', "。")
                .replace(',', "、")
                .replace(':', "：")
                .replace(';', "；")
                .replace('?', "？")
        } else {
            sau.to_owned()
        }
    }

    fn khop(&mut self, m: &Mau, s: &str) -> Option<String> {
        if !m.khuc.iter().all(|k| s.contains(k)) {
            return None;
        }
        let con = s.strip_prefix(m.khuc[0])?;
        let mut o = Vec::with_capacity(m.o.len());
        self.lap(m, 0, con, &mut o)?;
        // Lấp một lượt từ trái sang phải: chữ người dùng gõ có "{2}" cũng không bị thay nữa.
        let mut ra = String::new();
        let mut con = m.dong.theo(self.ngu);
        while let Some((truoc, sau)) = con.split_once('{') {
            ra.push_str(truoc);
            let (so, tiep) = sau.split_once('}')?;
            ra.push_str(o.get(so.parse::<usize>().ok()?.checked_sub(1)?)?);
            con = tiep;
        }
        ra.push_str(con);
        Some(ra)
    }

    /// Chữ người dùng gõ giữ nguyên. Nhãn vai ("Cô dâu", "Người thứ nhất") đứng thay tên bỏ trống thì dịch;
    /// tên một chữ ("Kim", "Bích") và thuật ngữ thì không, vì trùng tên người.
    fn chu_go(&self, s: &str) -> String {
        let nhan = s.contains(' ') && !self.bang.ten.contains_key(s);
        self.bang
            .cau
            .get(s)
            .filter(|_| nhan)
            .map_or_else(|| s.to_owned(), |d| d.theo(self.ngu).to_owned())
    }

    /// Dòng tóm tắt của trang Chọn ngày: "Cưới gả · 2027 · Chú rể Kim Ất Hợi". Tên người ở giữa vai và can chi
    /// giữ nguyên.
    pub(crate) fn tom_tat(&mut self, s: &str) -> String {
        let phan: Vec<String> = s
            .split(" · ")
            .enumerate()
            .map(|(i, p)| {
                let tu: Vec<&str> = p.split(' ').collect();
                if i < 2 || tu.len() < 3 {
                    return self.dich(p).into_owned();
                }
                let (nguoi, can_chi) = tu.split_at(tu.len() - 2);
                let nguoi = (1..=nguoi.len())
                    .rev()
                    .find_map(|k| {
                        let vai = nguoi[..k].join(" ");
                        let moi = self.chu_go(&vai);
                        (moi != vai).then(|| [&[moi.as_str()], &nguoi[k..]].concat().join(" "))
                    })
                    .unwrap_or_else(|| nguoi.join(" "));
                format!("{nguoi} {}", self.dich(&can_chi.join(" ")))
            })
            .collect();
        phan.join(" · ")
    }

    /// Lấp chỗ trống thứ `i` của mẫu bằng phần đầu của `con`, thử từng vị trí của đoạn chữ kế tiếp.
    fn lap(&mut self, m: &Mau, i: usize, con: &str, o: &mut Vec<String>) -> Option<()> {
        if i == m.o.len() {
            return con.is_empty().then_some(());
        }
        let ke = m.khuc[i + 1];
        let cuoi = i + 1 == m.o.len();
        let mut tu = 0;
        loop {
            let den = if cuoi {
                con.len()
                    .checked_sub(ke.len())
                    .filter(|d| con.is_char_boundary(*d) && &con[*d..] == ke)?
            } else {
                tu + con[tu..].find(ke)?
            };
            let o_nay = &con[..den];
            // Dấu chấm cuối câu không thuộc con số: để lượt tra đã bỏ dấu hai đầu lo.
            // Chữ người dùng gõ không nuốt sang vế sau dấu " · ".
            // Cụm dịch tiếp không mang theo dấu câu ở cuối hay nửa cặp ngoặc.
            let bo_qua = la_so(o_nay) && o_nay.ends_with(['.', ','])
                || m.o[i] == Loai::Go && o_nay.contains(" · ")
                || m.o[i] == Loai::Cum
                    && (cuoi && o_nay.ends_with('.')
                        || o_nay.ends_with([',', ';', ':'])
                        || !du_ngoac(o_nay));
            let dich = if o_nay.is_empty() || bo_qua {
                None
            } else if m.o[i] == Loai::Go {
                Some(self.chu_go(o_nay))
            } else if la_so(o_nay) && m.khuc[i].ends_with("bậc ") {
                // "bậc 3/7" là bậc 3 trên 7, không phải ngày 3 tháng 7.
                Some(o_nay.to_owned())
            } else if la_so(o_nay) {
                Some(doi_so(o_nay).into_owned())
            } else if m.o[i] == Loai::So {
                None
            } else {
                self.cau(o_nay)
            };
            if let Some(d) = dich {
                o.push(d);
                if self.lap(m, i + 1, &con[den + ke.len()..], o).is_some() {
                    return Some(());
                }
                o.pop();
            }
            if cuoi {
                return None;
            }
            tu = den + con[den..].chars().next().map_or(1, char::len_utf8);
            if tu >= con.len() {
                return None;
            }
        }
    }

    /// Một từ trong dòng có chữ Hán: "辰Thổ", "⚋", "Thế".
    fn tu_kem_han(&self, tu: &str) -> Option<String> {
        if !co_chu(tu) {
            return Some(tu.to_owned());
        }
        let viet = tu.trim_start_matches(la_han);
        let dong = self.bang.cau.get(viet)?.theo(self.ngu);
        let han = &tu[..tu.len() - viet.len()];
        Some(match self.ngu {
            Ngu::En if !han.is_empty() => format!("{han} {dong}"),
            _ => format!("{han}{dong}"),
        })
    }

    /// Chuỗi chỉ gồm tên riêng và số đứng liền nhau: `Phụ Mẫu Hợi Thủy`, `Giáp Tý`.
    fn ghep_ten(&self, s: &str) -> Option<String> {
        let tu: Vec<_> = s.split(' ').collect();
        let mut ra = String::new();
        let mut i = 0;
        let mut can = false;
        let co_han = s.chars().any(la_han);
        while i < tu.len() {
            let mut thay = None;
            for j in (i + 1..=tu.len().min(i + 6)).rev() {
                let cum = tu[i..j].join(" ");
                if let Some(d) = self.bang.ten.get(cum.as_str()) {
                    thay = Some((
                        Cow::Borrowed(d.theo(self.ngu)),
                        j,
                        j == i + 1 && CAN.contains(&tu[i]),
                    ));
                    break;
                }
            }
            let (chu, j, la_can) = match thay {
                Some(t) => t,
                None if la_so(tu[i]) || tu[i].chars().all(la_han) => (doi_so(tu[i]), i + 1, false),
                None if co_han => (Cow::Owned(self.tu_kem_han(tu[i])?), i + 1, false),
                None => return None,
            };
            if i > 0 {
                // Can đi liền chi thành một tên: `Jia-Zi`, `甲子`.
                let la_chi = j == i + 1 && CHI.contains(&tu[i]);
                match self.ngu {
                    Ngu::En if can && la_chi => ra.push('-'),
                    Ngu::Ja if can && la_chi => {}
                    _ => ra.push(' '),
                }
            }
            ra.push_str(&chu);
            can = la_can;
            i = j;
        }
        Some(ra)
    }
}

const CAN: [&str; 10] = [
    "Giáp", "Ất", "Bính", "Đinh", "Mậu", "Kỷ", "Canh", "Tân", "Nhâm", "Quý",
];
const CHI: [&str; 12] = [
    "Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi",
];

/// Bỏ dấu đầu mục, giữ dấu ở cuối.
fn bo_dau_muc(s: &str) -> &str {
    s.trim_start_matches(['#', '-', '≈', '▲', ' '])
}

/// Tách dấu ở hai đầu; dấu đóng của ngoặc mở bên trong ở lại với phần lõi.
fn lot(s: &str) -> (&str, &str, &str) {
    let loi = s.trim_start_matches(DAU_RIA);
    let truoc = &s[..s.len() - loi.len()];
    let mut dai = loi.trim_end_matches(DAU_RIA).len();
    if !du_ngoac(&loi[..dai]) && loi[dai..].starts_with(')') && du_ngoac(&loi[..=dai]) {
        dai += 1;
    }
    (truoc, &loi[..dai], &loi[dai..])
}

/// Tách `s` ở mọi dấu của `bo`; phần rỗng không xuất hiện.
/// Bộ chỉ có dấu phẩy thì bỏ qua dấu phẩy nằm trong ngoặc: "nơi (a, b)" là một cụm.
fn tach<'a>(
    s: &'a str,
    bo: &[(&'static str, &'static str)],
) -> (Vec<&'a str>, Vec<(&'static str, &'static str)>) {
    let mut phan = Vec::new();
    let mut dau = Vec::new();
    let mut con = s;
    if let [phay] = bo
        && phay.0 == ", "
    {
        let (mut dau_cum, mut sau) = (0, 0_i32);
        for (i, c) in s.char_indices() {
            match c {
                '(' | '[' => sau += 1,
                ')' | ']' => sau -= 1,
                ',' if sau == 0
                    && i > dau_cum
                    && s[i..].starts_with(phay.0)
                    && i + phay.0.len() < s.len() =>
                {
                    phan.push(&s[dau_cum..i]);
                    dau.push(*phay);
                    dau_cum = i + phay.0.len();
                }
                _ => {}
            }
        }
        phan.push(&s[dau_cum..]);
        return (phan, dau);
    }
    while let Some((i, d)) = bo
        .iter()
        .filter_map(|d| con.find(d.0).map(|i| (i, *d)))
        .min_by_key(|(i, _)| *i)
    {
        if i == 0 || i + d.0.len() == con.len() {
            break;
        }
        phan.push(&con[..i]);
        dau.push(d);
        con = &con[i + d.0.len()..];
    }
    phan.push(con);
    (phan, dau)
}
