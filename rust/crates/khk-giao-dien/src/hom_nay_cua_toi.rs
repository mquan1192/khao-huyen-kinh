//! Hôm nay của tôi (`/hom-nay-cua-toi`): ngày đang xem xung hay hợp với tuổi của người trong sổ, hai tuần
//! tới và các việc sắp nhắc.
//!
//! Trang giống nhau với mọi người xem: lịch 14 ngày và vòng 12 chi. Phần riêng của từng người là các đoạn
//! [`rieng`], [`gon`] do `GET /api/hom-nay-cua-toi` trả; `hom-nay-cua-toi.js` đặt vào chỗ có `data-cho` cùng
//! tên. Trang này không nằm trong [`crate::Man`] nên không có trong menu và `sitemap.xml`.

use serde_json::Value;

use crate::dung_chung::{TIEU_DE_THU, dung, khung_gio, lien_ket_van_khan, mang, s, so};
use crate::html::Html;
use crate::khung::{self, BoiCanh, Man, TrangPhu, bieu_tuong, thuat_ngu};
use crate::ngay::{self, NgayDuong};
use crate::so_cua_toi;
use crate::trang_chu::cung_tron;

/// Đường dẫn của trang, không có `/` đầu.
pub const DUONG_DAN: &str = "hom-nay-cua-toi";
/// Số ngày của lưới "Hai tuần tới", kể cả hôm nay.
pub const SO_NGAY: usize = 14;
/// Số ngày nhìn trước của mục "Sắp tới".
pub const SAP_TOI: i64 = 45;
/// Số dòng nhiều nhất của mục "Sắp tới".
const SAP_TOI_DA: usize = 10;
/// Số người hiện ngay; phần còn lại gập.
const NGUOI_HIEN: usize = 6;
/// Số tên viết ra trong một câu.
const TEN_HIEN: usize = 3;

const CHI: [&str; 12] = [
    "Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi",
];

const PHU: TrangPhu = TrangPhu {
    duong_dan: DUONG_DAN,
    ma: "hom-nay-cua-toi",
    css: "css/hom-nay-cua-toi.css",
    js: Some("hom-nay-cua-toi.js"),
};

/// Một ngày của lưới.
#[derive(Debug, Clone)]
pub struct Ngay {
    /// Ngày trong `POST /api/lich-thang` (`date`, `lunar`, `ganzhi`, `than`, `truc`, `folk`).
    pub lich: Value,
    /// Vị trí của chi ngày, Tý là 0.
    pub chi: usize,
    /// 12 giờ của ngày, Tý → Hợi (`branch_vi`, `window`, `hoang_dao`).
    pub gio: Vec<Value>,
}

impl Ngay {
    fn can_chi(&self) -> &str {
        s(&self.lich["ganzhi"]["day"], "vi")
    }

    fn hoang_dao(&self) -> bool {
        dung(&self.lich["than"], "hoang_dao")
    }
}

/// Quan hệ giữa can chi của ngày và can chi năm sinh.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuanHe {
    /// Không xung, không hợp.
    Khong,
    /// Tam hợp.
    TamHop,
    /// Lục hợp.
    LucHop,
    /// Hai chi xung nhau.
    Xung,
    /// Chi xung, can của ngày khắc can năm sinh.
    XungNang,
}

impl QuanHe {
    const TAT_CA: [Self; 5] = [
        Self::Khong,
        Self::TamHop,
        Self::LucHop,
        Self::Xung,
        Self::XungNang,
    ];

    /// Mã một chữ, dùng trong `data-kq`.
    fn ma(self) -> &'static str {
        match self {
            Self::Khong => "-",
            Self::TamHop => "t",
            Self::LucHop => "l",
            Self::Xung => "x",
            Self::XungNang => "n",
        }
    }

    fn ten(self) -> &'static str {
        match self {
            Self::Khong => "Bình thường",
            Self::TamHop => "Tam hợp",
            Self::LucHop => "Lục hợp",
            Self::Xung => "Xung tuổi",
            Self::XungNang => "Xung nặng",
        }
    }

    fn la_xung(self) -> bool {
        matches!(self, Self::Xung | Self::XungNang)
    }

    fn la_hop(self) -> bool {
        matches!(self, Self::TamHop | Self::LucHop)
    }

    fn lop(self) -> &'static str {
        if self.la_xung() {
            "xau"
        } else if self.la_hop() {
            "tot"
        } else {
            "vua"
        }
    }
}

/// Đại hạn đang chạy và cung Thái Tuế của năm, theo lá số Tử Vi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Han {
    /// Tuổi mụ đầu và cuối đại hạn, tên cung; trống khi chưa vào đại hạn đầu.
    pub dai_han: Option<(i64, i64, String)>,
    /// Can chi của năm và cung Thái Tuế.
    pub thai_tue: Option<(String, String)>,
}

/// Một người trong sổ.
#[derive(Debug, Clone)]
pub struct Nguoi {
    /// Mã lá số trong sổ.
    pub id: u64,
    /// Tên gợi nhớ.
    pub ten: String,
    /// Can chi năm sinh, và vị trí của chi (Tý là 0).
    pub tuoi: String,
    /// Vị trí của chi năm sinh.
    pub chi: usize,
    /// Tuổi mụ trong năm âm hiện tại.
    pub tuoi_mu: i64,
    /// Quan hệ với từng ngày của lưới.
    pub kq: Vec<QuanHe>,
    /// Trống khi không rõ giờ sinh.
    pub han: Option<Han>,
}

