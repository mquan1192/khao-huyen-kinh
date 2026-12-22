//! So mọi môn với bộ mẫu đã đóng băng ở `tests/mau`, không cần Python.
//!
//! `rust/tools/golden.py <môn> --chup` ghi bộ mẫu từ kết quả đã khớp bản Python. Mỗi dòng của
//! `<môn>.jsonl.gz` là một JSON: `vao` (các đầu vào), `bam` (16 ký tự đầu của SHA-256 trên các kết
//! quả, mỗi kết quả thêm một dấu xuống dòng) và ở vài dòng có `ra` (kết quả đầy đủ, để đọc khi lệch).
//!
//! Khi cố ý đổi kết quả của một môn: chạy lại với `KHK_GHI_MAU=1` để ghi mẫu mới, rồi nêu lý do
//! trong PR. Không ghi mẫu mới chỉ để test qua.

use std::fmt::Write as _;
use std::io::{Read, Write as _};
use std::path::{Path, PathBuf};

use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// Số dòng lệch in ra nhiều nhất cho mỗi môn.
const IN_TOI_DA: usize = 5;

fn thu_muc() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/mau")
}

fn doc(tep: &Path) -> Vec<Value> {
    let nen = std::fs::read(tep).unwrap_or_else(|e| panic!("đọc {}: {e}", tep.display()));
    let mut chu = String::new();
    GzDecoder::new(nen.as_slice())
        .read_to_string(&mut chu)
        .expect("giải nén bộ mẫu");
    chu.lines()
        .map(|d| serde_json::from_str(d).expect("dòng mẫu là JSON"))
        .collect()
}

fn ghi(tep: &Path, dong: &[Value]) {
    let mut nen = GzEncoder::new(Vec::new(), Compression::best());
    for d in dong {
        writeln!(nen, "{d}").expect("nén bộ mẫu");
    }
    std::fs::write(tep, nen.finish().expect("nén bộ mẫu")).expect("ghi bộ mẫu");
}

/// Kết quả của một ca, đúng dạng `golden.py --chup` đã băm: dòng `--jsonl` của môn, hoặc mã thoát
/// và bản chữ với các khóa `<môn>-text` không có lệnh `--jsonl` riêng.
fn tinh(khoa: &str, vao: &str) -> String {
    if let Some(mon) = khoa
        .strip_suffix("-text")
        .filter(|_| !khk_cli::co_mon(khoa))
    {
        let c = khk_cli::chay_dinh_dang(mon, vao, "text").expect("môn có bản chữ");
        return format!("{}\n{}", c.ma, c.text);
    }
    khk_cli::chay_mon(khoa, vao).expect("có môn").0.to_string()
}

fn bam(ra: &[String]) -> String {
    let mut h = Sha256::new();
    for r in ra {
        h.update(r);
        h.update("\n");
    }
    h.finalize()[..8].iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

fn chuoi(v: &Value) -> Vec<String> {
    serde_json::from_value(v.clone()).expect("mảng chuỗi")
}

/// Đoạn quanh chỗ khác đầu tiên của hai chuỗi.
fn cho_khac(cu: &str, moi: &str) -> String {
    let n = cu
        .chars()
        .zip(moi.chars())
        .take_while(|(a, b)| a == b)
        .count();
    let doan = |s: &str| {
        s.chars()
            .skip(n.saturating_sub(60))
            .take(160)
            .collect::<String>()
    };
    format!("mẫu:  …{}\n    nay:  …{}", doan(cu), doan(moi))
}

fn chi_tiet(cu: Option<&Value>, ra: &[String]) -> String {
    match cu.map(chuoi) {
        Some(cu) => cu.iter().zip(ra).find(|(a, b)| a != b).map_or_else(
            || "kết quả đầy đủ giống nhau, chỉ mã băm khác (tệp mẫu hỏng?)".to_owned(),
            |(a, b)| cho_khac(a, b),
        ),
        None => format!("nay:  {}", ra[0].chars().take(200).collect::<String>()),
    }
}

fn doi_chieu(khoa: &str) {
    let tep = thu_muc().join(format!("{khoa}.jsonl.gz"));
    let mut dong = doc(&tep);
    assert!(!dong.is_empty(), "{khoa}: bộ mẫu trống");
    let mut so_lech = 0;
    let mut bao = Vec::new();
    for (i, d) in dong.iter_mut().enumerate() {
        let vao = chuoi(&d["vao"]);
        let ra: Vec<String> = vao.iter().map(|v| tinh(khoa, v)).collect();
        let moi = bam(&ra);
        if d["bam"] == moi.as_str() {
            continue;
        }
        so_lech += 1;
        if bao.len() < IN_TOI_DA {
            let dau_vao: String = vao[0].chars().take(300).collect();
            bao.push(format!(
                "dòng {}: vào {dau_vao}\n    {}",
                i + 1,
                chi_tiet(d.get("ra"), &ra)
            ));
        }
        d["bam"] = json!(moi);
        if d.get("ra").is_some() {
            d["ra"] = json!(ra);
        }
    }
    if so_lech == 0 {
        return;
    }
    if std::env::var_os("KHK_GHI_MAU").is_some_and(|v| v == "1") {
        ghi(&tep, &dong);
        return;
    }
    panic!(
        "{khoa}: {so_lech} / {} dòng mẫu lệch\n  {}",
        dong.len(),
        bao.join("\n  ")
    );
}

macro_rules! cac_mon {
    ($($ten:ident => $khoa:literal),+ $(,)?) => {
        const CAC_KHOA: &[&str] = &[$($khoa),+];
        $(#[test]
        fn $ten() {
            doi_chieu($khoa);
        })+
    };
}

cac_mon! {
    lich => "lich",
    am_lich => "am-lich",
    luc_hao => "luc-hao",
    luc_hao_text => "luc-hao-text",
    mai_hoa => "mai-hoa",
    mai_hoa_text => "mai-hoa-text",
    bat_tu => "bat-tu",
    tu_vi => "tu-vi",
    tam_thuc => "tam-thuc",
    van_menh => "van-menh",
    van_menh_md => "van-menh-md",
    phong_thuy => "phong-thuy",
    van_khan => "van-khan",
    the_co_thu => "the-co-thu",
    trach_nhat => "trach-nhat",
    trach_nhat_text => "trach-nhat-text",
}

/// Mỗi tệp mẫu đều có test đọc, để không có mẫu nào nằm đó mà không ai so.
#[test]
fn du_tep_mau() {
    let mut co: Vec<String> = std::fs::read_dir(thu_muc())
        .expect("thư mục mẫu")
        .map(|e| e.expect("tệp").file_name().to_string_lossy().into_owned())
        .collect();
    let mut can: Vec<String> = CAC_KHOA.iter().map(|k| format!("{k}.jsonl.gz")).collect();
    co.sort();
    can.sort();
    assert_eq!(co, can);
}
