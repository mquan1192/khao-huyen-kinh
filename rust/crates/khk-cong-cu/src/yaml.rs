//! Đọc YAML thành [`Value`] giữ thứ tự khóa. `serde-saphyr` chỉ đọc vào kiểu có sẵn, không có kiểu giá trị
//! chung; `serde_json::Value` thì sắp lại khóa, nên crate này có kiểu riêng.

use std::fmt;

use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};

/// Một giá trị YAML.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) enum Value {
    /// `null`, `~`, để trống.
    #[default]
    Null,
    /// `true`, `false`.
    Bool(bool),
    /// Số nguyên hoặc số thực.
    Number(Number),
    /// Chuỗi.
    String(String),
    /// Danh sách.
    Sequence(Vec<Value>),
    /// Bảng khóa, giá trị.
    Mapping(Mapping),
}

/// Số: nguyên giữ nguyên, thực là `f64`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Number {
    /// Số nguyên.
    Nguyen(i64),
    /// Số thực.
    Thuc(f64),
}

impl Number {
    /// Giá trị số nguyên, `None` khi là số thực.
    pub(crate) fn as_i64(self) -> Option<i64> {
        match self {
            Self::Nguyen(n) => Some(n),
            Self::Thuc(_) => None,
        }
    }

    /// Giá trị số thực.
    #[expect(
        clippy::cast_precision_loss,
        reason = "số trong dữ liệu (năm, trang, độ, số chữ) nhỏ hơn 2^53"
    )]
    pub(crate) fn as_f64(self) -> f64 {
        match self {
            Self::Nguyen(n) => n as f64,
            Self::Thuc(x) => x,
        }
    }
}

impl fmt::Display for Number {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Nguyen(n) => write!(f, "{n}"),
            // `{:?}` giữ phần thập phân của số tròn (`1.0`).
            Self::Thuc(x) => write!(f, "{x:?}"),
        }
    }
}

/// Bảng giữ thứ tự khóa như trong tệp.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Mapping(Vec<(Value, Value)>);

impl Mapping {
    /// Không có khóa nào.
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Các cặp, theo thứ tự.
    pub(crate) fn iter(&self) -> impl Iterator<Item = (&Value, &Value)> {
        self.0.iter().map(|(k, v)| (k, v))
    }

    /// Các giá trị, theo thứ tự.
    pub(crate) fn values(&self) -> impl Iterator<Item = &Value> {
        self.0.iter().map(|(_, v)| v)
    }

    /// Ghi giá trị; khóa đã có thì thay tại chỗ.
    pub(crate) fn insert(&mut self, khoa: Value, gia_tri: Value) {
        match self.0.iter_mut().find(|(k, _)| *k == khoa) {
            Some((_, v)) => *v = gia_tri,
            None => self.0.push((khoa, gia_tri)),
        }
    }

    /// Bỏ một khóa.
    #[cfg(test)]
    pub(crate) fn remove(&mut self, khoa: &str) -> Option<Value> {
        let i = self.0.iter().position(|(k, _)| k.as_str() == Some(khoa))?;
        Some(self.0.remove(i).1)
    }
}

impl FromIterator<(Value, Value)> for Mapping {
    fn from_iter<I: IntoIterator<Item = (Value, Value)>>(cap: I) -> Self {
        let mut m = Self::default();
        for (k, v) in cap {
            m.insert(k, v);
        }
        m
    }
}

impl Value {
    /// Giá trị của khóa chữ `khoa`.
    pub(crate) fn get(&self, khoa: &str) -> Option<&Self> {
        self.as_mapping()?
            .iter()
            .find(|(k, _)| k.as_str() == Some(khoa))
            .map(|(_, v)| v)
    }

    /// Là `null`.
    pub(crate) fn is_null(&self) -> bool {
        matches!(self, Self::Null)
    }

    /// Đúng, sai.
    pub(crate) fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            _ => None,
        }
    }

    /// Số nguyên.
    pub(crate) fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Number(n) => n.as_i64(),
            _ => None,
        }
    }

    /// Số, kể cả số nguyên.
    pub(crate) fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Number(n) => Some(n.as_f64()),
            _ => None,
        }
    }

    /// Chuỗi.
    pub(crate) fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s),
            _ => None,
        }
    }

    /// Danh sách.
    pub(crate) fn as_sequence(&self) -> Option<&Vec<Self>> {
        match self {
            Self::Sequence(v) => Some(v),
            _ => None,
        }
    }

    /// Phần tử `khoa` của bảng, để sửa.
    #[cfg(test)]
    pub(crate) fn o_sua(&mut self, khoa: &str) -> &mut Self {
        let m = self.as_mapping_mut().expect("bảng");
        let cap = m.0.iter_mut().find(|(k, _)| k.as_str() == Some(khoa));
        &mut cap.expect("khóa").1
    }

    /// Danh sách, để sửa.
    #[cfg(test)]
    pub(crate) fn ds_sua(&mut self) -> &mut Vec<Self> {
        match self {
            Self::Sequence(v) => v,
            _ => panic!("không phải danh sách"),
        }
    }

    /// Bảng.
    pub(crate) fn as_mapping(&self) -> Option<&Mapping> {
        match self {
            Self::Mapping(m) => Some(m),
            _ => None,
        }
    }

    /// Bảng, để sửa.
    pub(crate) fn as_mapping_mut(&mut self) -> Option<&mut Mapping> {
        match self {
            Self::Mapping(m) => Some(m),
            _ => None,
        }
    }
}