/// Một việc sắp tới.
#[derive(Debug, Clone)]
pub struct Viec {
    /// Ngày dương `YYYY-MM-DD`.
    pub ngay: String,
    /// Loại việc.
    pub loai: LoaiViec,
}

/// Loại của một việc sắp tới.
#[derive(Debug, Clone)]
pub enum LoaiViec {
    /// Giỗ, lễ, mùng 1, rằm: tên, ngày âm `12/12`, mã bài văn khấn.
    Le {
        /// Tên.
        ten: String,
        /// Ngày âm.
        am: String,
        /// Mã bài văn khấn.
        bai: Option<&'static str>,
    },
    /// Ngày tốt người dùng đã chọn, với tên việc do người dùng gõ.
    NgayTot(String),
    /// Một người trong sổ sang đại hạn mới.
    DaiHan {
        /// Mã lá số.
        id: u64,
        /// Tên gợi nhớ.
        ten: String,
        /// Tuổi đầu, tuổi cuối và cung của đại hạn mới.
        han: (i64, i64, String),
    },
}

/// Dữ liệu riêng của một người đang đăng nhập.
#[derive(Debug, Clone)]
pub struct Rieng<'a> {
    /// Các ngày của lưới, bắt đầu từ hôm nay.
    pub ngay: &'a [Ngay],
    /// Người trong sổ.
    pub nguoi: &'a [Nguoi],
    /// Số lá số không tính được.
    pub bo: usize,
    /// Việc sắp tới, xếp theo ngày.
    pub viec: &'a [Viec],
    /// Người dùng đã bật đồng bộ Nhắc ngày.
    pub co_nhac: bool,
}

// ------------------------------------------------------------------ mảnh dùng chung

fn dau(h: &mut Html, lop: &str) {
    h.the(
        "i",
        &[("class", &format!("dh {lop}")), ("aria-hidden", "true")],
        |_| {},
    );
}

fn nut(h: &mut Html, lop: &str, href: &str, chu: &str) {
    h.the_chu("a", &[("class", lop), ("href", href)], chu);
}

fn dau_the(h: &mut Html, id: &str, ten: &str, them: impl FnOnce(&mut Html)) {
    h.the("div", &[("class", "hn-dau")], |h| {
        h.the_chu("h2", &[("id", id)], ten);
        them(h);
    });
}

// ------------------------------------------------------------------ trang chung

fn mot_ngay(h: &mut Html, i: usize, n: &Ngay, gio_nay: u32) {
    let so_i = i.to_string();
    let chi = n.chi.to_string();
    let mut tt = vec![
        ("class", "hn-ngay"),
        ("data-i", so_i.as_str()),
        ("data-chi", chi.as_str()),
    ];
    if i > 0 {
        tt.push(("hidden", ""));
    }
    let d = NgayDuong::doc(s(&n.lich, "date"));
    h.the("div", &tt, |h| {
        h.the("div", &[("class", "hn-so")], |h| {
            if let Some(d) = d {
                h.the_chu("strong", &[], &d.ngay.to_string());
                h.the("p", &[], |h| {
                    h.the_chu("b", &[], d.thu());
                    h.the_chu("span", &[], &format!("tháng {} · {}", d.thang, d.nam));
                });
            }
        });
        let am = &n.lich["lunar"];
        h.the("div", &[("class", "hn-am")], |h| {
            h.the("p", &[], |h| {
                let nhuan = if dung(am, "is_leap") { " nhuận" } else { "" };
                h.the_chu(
                    "b",
                    &[],
                    &format!("{}/{}{nhuan}", so(am, "day"), so(am, "month")),
                );
                h.chu(" ");
                thuat_ngu(h, "Âm lịch", "âm lịch");
                h.chu(" · ");
                h.the_chu("span", &[("class", "nw")], s(am, "year_vi"));
                h.chu(" · ");
                h.the_chu("span", &[("class", "nw")], &format!("ngày {}", n.can_chi()));
            });
            let hd = n.hoang_dao();
            h.the(
                "p",
                &[("class", if hd { "hn-hd tot" } else { "hn-hd" })],
                |h| {
                    dau(h, if hd { "tot" } else { "rong" });
                    thuat_ngu(
                        h,
                        "Ngày hoàng đạo",
                        if hd { "Hoàng đạo" } else { "Hắc đạo" },
                    );
                    h.chu(&format!(" · {}", s(&n.lich["than"], "vi")));
                    if n.lich["truc"].is_object() {
                        h.chu(" · ");
                        thuat_ngu(h, "Thập nhị trực", "trực");
                        h.chu(&format!(" {}", s(&n.lich["truc"], "vi")));
                    }
                },
            );
            let dan: Vec<&str> = mang(&n.lich, "folk").iter().map(|f| s(f, "vi")).collect();
            if !dan.is_empty() {
                h.the("p", &[], |h| {
                    h.the_chu("span", &[], "Dân gian kiêng:");
                    h.chu(" ");
                    h.the_chu("span", &[], &dan.join(", "));
                });
            }
        });
        gio_hoang_dao(h, n, (i == 0).then_some(gio_nay));
    });
}

