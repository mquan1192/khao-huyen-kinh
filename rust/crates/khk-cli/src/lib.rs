//! Lệnh `khk`: bản Rust của các CLI Python trong `skills/*/scripts`.
//!
//! ```text
//! khk <môn> --input <tệp|->   # một yêu cầu JSON, in JSON thụt lề như bản Python, mã thoát 0 / 2
//! khk <môn> --jsonl           # mỗi dòng stdin một yêu cầu, mỗi dòng stdout một kết quả (bộ ca mẫu)
//! ```
//!
//! Lỗi trả `{"ok": false, "error": {"code", "message"}}`, không đoán thay người dùng.
//!
//! Thư viện này giữ bảng môn và cách chạy; `main.rs` chỉ gọi [`chay_lenh`], còn máy chủ
//! `khk-web` gọi [`chay_mon`] ngay trong tiến trình.

mod am_lich;
mod bat_tu;
mod dich_chung;
mod lich;
mod luc_hao;
mod mai_hoa;
mod py;
mod tam_thuc;
mod trach_nhat;
mod tri_thuc;
mod tu_vi;
mod van_menh;

use std::io::{self, BufRead, Read, Write};
use std::process::ExitCode;

use serde::Serialize;
use serde_json::{Map, Value};

/// Lỗi trả cho người gọi, cùng dạng với bản Python.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct CliError {
    code: String,
    message: String,
}

impl CliError {
    fn input(message: impl Into<String>) -> Self {
        Self {
            code: "INPUT_INVALID".into(),
            message: message.into(),
        }
    }
}

/// Kết quả thành công, đã đổi sang JSON (giữ thứ tự khóa của struct).
pub(crate) type KetQua = Value;

#[derive(Serialize)]
struct Ok<'a, T: Serialize> {
    ok: bool,
    #[serde(flatten)]
    body: &'a T,
}

#[derive(Serialize)]
struct Fail<'a> {
    ok: bool,
    error: &'a CliError,
}

/// Gói kết quả thành `{"ok": true, ...}`.
pub(crate) fn ket_qua<T: Serialize>(body: &T) -> Result<KetQua, CliError> {
    serde_json::to_value(Ok { ok: true, body }).map_err(|e| CliError::input(e.to_string()))
}

type Mon = fn(&Map<String, Value>) -> Result<KetQua, CliError>;

fn mon(ten: &str) -> Option<Mon> {
    match ten {
        "lich" => Some(lich::run),
        "am-lich" => Some(am_lich::run),
        "bat-tu" => Some(bat_tu::run),
        _ => None,
    }
}

/// Môn tự đọc cả văn bản thô (mã lỗi, lời lỗi và kết quả lỗi riêng, như CLI Python của môn đó).
type MonTho = fn(Result<&str, String>) -> Value;

fn mon_tho(ten: &str) -> Option<MonTho> {
    match ten {
        "luc-hao" => Some(luc_hao::run_tho),
        "mai-hoa" => Some(mai_hoa::run_tho),
        "tu-vi" => Some(tu_vi_tho),
        "tam-thuc" => Some(tam_thuc::chay),
        "van-menh" => Some(van_menh::run_tho),
        "van-menh-md" => Some(van_menh::run_md_tho),
        "phong-thuy" => Some(tri_thuc::phong_thuy),
        "van-khan" => Some(tri_thuc::van_khan),
        "the-co-thu" => Some(tri_thuc::the_co_thu),
        "trach-nhat" => Some(trach_nhat::chay),
        "trach-nhat-text" => Some(trach_nhat::do_ban_chu),
        _ => None,
    }
}

/// Môn có bản chữ (`--format text`): hàm đổi kết quả JSON thành chữ như `render_text` của Python.
fn ban_chu(ten: &str) -> Option<fn(&Value) -> String> {
    match ten {
        "luc-hao" => Some(luc_hao::ve_chu),
        "mai-hoa" => Some(mai_hoa::ve_chu),
        _ => None,
    }
}

/// Giá trị của `--format` (`--format x` hoặc `--format=x`); `None` nếu không khai.
fn dinh_dang(args: &[String]) -> Option<&str> {
    let mut it = args.iter().skip(1);
    while let Some(a) = it.next() {
        if a == "--format" {
            return it.next().map(String::as_str);
        }
        if let Some(v) = a.strip_prefix("--format=") {
            return Some(v);
        }
    }
    None
}

/// Câu trả lời riêng của môn khi JSON gốc đọc được nhưng không phải object (bản Python của
/// môn đó trả lỗi có vỏ `schema`, `ask_user` thay vì sập).
fn goc_khong_phai_object(ten: &str) -> Option<KetQua> {
    match ten {
        "bat-tu" => Some(bat_tu::khong_phai_object()),
        _ => None,
    }
}

