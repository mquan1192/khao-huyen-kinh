//! So API của `khk-web` với bộ mẫu đã đóng băng ở `tests/mau`, không cần Python.
//!
//! `rust/tools/golden_web.py --chup` ghi bộ mẫu từ các câu trả lời đã khớp `web/server.py`. Dòng đầu
//! của `<hồ sơ>.jsonl.gz` là biến môi trường của máy chủ; mỗi dòng sau là một yêu cầu (`pt`, `dd`,
//! `h`, `than`; `tep` là nội dung `KHK_HOM_NAY_FILE` trước khi gửi) và câu trả lời (`ma`, `dau` là các
//! header được so, `bam` là 16 ký tự đầu SHA-256 của thân). Yêu cầu gửi tuần tự, đúng thứ tự: giới hạn
//! và khóa theo IP tính dồn qua các dòng.
//!
//! Khi cố ý đổi câu trả lời: chạy lại với `KHK_GHI_MAU=1` để ghi mẫu mới, rồi nêu lý do trong PR.
#![cfg(feature = "test-hooks")]

use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::{Read, Write as _};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use khk_web::{CauHinh, May};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

const PHIEN_BAN: &str = include_str!("../../../../skills/khao-huyen-kinh/VERSION");

/// Header được so, cùng danh sách `HEADER_SO` của `golden_web.py`.
const HEADER_SO: &[&str] = &[
    "content-type",
    "cache-control",
    "etag",
    "location",
    "connection",
    "vary",
    "access-control-allow-origin",
    "access-control-allow-methods",
    "access-control-allow-headers",
    "access-control-max-age",
    "x-content-type-options",
    "referrer-policy",
    "content-security-policy",
    "permissions-policy",
    "cross-origin-opener-policy",
    "cross-origin-resource-policy",
    "x-robots-tag",
    "strict-transport-security",
];

struct TraLoi {
    ma: u16,
    dau: HashMap<String, String>,
    than: Vec<u8>,
}

fn mo(env: &HashMap<String, String>) -> u16 {
    let mut env = env.clone();
    env.insert("KHK_HOST".to_owned(), "127.0.0.1".to_owned());
    env.insert("KHK_PORT".to_owned(), "0".to_owned());
    let cfg = CauHinh::tu_env(&env).expect("cấu hình");
    let cong = khk_web::mo_cong(khk_web::dia_chi(&cfg).expect("địa chỉ")).expect("mở cổng");
    let port = cong.local_addr().expect("cổng").port();
    tokio::spawn(khk_web::chay(cong, Arc::new(May::new(cfg))));
    port
}

/// Gửi một yêu cầu HTTP/1.1 thô, không thêm header nào ngoài `Host` và `Content-Length`.
fn gui(port: u16, pt: &str, dd: &str, h: &[(String, String)], than: Option<&[u8]>) -> TraLoi {
    let mut dau = format!("{pt} {dd} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n");
    for (k, v) in h {
        let _ = write!(dau, "{k}: {v}\r\n");
    }
    let co_do_dai = h.iter().any(|(k, _)| {
        k.eq_ignore_ascii_case("content-length") || k.eq_ignore_ascii_case("transfer-encoding")
    });
    if let Some(t) = than.filter(|_| !co_do_dai) {
        let _ = write!(dau, "Content-Length: {}\r\n", t.len());
    }
    dau.push_str("\r\n");
    let mut s = TcpStream::connect(("127.0.0.1", port)).expect("kết nối");
    s.set_read_timeout(Some(Duration::from_secs(60)))
        .expect("thời gian chờ");
    let mut goi = dau.into_bytes();
    goi.extend_from_slice(than.unwrap_or_default());
    s.write_all(&goi).expect("gửi");

    let mut nhan = Vec::new();
    let mut phan = vec![0u8; 65536];
    let cuoi = loop {
        if let Some(i) = nhan.windows(4).position(|w| w == b"\r\n\r\n") {
            break i;
        }
        let n = s.read(&mut phan).expect("nhận");
        assert!(n > 0, "máy chủ đóng kết nối trước khi trả lời: {pt} {dd}");
        nhan.extend_from_slice(&phan[..n]);
    };
    let mut than_tl = nhan.split_off(cuoi + 4);
    let chu = String::from_utf8_lossy(&nhan[..cuoi]).into_owned();
    let mut dong = chu.split("\r\n");
    let ma: u16 = dong
        .next()
        .and_then(|d| d.split(' ').nth(1))
        .and_then(|m| m.parse().ok())
        .expect("mã trạng thái");
    let mut dau_tl = HashMap::new();
    for (k, v) in dong.filter_map(|d| d.split_once(':')) {
        dau_tl
            .entry(k.trim().to_lowercase())
            .or_insert_with(|| v.trim().to_owned());
    }
    if pt == "HEAD" || ma == 204 || ma == 304 {
        than_tl.clear();
    } else {
        let dai = dau_tl
            .get("content-length")
            .map(|n| n.parse::<usize>().expect("Content-Length"));
        while dai.is_none_or(|n| than_tl.len() < n) {
            let n = s.read(&mut phan).expect("nhận thân");
            if n == 0 {
                break;
            }
            than_tl.extend_from_slice(&phan[..n]);
        }
    }
    TraLoi {
        ma,
        dau: dau_tl,
        than: than_tl,
    }
}