/// Sáu giờ hoàng đạo; `gio_nay` (0–23) có khi là hôm nay: mờ giờ đã qua, viền giờ kế tiếp.
fn gio_hoang_dao(h: &mut Html, n: &Ngay, gio_nay: Option<u32>) {
    h.the("div", &[("class", "hn-gio")], |h| {
        h.the_chu("small", &[], "Giờ hoàng đạo");
        h.the("ul", &[], |h| {
            let mut da_co_ke = false;
            for g in n.gio.iter().filter(|g| dung(g, "hoang_dao")) {
                let w = s(g, "window");
                let mo: u32 = w.get(..2).and_then(|x| x.parse().ok()).unwrap_or(0);
                // Giờ Tý của ngày bắt đầu từ 23 giờ hôm trước nên hết lúc 1 giờ.
                let het = if mo == 23 { 1 } else { mo + 2 };
                let lop = match gio_nay {
                    Some(t) if t >= het => "qua",
                    Some(_) if !da_co_ke => {
                        da_co_ke = true;
                        "ke"
                    }
                    _ => "",
                };
                h.the("li", &[("class", lop)], |h| {
                    h.the_chu("b", &[], s(g, "branch_vi"));
                    h.the_chu("span", &[], &khung_gio(w));
                });
            }
        });
    });
}

fn vong(h: &mut Html, chi_ngay: usize) {
    h.the(
        "div",
        &[
            ("class", "hn-vong"),
            ("role", "img"),
            (
                "aria-label",
                "Vòng 12 chi: người trong sổ đứng ở chi năm sinh, nối tới chi của ngày",
            ),
        ],
        |h| {
            h.the(
                "svg",
                &[("viewBox", "0 0 200 200"), ("aria-hidden", "true")],
                |h| {
                    for i in 0..12 {
                        let lop = if i == chi_ngay {
                            "cung la-ngay"
                        } else {
                            "cung"
                        };
                        h.the("path", &[("class", lop), ("d", &cung_tron(i))], |_| {});
                    }
                    h.the("g", &[("id", "hn-noi")], |_| {});
                },
            );
            for (i, ten) in CHI.iter().enumerate() {
                let lop = format!("chi c{i}{}", if i == chi_ngay { " la-ngay" } else { "" });
                h.the_chu("span", &[("class", &lop)], ten);
            }
            h.the("div", &[("data-cho", "vong"), ("class", "hn-ai")], |h| {
                h.the_chu("span", &[("class", "nguoi c6 cho")], "Bạn");
            });
            h.the("span", &[("class", "giua")], |h| {
                h.the_chu("small", &[], "ngày");
                for (i, ten) in CHI.iter().enumerate() {
                    let mut tt = vec![("data-chi", i.to_string())];
                    if i != chi_ngay {
                        tt.push(("hidden", String::new()));
                    }
                    let tt: Vec<_> = tt.iter().map(|(k, v)| (*k, v.as_str())).collect();
                    h.the_chu("b", &tt, ten);
                }
            });
        },
    );
}

fn khach(h: &mut Html, bc: &BoiCanh<'_>) {
    h.the("div", &[("class", "hn-tin hn-khach")], |h| {
        h.the_chu("b", &[], "Hôm nay có hợp tuổi bạn không?");
        h.the_chu(
            "p",
            &[],
            "Đăng nhập rồi lưu lá số một lần. Lần sau mở trang là thấy ngay.",
        );
        let href = format!("/auth/login?next={}", bc.lien_ket(DUONG_DAN));
        h.the_chu(
            "a",
            &[("class", "nut"), ("href", &href), ("rel", "nofollow")],
            "Đăng nhập",
        );
    });
}

fn the_ngay(h: &mut Html, bc: &BoiCanh<'_>, ds: &[Ngay], gio_nay: u32) {
    h.the(
        "section",
        &[("class", "wg hn-the"), ("aria-labelledby", "h-ngay")],
        |h| {
            h.the_chu("h2", &[("id", "h-ngay"), ("class", "vh")], "Ngày đang xem");
            h.the("div", &[("class", "hn-chu")], |h| {
                for (i, n) in ds.iter().enumerate() {
                    mot_ngay(h, i, n, gio_nay);
                }
            });
            h.the("div", &[("class", "hn-kq")], |h| {
                khach(h, bc);
                h.the(
                    "div",
                    &[
                        ("class", "hn-toi"),
                        ("data-cho", "tin"),
                        ("aria-live", "polite"),
                    ],
                    |h| {
                        h.the("div", &[("class", "hn-tin")], |h| {
                            h.the_chu("p", &[("role", "status")], "Đang mở sổ của bạn…");
                        });
                    },
                );
            });
            vong(h, ds.first().map_or(0, |n| n.chi));
        },
    );
}

fn hai_tuan(h: &mut Html, ds: &[Ngay]) {
    h.the(
        "section",
        &[("class", "wg hn-tuan"), ("aria-labelledby", "h-tuan")],
        |h| {
            dau_the(h, "h-tuan", "Hai tuần tới", |h| {
                h.the_chu(
                    "button",
                    &[
                        ("type", "button"),
                        ("class", "nut phu"),
                        ("id", "hn-ve"),
                        ("hidden", ""),
                    ],
                    "Về hôm nay",
                );
            });
            let thu: Vec<usize> = ds
                .iter()
                .filter_map(|n| NgayDuong::doc(s(&n.lich, "date")))
                .map(|d| usize::try_from((d.so_ngay() + 3).rem_euclid(7)).unwrap_or(0))
                .collect();
            h.the("div", &[("class", "thu"), ("aria-hidden", "true")], |h| {
                for t in &thu {
                    h.the_chu("span", &[], TIEU_DE_THU[*t]);
                }
            });
            h.the("div", &[("class", "luoi")], |h| {
                for (i, n) in ds.iter().enumerate() {
                    o_ngay(h, i, n);
                }
            });
            h.the("p", &[("class", "chu-thich")], |h| {
                for (lop, ten) in [("tot", "Hoàng đạo"), ("rong", "Hắc đạo")] {
                    h.the("span", &[], |h| {
                        dau(h, lop);
                        h.the_chu("span", &[], ten);
                    });
                }
                h.the("span", &[("class", "hn-toi")], |h| {
                    dau(h, "xau");
                    h.the_chu("span", &[], "Xung tuổi người trong sổ");
                });
                h.the("span", &[("class", "hn-toi")], |h| {
                    bieu_tuong(h, "i-nhac");
                    h.the_chu("span", &[], "Có việc cần nhắc");
                });
            });
        },
    );
}