#[derive(Clone, Copy)]
enum Chay {
    Doi(Mon),
    Tho(MonTho),
}

fn chay(ten: &str, f: Mon, dau_vao: &str) -> Result<KetQua, CliError> {
    let raw: Value = serde_json::from_str(dau_vao).map_err(|e| CliError::input(e.to_string()))?;
    let Value::Object(obj) = raw else {
        return goc_khong_phai_object(ten)
            .ok_or_else(|| CliError::input("JSON đầu vào phải là object"));
    };
    f(&obj)
}

fn chay_dong(ten: &str, f: Chay, dau_vao: Result<&str, String>) -> Result<KetQua, CliError> {
    match f {
        Chay::Doi(f) => chay(ten, f, dau_vao.map_err(CliError::input)?),
        Chay::Tho(f) => Ok(f(dau_vao)),
    }
}

/// Tử Vi trả lỗi có vỏ riêng (`schema`, `ask_user`); không đọc được tệp vào thì báo `INPUT_INVALID`.
fn tu_vi_tho(dau_vao: Result<&str, String>) -> Value {
    match dau_vao {
        Ok(s) => tu_vi::run(s).unwrap_or_else(|v| v),
        Err(e) => json_loi(&CliError::input(e)),
    }
}

pub(crate) fn json_loi(e: &CliError) -> Value {
    serde_json::to_value(Fail {
        ok: false,
        error: e,
    })
    .unwrap_or(Value::Null)
}

fn huong_dan() -> ExitCode {
    let mut err = io::stderr().lock();
    // Không ghi được ra stderr thì cũng không còn cách báo nào khác.
    let _ = writeln!(
        err,
        "cách dùng: khk <môn> --input <tệp|-> | khk <môn> --jsonl\nmôn: lich, am-lich, bat-tu, tu-vi, luc-hao, mai-hoa, tam-thuc, trach-nhat, van-menh, phong-thuy, van-khan, the-co-thu"
    );
    ExitCode::from(64)
}

/// Chạy một môn như `khk <ten> --input`: trả kết quả JSON và mã thoát (0 khi đạt, 2 khi lỗi).
///
/// `dau_vao` là văn bản đọc được, hoặc lời lỗi khi không đọc được tệp vào. Trả `None` khi
/// không có môn `ten`.
pub fn chay_dau_vao(ten: &str, dau_vao: Result<&str, String>) -> Option<(Value, u8)> {
    let f = mon(ten)
        .map(Chay::Doi)
        .or_else(|| mon_tho(ten).map(Chay::Tho))?;
    Some(match chay_dong(ten, f, dau_vao) {
        // Môn tự đọc văn bản thô báo lỗi bằng `"ok": false` trong kết quả; mã thoát vẫn là 2.
        Ok(v) => {
            let ma = if v.get("ok") == Some(&Value::Bool(false)) {
                2
            } else {
                0
            };
            (v, ma)
        }
        Err(e) => (json_loi(&e), 2),
    })
}

/// Chạy một môn với văn bản JSON `dau_vao`, đúng như `khk <ten> --input -` in ra: kết quả JSON
/// và mã thoát. Trả `None` khi không có môn `ten`.
pub fn chay_mon(ten: &str, dau_vao: &str) -> Option<(Value, u8)> {
    chay_dau_vao(ten, Ok(dau_vao))
}

/// Stdout và mã thoát của `khk <ten> --input - --format <dinh_dang>` với stdin là `dau_vao`
/// (bản chữ `text` của Lục Hào, Mai Hoa, Trạch Nhật; `md` của Sổ vận mệnh), như `run_mon` của
/// `web/khk_api.py` đọc từ tiến trình con. Trả `None` khi môn không có định dạng đó.
pub fn chay_dinh_dang(ten: &str, dau_vao: &str, dinh_dang: &str) -> Option<BanChu> {
    let (text, ma, loi) = match (ten, dinh_dang) {
        ("trach-nhat", "text" | "json") => {
            let args: Vec<String> = ["--input", "-", "--format", dinh_dang]
                .iter()
                .map(|s| (*s).to_owned())
                .collect();
            let (text, ma) = trach_nhat::lenh(&args, || Ok(dau_vao.to_owned()));
            (text, ma, None)
        }
        ("van-menh", "md") => {
            let (mut text, ma, loi) = van_menh::md_web(dau_vao);
            text.push('\n');
            (text, ma, loi)
        }
        ("luc-hao" | "mai-hoa", "text") => {
            let ve = ban_chu(ten)?;
            let (v, ma) = chay_mon(ten, dau_vao)?;
            let mut text = ve(&v);
            text.push('\n');
            (text, ma, None)
        }
        _ => return None,
    };
    Some(BanChu { text, ma, loi })
}