/// Mã băm thân, sau khi thay số phiên bản bằng chữ cố định (health, xuat-md có ghi phiên bản).
fn bam(than: &[u8]) -> String {
    let pb = PHIEN_BAN.trim().as_bytes();
    let mut sach = Vec::with_capacity(than.len());
    let mut i = 0;
    while i < than.len() {
        if than[i..].starts_with(pb) {
            sach.extend_from_slice(b"<phien-ban>");
            i += pb.len();
        } else {
            sach.push(than[i]);
            i += 1;
        }
    }
    Sha256::digest(&sach)[..8]
        .iter()
        .fold(String::new(), |mut s, b| {
            let _ = write!(s, "{b:02x}");
            s
        })
}

fn hex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).expect("hex"))
        .collect()
}

/// Trường byte: `<khoa>` là chữ UTF-8, `<khoa>_hex` là byte bất kỳ.
fn byte(d: &Value, khoa: &str) -> Option<Vec<u8>> {
    d.get(khoa)
        .and_then(Value::as_str)
        .map(|s| s.as_bytes().to_vec())
        .or_else(|| {
            d.get(format!("{khoa}_hex"))
                .and_then(Value::as_str)
                .map(hex)
        })
}

fn tep_mau(ho_so: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/mau/{ho_so}.jsonl.gz"))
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

/// Một yêu cầu của bộ mẫu: gửi, trả các chỗ lệch và ghi câu trả lời mới vào `d`.
fn so(port: u16, d: &mut Value, tep: Option<&Path>) -> Vec<String> {
    if let Some(tep) = tep {
        match byte(d, "tep") {
            Some(nd) => std::fs::write(tep, nd).expect("ghi KHK_HOM_NAY_FILE"),
            None => {
                let _ = std::fs::remove_file(tep);
            }
        }
    }
    let h: Vec<(String, String)> = serde_json::from_value(d["h"].clone()).expect("header");
    let than = byte(d, "than");
    let chu = |k: &str| d[k].as_str().expect("chuỗi").to_owned();
    let tl = gui(port, &chu("pt"), &chu("dd"), &h, than.as_deref());

    let mut lech = Vec::new();
    if d["ma"] != tl.ma {
        lech.push(format!("mã {} ≠ {}", d["ma"], tl.ma));
        d["ma"] = json!(tl.ma);
    }
    if d.get("bam").is_none() {
        return lech; // tệp tĩnh ở hồ sơ gioi-han: chỉ so mã
    }
    let dau: Map<String, Value> = HEADER_SO
        .iter()
        .filter_map(|k| tl.dau.get(*k).map(|v| ((*k).to_owned(), json!(v))))
        .collect();
    let dau = Value::Object(dau);
    for k in HEADER_SO {
        if d["dau"].get(k) != dau.get(k) {
            lech.push(format!("{k}: {:?} ≠ {:?}", d["dau"].get(k), dau.get(k)));
        }
    }
    d["dau"] = dau;
    let moi = bam(&tl.than);
    if d["bam"] != moi.as_str() {
        let doan: String = String::from_utf8_lossy(&tl.than)
            .chars()
            .take(200)
            .collect();
        lech.push(format!("thân khác, nay: {doan}"));
        d["bam"] = json!(moi);
    }
    lech
}

async fn doi_chieu(ho_so: &'static str) {
    let tep_nen = tep_mau(ho_so);
    let mut dong = doc(&tep_nen);
    let mut env: HashMap<String, String> =
        serde_json::from_value(dong[0]["env"].clone()).expect("biến môi trường");
    let tep = env.contains_key("KHK_HOM_NAY_FILE").then(|| {
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{ho_so}-{}.json", std::process::id()))
    });
    if let Some(t) = &tep {
        env.insert("KHK_HOM_NAY_FILE".to_owned(), t.display().to_string());
    }
    let port = mo(&env);
    let (dong, lech) = tokio::task::spawn_blocking(move || {
        let mut lech = Vec::new();
        for d in dong.iter_mut().skip(1) {
            let l = so(port, d, tep.as_deref());
            if !l.is_empty() {
                lech.push(format!("{}: {}", d["nhan"], l.join("; ")));
            }
        }
        if let Some(t) = &tep {
            let _ = std::fs::remove_file(t);
        }
        (dong, lech)
    })
    .await
    .expect("gửi yêu cầu");
    assert!(dong.len() > 1, "{ho_so}: bộ mẫu trống");
    if lech.is_empty() {
        return;
    }
    if std::env::var_os("KHK_GHI_MAU").is_some_and(|v| v == "1") {
        let mut nen = GzEncoder::new(Vec::new(), Compression::best());
        for d in &dong {
            writeln!(nen, "{d}").expect("nén bộ mẫu");
        }
        std::fs::write(&tep_nen, nen.finish().expect("nén bộ mẫu")).expect("ghi bộ mẫu");
        return;
    }
    panic!(
        "{ho_so}: {} / {} yêu cầu lệch\n  {}",
        lech.len(),
        dong.len() - 1,
        lech[..lech.len().min(8)].join("\n  ")
    );
}

macro_rules! cac_ho_so {
    ($($ten:ident => $ho_so:literal),+ $(,)?) => {
        const CAC_HO_SO: &[&str] = &[$($ho_so),+];
        $(#[tokio::test(flavor = "multi_thread")]
        async fn $ten() {
            doi_chieu($ho_so).await;
        })+
    };
}

cac_ho_so! {
    mac_dinh => "mac-dinh",
    bao_ve => "bao-ve",
    gioi_han => "gioi-han",
    nhieu_ca => "nhieu-ca",
    ghep => "ghep",
    hom_nay_tep => "hom-nay-tep",
}

/// Mỗi tệp mẫu đều có test đọc.
#[test]
fn du_tep_mau() {
    let mut co: Vec<String> = std::fs::read_dir(tep_mau("x").parent().expect("thư mục"))
        .expect("thư mục mẫu")
        .map(|e| e.expect("tệp").file_name().to_string_lossy().into_owned())
        .collect();
    let mut can: Vec<String> = CAC_HO_SO.iter().map(|k| format!("{k}.jsonl.gz")).collect();
    co.sort();
    can.sort();
    assert_eq!(co, can);
}

/// Trần kết nối và thời gian chờ socket, như hồ sơ `ket-noi` của `golden_web.py`: kết nối quá trần
/// bị đóng ngay; kết nối im lặng bị đóng sau thời gian chờ; thân gửi thiếu nhận 500 `INTERNAL`.
#[tokio::test(flavor = "multi_thread")]
async fn ket_noi() {
    let env = [("KHK_MAX_CONNECTIONS", "2"), ("KHK_IO_TIMEOUT_S", "1")]
        .map(|(k, v)| (k.to_owned(), v.to_owned()));
    let port = mo(&HashMap::from(env));
    let noi = move || {
        let s = TcpStream::connect(("127.0.0.1", port)).expect("kết nối");
        s.set_read_timeout(Some(Duration::from_secs(10)))
            .expect("thời gian chờ");
        s
    };
    // Bị đóng: đọc được 0 byte, hoặc lỗi reset khi máy chủ đóng lúc còn dữ liệu chưa đọc.
    let bi_dong = |s: &mut TcpStream| match s.read(&mut [0u8; 100]) {
        Ok(n) => n == 0,
        Err(e) => e.kind() == std::io::ErrorKind::ConnectionReset,
    };
    tokio::task::spawn_blocking(move || {
        let mut giu = [noi(), noi()];
        let bat_dau = Instant::now();
        std::thread::sleep(Duration::from_millis(200));
        let mut ba = noi();
        let _ = ba.write_all(b"GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
        assert!(bi_dong(&mut ba), "kết nối thứ 3 phải bị đóng");
        assert!(bi_dong(&mut giu[0]), "kết nối im lặng phải bị đóng");
        let cho = bat_dau.elapsed();
        assert!(
            cho > Duration::from_millis(700) && cho < Duration::from_secs(5),
            "đóng sau {cho:?}, cần khoảng 1 giây"
        );
        drop(giu);
        std::thread::sleep(Duration::from_millis(300));

        let mut s = noi();
        s.write_all(
            b"POST /api/lich HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: 10\r\n\r\n{}",
        )
        .expect("gửi");
        let mut tra = String::new();
        s.read_to_string(&mut tra).expect("nhận");
        assert!(
            tra.starts_with("HTTP/1.1 500 ") && tra.contains("\"INTERNAL\""),
            "{tra}"
        );
    })
    .await
    .expect("luồng thử");
}