fn o_ngay(h: &mut Html, i: usize, n: &Ngay) {
    let Some(d) = NgayDuong::doc(s(&n.lich, "date")) else {
        return;
    };
    let am = &n.lich["lunar"];
    let so_i = i.to_string();
    h.the(
        "button",
        &[
            ("type", "button"),
            ("class", "o"),
            ("data-i", &so_i),
            ("aria-pressed", if i == 0 { "true" } else { "false" }),
        ],
        |h| {
            h.the_chu("span", &[("class", "vh")], d.thu());
            h.the_chu("b", &[], &d.ngay.to_string());
            h.the_chu(
                "small",
                &[],
                &format!("{}/{}", so(am, "day"), so(am, "month")),
            );
            h.the("span", &[("class", "dhs")], |h| {
                let hd = n.hoang_dao();
                dau(h, if hd { "tot" } else { "rong" });
                h.the_chu(
                    "span",
                    &[("class", "vh")],
                    if hd { "Hoàng đạo" } else { "Hắc đạo" },
                );
                h.the("span", &[("class", "co-xung"), ("hidden", "")], |h| {
                    dau(h, "xau");
                    h.the_chu("span", &[("class", "vh")], "Xung tuổi người trong sổ");
                });
                h.the("span", &[("class", "co-nhac"), ("hidden", "")], |h| {
                    bieu_tuong(h, "i-nhac");
                    h.the_chu("span", &[("class", "vh")], "Có việc cần nhắc");
                });
            });
        },
    );
}

fn cot_phai(h: &mut Html, bc: &BoiCanh<'_>) {
    h.the(
        "section",
        &[("class", "wg hn-khach"), ("aria-labelledby", "h-moi")],
        |h| {
            h.the_chu("h2", &[("id", "h-moi")], "Đăng nhập thì có thêm");
            h.the("ul", &[("class", "hn-moi")], |h| {
                for (hinh, chu) in [
                    (
                        "i-hoptuoi",
                        "Ngày hợp, ngày xung với tuổi từng người trong nhà",
                    ),
                    (
                        "i-nhac",
                        "Giỗ, rằm, mùng 1 và ngày tốt đã chọn, kèm văn khấn",
                    ),
                    ("i-laso", "Lá số cả nhà, mở lại được trên mọi máy"),
                ] {
                    h.the("li", &[], |h| {
                        bieu_tuong(h, hinh);
                        h.the_chu("span", &[], chu);
                    });
                }
            });
            h.the_chu(
                "p",
                &[("class", "mu")],
                "Xem lá số, lịch và các mục khác không cần đăng nhập.",
            );
        },
    );
    h.the(
        "section",
        &[("class", "wg hn-toi"), ("aria-labelledby", "h-nha")],
        |h| {
            dau_the(h, "h-nha", "Người trong sổ", |h| {
                nut(h, "nut phu", &bc.lien_ket(so_cua_toi::DUONG_DAN), "Mở sổ");
            });
            h.the("div", &[("data-cho", "nha"), ("class", "hn-nha")], |_| {});
        },
    );
    h.the(
        "section",
        &[("class", "wg hn-toi hn-lich"), ("aria-labelledby", "h-sap")],
        |h| {
            dau_the(h, "h-sap", "Sắp tới", |h| {
                nut(
                    h,
                    "nut phu",
                    &bc.lien_ket(Man::NhacNgay.duong_dan()),
                    "Thêm ngày nhắc",
                );
            });
            h.the("div", &[("data-cho", "sap")], |_| {});
        },
    );
}

/// Các chữ `hom-nay-cua-toi.js` chép vào trang, để máy chủ dịch được.
fn mau(h: &mut Html) {
    h.the("template", &[("id", "hn-mau")], |h| {
        for q in QuanHe::TAT_CA {
            h.the_chu("span", &[("data-kq", q.ma()), ("class", q.lop())], q.ten());
        }
        h.the("div", &[("class", "hn-tin"), ("data-loi", "")], |h| {
            h.the_chu("b", &[], "Chưa mở được sổ của bạn");
            h.the_chu(
                "p",
                &[],
                "Lịch hai tuần tới vẫn xem được. Kiểm tra mạng rồi thử lại.",
            );
            h.the_chu(
                "button",
                &[("type", "button"), ("class", "nut phu")],
                "Thử lại",
            );
        });
    });
}