/// Kết quả của [`chay_dinh_dang`].
#[derive(Debug, Clone, PartialEq)]
pub struct BanChu {
    /// Stdout của lệnh.
    pub text: String,
    /// Mã thoát.
    pub ma: u8,
    /// Kết quả JSON có `error` khi bản chữ báo lỗi mà lần chạy JSON không thấy (bản Python sập lúc
    /// in chữ; phía Rust báo `INPUT_INVALID`). `None`: lấy lỗi bằng lần chạy JSON như `run_mon`.
    pub loi: Option<Value>,
}

/// Danh sách việc của Trạch Nhật, đúng stdout của `khk trach-nhat --list-actions`.
pub fn trach_nhat_list_actions() -> String {
    trach_nhat::lenh(&["--list-actions".to_owned()], || Ok(String::new())).0
}

/// Có môn `ten` trong lệnh `khk` hay không.
pub fn co_mon(ten: &str) -> bool {
    mon(ten).is_some() || mon_tho(ten).is_some()
}

/// Toàn bộ lệnh `khk` với tham số dòng lệnh `args` (không gồm tên chương trình).
pub fn chay_lenh(args: &[String]) -> ExitCode {
    // Sổ vận mệnh có thêm `--format md|json` (mặc định Markdown) và `--output`, như bản Python.
    if args.first().is_some_and(|m| m == "van-menh") && args.get(1).is_some_and(|a| a != "--jsonl")
    {
        return van_menh::lenh(&args[1..]);
    }
    // Trạch Nhật có thêm `--format text`, `--list-actions`, `--output`, `--engine-dir`, như bản Python.
    if args.first().is_some_and(|m| m == "trach-nhat") && trach_nhat::can_lenh_rieng(&args[1..]) {
        let (text, ma) = trach_nhat::lenh(&args[1..], || {
            let mut s = String::new();
            io::stdin().read_to_string(&mut s).map(|_| s)
        });
        if io::stdout().lock().write_all(text.as_bytes()).is_err() {
            return ExitCode::from(1);
        }
        return ExitCode::from(ma);
    }
    let Some(f) = args
        .first()
        .and_then(|m| mon(m).map(Chay::Doi).or_else(|| mon_tho(m).map(Chay::Tho)))
    else {
        return huong_dan();
    };
    let chu = match dinh_dang(args) {
        None | Some("json") => None,
        Some("text") => ban_chu(&args[0]),
        Some(x) => {
            // argparse: lựa chọn không hợp lệ thì thoát mã 2, stdout trống.
            let _ = writeln!(
                io::stderr(),
                "khk: --format: lựa chọn không hợp lệ: {x:?} (json, text)"
            );
            return ExitCode::from(2);
        }
    };
    let mut out = io::stdout().lock();
    // `--input` đứng đâu cũng được, như argparse; chỉ nhận dạng `--input X` tách rời.
    let vi_tri_input = args.iter().position(|a| a == "--input");
    match args
        .get(1)
        .map(String::as_str)
        .filter(|a| *a == "--jsonl")
        .or(vi_tri_input.map(|_| "--input"))
    {
        Some("--jsonl") => {
            for dong in io::stdin().lock().lines() {
                let Ok(dong) = dong else {
                    return ExitCode::from(1);
                };
                let v = chay_dong(&args[0], f, Ok(&dong)).unwrap_or_else(|e| json_loi(&e));
                if writeln!(out, "{v}").is_err() {
                    return ExitCode::from(1);
                }
            }
            ExitCode::SUCCESS
        }
        Some("--input") => {
            let Some(nguon) = vi_tri_input.and_then(|i| args.get(i + 1)) else {
                return huong_dan();
            };
            let dau_vao = if nguon == "-" {
                let mut s = String::new();
                io::stdin().read_to_string(&mut s).map(|_| s)
            } else {
                std::fs::read_to_string(nguon)
            };
            let (v, ma) =
                match chay_dong(&args[0], f, dau_vao.as_deref().map_err(ToString::to_string)) {
                    // Môn tự đọc văn bản thô báo lỗi bằng `"ok": false` trong kết quả; mã thoát vẫn là 2.
                    Ok(v) => {
                        let ma = if v.get("ok") == Some(&Value::Bool(false)) {
                            2
                        } else {
                            0
                        };
                        (v, ma)
                    }
                    Err(e) => (json_loi(&e), 2),
                };
            let text = match chu {
                Some(ve) => ve(&v),
                None => serde_json::to_string_pretty(&v).unwrap_or_default(),
            };
            if writeln!(out, "{text}").is_err() {
                return ExitCode::from(1);
            }
            ExitCode::from(ma)
        }
        _ => huong_dan(),
    }
}