impl From<&str> for Value {
    fn from(s: &str) -> Self {
        Self::String(s.to_owned())
    }
}

impl From<String> for Value {
    fn from(s: String) -> Self {
        Self::String(s)
    }
}

impl From<Vec<Value>> for Value {
    fn from(v: Vec<Value>) -> Self {
        Self::Sequence(v)
    }
}

impl From<i64> for Value {
    fn from(n: i64) -> Self {
        Self::Number(Number::Nguyen(n))
    }
}

impl From<usize> for Value {
    fn from(n: usize) -> Self {
        i64::try_from(n).map_or(Self::Null, Self::from)
    }
}

struct Doc;

impl<'de> Visitor<'de> for Doc {
    type Value = Value;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("một giá trị YAML")
    }
    fn visit_unit<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }
    fn visit_none<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }
    fn visit_some<D: Deserializer<'de>>(self, d: D) -> Result<Value, D::Error> {
        Value::deserialize(d)
    }
    fn visit_bool<E>(self, b: bool) -> Result<Value, E> {
        Ok(Value::Bool(b))
    }
    fn visit_i64<E>(self, n: i64) -> Result<Value, E> {
        Ok(n.into())
    }
    fn visit_u64<E: de::Error>(self, n: u64) -> Result<Value, E> {
        i64::try_from(n)
            .map(Value::from)
            .map_err(|_| E::custom(format!("số quá lớn: {n}")))
    }
    fn visit_f64<E>(self, x: f64) -> Result<Value, E> {
        Ok(Value::Number(Number::Thuc(x)))
    }
    fn visit_str<E>(self, s: &str) -> Result<Value, E> {
        Ok(s.into())
    }
    fn visit_string<E>(self, s: String) -> Result<Value, E> {
        Ok(s.into())
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> Result<Value, A::Error> {
        let mut ds = Vec::new();
        while let Some(x) = a.next_element()? {
            ds.push(x);
        }
        Ok(Value::Sequence(ds))
    }
    fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> Result<Value, A::Error> {
        // Khóa trùng đã bị `serde-saphyr` từ chối.
        let mut m = Vec::new();
        while let Some(cap) = a.next_entry()? {
            m.push(cap);
        }
        Ok(Value::Mapping(Mapping(m)))
    }
}

impl<'de> Deserialize<'de> for Value {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(Doc)
    }
}

/// Đọc một văn bản YAML theo lược đồ YAML 1.2: chỉ `true`, `false` là đúng sai (`no`, `on` là chữ), số có số 0
/// đứng đầu là chữ, khóa trùng là lỗi.
pub(crate) fn from_str(s: &str) -> Result<Value, serde_saphyr::Error> {
    let cach = serde_saphyr::options! {
        strict_booleans: true,
        leading_zero_numbers_as_strings: true,
        allow_numeric_underscores: false,
        // Dữ liệu của chính repo, không phải của người ngoài: không cần trần kích thước.
        budget: None,
    };
    serde_saphyr::from_str_with_options(s, cach)
}

#[cfg(test)]
mod tests {
    use super::{Number, Value, from_str};

    #[test]
    fn kieu_cua_gia_tri() {
        let v = from_str(
            "{b: no, a: true, n: 012, d: 2026-12-23, t: 08:30, i: -7, f: 1.0, g: 1_000, k: ~, 3: x, q: \"5\"}",
        )
        .unwrap();
        for (khoa, chu) in [
            ("b", "no"),
            ("n", "012"),
            ("d", "2026-12-23"),
            ("t", "08:30"),
            ("g", "1_000"),
            ("q", "5"),
        ] {
            assert_eq!(v.get(khoa).and_then(Value::as_str), Some(chu), "{khoa}");
        }
        assert_eq!(v.get("a").and_then(Value::as_bool), Some(true));
        assert_eq!(v.get("i").and_then(Value::as_i64), Some(-7));
        assert_eq!(v.get("f"), Some(&Value::Number(Number::Thuc(1.0))));
        assert!(v.get("k").is_some_and(Value::is_null));
        let khoa: Vec<&Value> = v.as_mapping().unwrap().iter().map(|(k, _)| k).collect();
        assert_eq!(khoa[0], &Value::from("b"));
        assert_eq!(khoa[9], &Value::from(3_i64));
    }

    #[test]
    fn khoa_trung_la_loi() {
        assert!(from_str("a: 1\na: 2\n").is_err());
    }
}