/// Trang Hôm nay của tôi. `ds` là [`SO_NGAY`] ngày từ hôm nay; `gio_nay` là giờ hiện tại (0–23); `con` là
/// số giây tới lúc trang cần tải lại (hết canh giờ hoặc sang ngày).
pub fn trang(bc: &BoiCanh<'_>, ds: &[Ngay], gio_nay: u32, con: i64) -> String {
    let con = con.to_string();
    khung::trang_phu(bc, "Hôm nay của tôi", &PHU, |h| {
        h.the(
            "section",
            &[
                ("class", "scr hn-trang"),
                ("aria-labelledby", "h-hnct"),
                ("data-con", &con),
            ],
            |h| {
                h.the("header", &[("class", "tieu")], |h| {
                    h.the_chu("h1", &[("id", "h-hnct")], "Hôm nay của tôi");
                });
                h.the("div", &[("class", "hn-luoi")], |h| {
                    h.the("div", &[("class", "hn-cot")], |h| {
                        the_ngay(h, bc, ds, gio_nay);
                        hai_tuan(h, ds);
                    });
                    h.the("div", &[("class", "hn-cot")], |h| cot_phai(h, bc));
                });
                h.the_chu(
                    "p",
                    &[("class", "hn-ghi mu")],
                    "Xung, hợp tính theo can chi của ngày và can chi năm sinh, đổi năm ở tiết Lập Xuân. Đây không phải vận cả ngày.",
                );
                mau(h);
            },
        );
    })
}

// ------------------------------------------------------------------ đoạn riêng

/// "Vợ, Ba, Má" và số người còn lại.
fn gop_ten(xs: &[&Nguoi]) -> (String, usize) {
    let ten: Vec<&str> = xs.iter().take(TEN_HIEN).map(|n| n.ten.as_str()).collect();
    (ten.join(", "), xs.len().saturating_sub(TEN_HIEN))
}

fn cau_ten(dau: &str, xs: &[&Nguoi]) -> String {
    let (ten, con) = gop_ten(xs);
    if con == 0 {
        format!("{dau} {ten}")
    } else {
        format!("{dau} {ten} và {con} người khác")
    }
}

/// Các tuổi khác nhau: "Giáp Dần, Bính Dần".
fn gop_tuoi(xs: &[&Nguoi]) -> String {
    let mut ds: Vec<&str> = Vec::new();
    for n in xs {
        if !ds.contains(&n.tuoi.as_str()) {
            ds.push(&n.tuoi);
        }
    }
    ds.join(", ")
}

fn xung_hop(nguoi: &[Nguoi], i: usize) -> (Vec<&Nguoi>, Vec<&Nguoi>) {
    let loc = |f: fn(QuanHe) -> bool| {
        nguoi
            .iter()
            .filter(|n| n.kq.get(i).copied().is_some_and(f))
            .collect()
    };
    (loc(QuanHe::la_xung), loc(QuanHe::la_hop))
}

/// Dấu và câu chính của một ngày.
fn cau_chinh(i: usize, xung: &[&Nguoi], hop: &[&Nguoi]) -> (&'static str, String) {
    let hom = if i == 0 { "Hôm nay" } else { "Ngày này" };
    if !xung.is_empty() {
        ("xau", cau_ten(&format!("{hom} xung tuổi"), xung))
    } else if !hop.is_empty() {
        ("tot", cau_ten(&format!("{hom} hợp tuổi"), hop))
    } else {
        ("vua", format!("{hom} không xung, không hợp tuổi ai"))
    }
}

fn tin(h: &mut Html, bc: &BoiCanh<'_>, r: &Rieng<'_>) {
    if r.nguoi.is_empty() {
        h.the("div", &[("class", "hn-tin")], |h| {
            h.the_chu("b", &[], "Thêm lá số của bạn");
            h.the_chu(
                "p",
                &[],
                "Có ngày sinh thì biết hôm nay hợp hay xung với tuổi bạn.",
            );
            nut(h, "nut", &bc.lien_ket(Man::LaSo.duong_dan()), "Thêm lá số");
        });
        return;
    }
    for (i, n) in r.ngay.iter().enumerate() {
        let (xung, hop) = xung_hop(r.nguoi, i);
        let (lop, cau) = cau_chinh(i, &xung, &hop);
        let so_i = i.to_string();
        let lop_tin = format!("hn-tin {lop}");
        let mut tt = vec![("class", lop_tin.as_str()), ("data-i", so_i.as_str())];
        if i > 0 {
            tt.push(("hidden", ""));
        }
        h.the("div", &tt, |h| {
            h.the("b", &[], |h| {
                dau(h, lop);
                h.the_chu("span", &[], &cau);
            });
            if !xung.is_empty() {
                h.the("p", &[], |h| {
                    h.the_chu(
                        "span",
                        &[],
                        &format!("Ngày {} xung với tuổi {}.", n.can_chi(), gop_tuoi(&xung)),
                    );
                    if xung.iter().any(|x| x.kq[i] == QuanHe::XungNang) {
                        h.chu(" ");
                        h.the_chu(
                            "span",
                            &[],
                            "Có người xung nặng: chi xung, can của ngày lại khắc can năm sinh.",
                        );
                    }
                    h.chu(" ");
                    h.the_chu("span", &[], "Việc lớn của người này nên chọn ngày khác.");
                });
                if !hop.is_empty() {
                    h.the_chu("p", &[], &cau_ten("Hợp tuổi", &hop));
                }
            } else if !hop.is_empty() {
                h.the_chu("p", &[], "Không xung tuổi ai trong sổ.");
            } else {
                h.the_chu("p", &[], "Có thể xem như ngày bình thường của cả nhà.");
            }
        });
    }
}

/// Người trên vòng: mỗi chi một nhãn, người thứ hai trở đi gộp vào số đếm.
fn ai_tren_vong(h: &mut Html, r: &Rieng<'_>) {
    if r.nguoi.is_empty() {
        h.the_chu("span", &[("class", "nguoi c6 cho")], "Bạn");
        return;
    }
    let co = |chi: usize| r.nguoi.iter().any(|n| n.chi == chi);
    for chi in 0..12 {
        // Hai chi này đứng ngang nhau trên vòng: có người ở cả hai thì nhãn thu hẹp, nhóm đông chỉ ghi số.
        let sat = match chi % 3 {
            1 => co(chi + 1),
            2 => co(chi - 1),
            _ => false,
        };
        let xs: Vec<&Nguoi> = r.nguoi.iter().filter(|n| n.chi == chi).collect();
        let Some(dau) = xs.first() else { continue };
        // Cùng chi thì cùng xung hoặc cùng hợp; can chỉ đổi mức nặng.
        let kq: String = dau.kq.iter().map(|q| q.ma()).collect();
        h.the(
            "span",
            &[
                (
                    "class",
                    &format!("nguoi c{chi}{}", if sat { " sat" } else { "" }),
                ),
                ("data-chi", &chi.to_string()),
                ("data-kq", &kq),
                ("translate", "no"),
            ],
            |h| {
                if sat && xs.len() > 1 {
                    h.the_chu("span", &[], &xs.len().to_string());
                    return;
                }
                h.the_chu("span", &[], &dau.ten);
                if xs.len() > 1 {
                    h.the_chu("small", &[], &format!("+{}", xs.len() - 1));
                }
            },
        );
    }
}

fn mot_nguoi(h: &mut Html, bc: &BoiCanh<'_>, n: &Nguoi) {
    let kq: String = n.kq.iter().map(|q| q.ma()).collect();
    h.the("details", &[("class", "ng"), ("data-kq", &kq)], |h| {
        let q = n.kq.first().copied().unwrap_or(QuanHe::Khong);
        h.the("summary", &[], |h| {
            h.the("span", &[("class", "o-dh")], |h| dau(h, q.lop()));
            h.the("span", &[("class", "ng-t")], |h| {
                h.the_chu("b", &[("translate", "no")], &n.ten);
                h.the_chu("small", &[], &format!("{} · {} tuổi mụ", n.tuoi, n.tuoi_mu));
            });
            h.the("span", &[("class", "ng-k")], |h| {
                h.the_chu("span", &[("class", q.lop())], q.ten());
            });
        });
        h.the("div", &[("class", "ng-c")], |h| {
            if let Some(han) = &n.han {
                h.the("dl", &[], |h| {
                    h.the("div", &[], |h| {
                        h.the("dt", &[], |h| {
                            thuat_ngu(h, "Đại hạn", "Đại hạn");
                        });
                        let chu = han.dai_han.as_ref().map_or_else(
                            || "Chưa tới tuổi khởi hạn, hoặc đã đi hết các đại hạn".to_owned(),
                            |(a, b, cung)| format!("{a}–{b} tuổi, cung {cung}"),
                        );
                        h.the_chu("dd", &[], &chu);
                    });
                    if let Some((nam, cung)) = &han.thai_tue {
                        h.the("div", &[], |h| {
                            h.the_chu("dt", &[], &format!("Thái Tuế năm {nam}"));
                            h.the_chu("dd", &[], &format!("cung {cung}"));
                        });
                    }
                });
            } else {
                h.the_chu(
                    "p",
                    &[("class", "mu")],
                    "Lá số này không có giờ sinh nên không có đại hạn.",
                );
            }
            nut(
                h,
                "nut phu",
                &bc.lien_ket(&format!("la-so?so={}", n.id)),
                "Xem lá số",
            );
        });
    });
}

fn nha(h: &mut Html, bc: &BoiCanh<'_>, r: &Rieng<'_>) {
    if r.nguoi.is_empty() && r.bo == 0 {
        h.the_chu(
            "p",
            &[("class", "mu")],
            "Sổ chưa có ai. Lưu lá số của bạn trước, rồi thêm người nhà.",
        );
        return;
    }
    let (dau, sau) = r.nguoi.split_at(r.nguoi.len().min(NGUOI_HIEN));
    for n in dau {
        mot_nguoi(h, bc, n);
    }
    if !sau.is_empty() {
        h.the("details", &[("class", "ng-them")], |h| {
            h.the_chu("summary", &[], &format!("Xem thêm {} người", sau.len()));
            h.the("div", &[("class", "hn-nha")], |h| {
                for n in sau {
                    mot_nguoi(h, bc, n);
                }
            });
        });
    }
    if r.bo > 0 {
        h.the_chu(
            "p",
            &[("class", "mu")],
            &format!("{} lá số chưa tính được ngày xung, hợp.", r.bo),
        );
    }
}

fn con_lai(hom_nay: Option<NgayDuong>, d: NgayDuong) -> (i64, String) {
    let k = hom_nay.map_or(0, |t| ngay::cach(t, d));
    let chu = match k {
        0 => "Hôm nay".to_owned(),
        1 => "Ngày mai".to_owned(),
        k => format!("còn {k} ngày"),
    };
    (k, chu)
}

fn mot_viec(h: &mut Html, bc: &BoiCanh<'_>, hom_nay: Option<NgayDuong>, viec: &Viec) {
    let Some(ngay) = NgayDuong::doc(&viec.ngay) else {
        return;
    };
    let (_, con) = con_lai(hom_nay, ngay);
    h.the("li", &[], |h| {
        h.the("time", &[("datetime", &viec.ngay)], |h| {
            h.the_chu("b", &[], &ngay.dd_mm());
            h.the_chu("small", &[], ngay.thu());
        });
        h.the("div", &[], |h| {
            let phu = |h: &mut Html, chu: &str| {
                h.the("small", &[], |h| {
                    h.the_chu("span", &[], &con);
                    h.chu(" · ");
                    h.the_chu("span", &[], chu);
                });
            };
            match &viec.loai {
                LoaiViec::Le { ten, am, .. } => {
                    h.the_chu("b", &[], ten);
                    phu(h, &format!("{am} âm lịch"));
                }
                LoaiViec::NgayTot(ten) => {
                    h.the_chu("b", &[("translate", "no")], ten);
                    phu(h, "ngày tốt đã chọn");
                }
                LoaiViec::DaiHan {
                    ten,
                    han: (a, b, cung),
                    ..
                } => {
                    h.the_chu("b", &[], &format!("{ten} sang đại hạn mới"));
                    phu(h, &format!("{a}–{b} tuổi, cung {cung}"));
                }
            }
        });
        match &viec.loai {
            LoaiViec::Le { bai: Some(bai), .. } => {
                nut(
                    h,
                    "nut phu",
                    &lien_ket_van_khan(bc, bai, &viec.ngay),
                    "Văn khấn",
                );
            }
            LoaiViec::DaiHan { id, .. } => {
                nut(
                    h,
                    "nut phu",
                    &bc.lien_ket(&format!("la-so?so={id}")),
                    "Lá số",
                );
            }
            _ => {}
        }
    });
}

fn hom_nay(r: &Rieng<'_>) -> Option<NgayDuong> {
    NgayDuong::doc(s(&r.ngay.first()?.lich, "date"))
}

fn sap(h: &mut Html, bc: &BoiCanh<'_>, r: &Rieng<'_>) {
    if r.viec.is_empty() {
        let chu = if r.co_nhac {
            format!("Không có việc nào trong {SAP_TOI} ngày tới.")
        } else {
            "Bật đồng bộ ở Nhắc ngày thì giỗ, rằm và mùng 1 hiện ở đây.".to_owned()
        };
        h.the_chu("p", &[("class", "mu")], &chu);
        return;
    }
    let t = hom_nay(r);
    h.the("ul", &[("class", "hn-sap")], |h| {
        for v in r.viec.iter().take(SAP_TOI_DA) {
            mot_viec(h, bc, t, v);
        }
    });
}

/// Các đoạn của trang: `tin`, `vong`, `nha`, `sap`. `data-nhac` là số thứ tự các ngày có việc.
pub fn rieng(bc: &BoiCanh<'_>, r: &Rieng<'_>) -> String {
    let t = hom_nay(r);
    let mut co: Vec<String> = r
        .viec
        .iter()
        .filter_map(|v| Some(con_lai(t, NgayDuong::doc(&v.ngay)?).0.to_string()))
        .collect();
    co.dedup();
    let mut h = Html::new();
    h.the("div", &[("data-nhac", &co.join(" "))], |h| {
        h.the("div", &[("data-cho", "tin")], |h| tin(h, bc, r));
        h.the("div", &[("data-cho", "vong")], |h| ai_tren_vong(h, r));
        h.the("div", &[("data-cho", "nha")], |h| nha(h, bc, r));
        h.the("div", &[("data-cho", "sap")], |h| sap(h, bc, r));
    });
    h.xong()
}

/// Một dòng của lối vào ở Trang chủ.
fn dong_loi(h: &mut Html, bc: &BoiCanh<'_>, lop: &str, chu: impl FnOnce(&mut Html)) {
    let href = bc.lien_ket(DUONG_DAN);
    let lop_loi = format!("hn-loi {lop}");
    h.the("a", &[("class", &lop_loi), ("href", &href)], |h| {
        h.the(
            "i",
            &[("class", "hn-loi-d"), ("aria-hidden", "true")],
            |_| {},
        );
        h.the("span", &[], chu);
        bieu_tuong(h, "i-phai");
    });
}

/// Lối vào ở thẻ Hôm nay của Trang chủ, trước khi có dữ liệu riêng; chỉ hiện khi đã đăng nhập.
pub(crate) fn loi_vao(h: &mut Html, bc: &BoiCanh<'_>) {
    if bc.dang_nhap() == khung::DangNhap::Tat {
        return;
    }
    dong_loi(h, bc, "qid-in", |h| {
        h.the_chu("b", &[], "Hôm nay của tôi");
        h.the_chu("small", &[], "Ngày hợp, ngày xung và việc sắp tới");
    });
}

/// Bản gọn cho Trang chủ: hôm nay với người trong sổ, và việc gần nhất.
pub fn gon(bc: &BoiCanh<'_>, r: &Rieng<'_>) -> String {
    let mut h = Html::new();
    let (xung, hop) = xung_hop(r.nguoi, 0);
    let (lop, cau) = if r.nguoi.is_empty() {
        ("vua", "Hôm nay của tôi".to_owned())
    } else {
        cau_chinh(0, &xung, &hop)
    };
    let t = hom_nay(r);
    dong_loi(&mut h, bc, &format!("qid-in {lop}"), |h| {
        h.the_chu("b", &[], &cau);
        let gan = r
            .viec
            .first()
            .and_then(|v| Some((v, NgayDuong::doc(&v.ngay)?)));
        h.the("small", &[], |h| {
            if let Some((v, d)) = gan {
                h.the_chu("span", &[], &con_lai(t, d).1);
                h.chu(" · ");
                match &v.loai {
                    LoaiViec::Le { ten, .. } => h.the_chu("span", &[], ten),
                    LoaiViec::NgayTot(ten) => h.the_chu("span", &[("translate", "no")], ten),
                    LoaiViec::DaiHan { ten, .. } => {
                        h.the_chu("span", &[], &format!("{ten} sang đại hạn mới"))
                    }
                };
            } else if r.nguoi.is_empty() {
                h.the_chu("span", &[], "Thêm lá số để biết ngày hợp, ngày xung");
            } else {
                h.the_chu("span", &[], "Xem hai tuần tới");
            }
        });
    });
    h.xong()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::khung::DangNhap;

    fn ngay(ds: &[&str]) -> Vec<Ngay> {
        ds.iter()
            .map(|d| Ngay {
                lich: json!({"date": d, "lunar": {"day": 23, "month": 11, "year_vi": "Bính Ngọ"},
                    "ganzhi": {"day": {"vi": "Canh Thân"}}, "than": {"vi": "Kim Quỹ", "hoang_dao": true},
                    "truc": {"vi": "Thành"}, "folk": [{"vi": "Nguyệt Kỵ"}]}),
                chi: 8,
                gio: vec![
                    json!({"branch_vi": "Tý", "window": "23:00-00:59", "hoang_dao": true}),
                    json!({"branch_vi": "Thìn", "window": "07:00-08:59", "hoang_dao": true}),
                    json!({"branch_vi": "Tỵ", "window": "09:00-10:59", "hoang_dao": true}),
                ],
            })
            .collect()
    }

    fn nguoi(ten: &str, chi: usize, kq: &[QuanHe]) -> Nguoi {
        Nguoi {
            id: 1,
            ten: ten.to_owned(),
            tuoi: "Giáp Dần".to_owned(),
            chi,
            tuoi_mu: 53,
            kq: kq.to_vec(),
            han: None,
        }
    }

    const BANG: [(&str, &str); 2] = [
        ("css/hom-nay-cua-toi.css", "h.0.css"),
        ("hom-nay-cua-toi.js", "h.1.js"),
    ];

    #[test]
    fn trang_co_du_phan() {
        let bc = BoiCanh::new("", &BANG).voi_dang_nhap(DangNhap::MoiNguoi);
        let html = trang(&bc, &ngay(&["2026-12-31", "2027-01-01"]), 8, 60);
        for c in [
            "/a/h.0.css",
            "/a/h.1.js",
            "href=\"/auth/login?next=/hom-nay-cua-toi\"",
            "Dân gian kiêng:",
            // 8 giờ: giờ Tý đã qua, giờ Thìn (7–9) còn dùng được.
            "<li class=\"qua\"><b>Tý</b>",
            "<li class=\"ke\"><b>Thìn</b>",
            "<li class=\"\"><b>Tỵ</b>",
        ] {
            assert!(html.contains(c), "thiếu {c}");
        }
        assert_eq!(html.matches("class=\"o\"").count(), 2);
    }

    #[test]
    fn cau_theo_nguoi_va_ten_duoc_thoat() {
        use QuanHe::{Khong, TamHop, Xung, XungNang};
        let bc = BoiCanh::new("", &BANG);
        let ds = ngay(&["2026-12-31", "2027-01-01", "2027-01-02"]);
        let ng = [
            nguoi("<b>Vợ</b>", 2, &[XungNang, Khong, Khong]),
            nguoi("Má", 2, &[Xung, Khong, Khong]),
            nguoi("Ba", 4, &[TamHop, TamHop, Khong]),
        ];
        let viec = [Viec {
            ngay: "2027-01-01".to_owned(),
            loai: LoaiViec::NgayTot("Về <quê>".to_owned()),
        }];
        let r = Rieng {
            ngay: &ds,
            nguoi: &ng,
            bo: 0,
            viec: &viec,
            co_nhac: true,
        };
        let html = rieng(&bc, &r);
        for c in [
            "Hôm nay xung tuổi &lt;b&gt;Vợ&lt;/b&gt;, Má",
            "Hợp tuổi Ba",
            "Ngày này hợp tuổi Ba",
            "Ngày này không xung, không hợp tuổi ai",
            "data-kq=\"n--\"",
            "<small>+1</small>",
            "data-nhac=\"1\"",
            "Về &lt;quê&gt;",
        ] {
            assert!(html.contains(c), "thiếu {c}");
        }
        assert!(!html.contains("<b>Vợ"));
        let g = gon(&bc, &r);
        assert!(
            g.contains("hn-loi qid-in xau") && g.contains("Ngày mai"),
            "{g}"
        );
    }

    #[test]
    fn nhieu_nguoi_thi_gop_ten() {
        let ng: Vec<Nguoi> = ["A", "B", "C", "D", "E"]
            .iter()
            .map(|t| nguoi(t, 2, &[QuanHe::Xung]))
            .collect();
        let xs: Vec<&Nguoi> = ng.iter().collect();
        assert_eq!(
            cau_chinh(0, &xs, &[]),
            (
                "xau",
                "Hôm nay xung tuổi A, B, C và 2 người khác".to_owned()
            )
        );
    }

    #[test]
    fn so_trong_co_loi_moi() {
        let bc = BoiCanh::new("", &BANG);
        let ds = ngay(&["2026-12-31"]);
        let r = Rieng {
            ngay: &ds,
            nguoi: &[],
            bo: 0,
            viec: &[],
            co_nhac: false,
        };
        let html = rieng(&bc, &r);
        for c in ["Thêm lá số của bạn", "Sổ chưa có ai", "Bật đồng bộ"] {
            assert!(html.contains(c), "thiếu {c}");
        }
        assert!(gon(&bc, &r).contains("Thêm lá số để biết"));
    }
}
