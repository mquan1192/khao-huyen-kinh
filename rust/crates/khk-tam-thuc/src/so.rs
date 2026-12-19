//! Phép tính số thực theo đúng cách Python làm (`%`, `//`, `round`), để kết quả trùng từng bit.

/// `a % b` của Python với số thực: dấu theo số chia.
pub fn py_mod(a: f64, b: f64) -> f64 {
    let m = a % b;
    if m == 0.0 {
        0.0_f64.copysign(b)
    } else if (b < 0.0) != (m < 0.0) {
        m + b
    } else {
        m
    }
}

/// `a // b` của Python với số thực (thuật toán `float_floor_div` của `CPython`).
pub fn py_floordiv(a: f64, b: f64) -> f64 {
    let m = a % b;
    let mut div = (a - m) / b;
    if m != 0.0 && (b < 0.0) != (m < 0.0) {
        div -= 1.0;
    }
    if div == 0.0 {
        0.0_f64.copysign(a / b)
    } else {
        let mut f = div.floor();
        if div - f > 0.5 {
            f += 1.0;
        }
        f
    }
}

/// `round(x, n)` của Python: làm tròn đúng theo giá trị thập phân của số nhị phân, nửa về chẵn.
pub fn py_round(x: f64, n: usize) -> f64 {
    if !x.is_finite() {
        return x;
    }
    format!("{x:.n$}").parse().unwrap_or(x)
}

#[cfg(test)]
mod tests {
    use super::{py_floordiv, py_mod, py_round};

    #[test]
    fn chia_lay_du_nhu_python() {
        assert!((py_mod(-30.0, 360.0) - 330.0).abs() < 1e-12);
        assert_eq!(py_mod(-1e-17, 360.0), 360.0);
        assert!(py_mod(-360.0, 360.0).is_sign_positive());
        assert!((py_floordiv(359.9, 30.0) - 11.0).abs() < f64::EPSILON);
        assert!((py_floordiv(-1.0, 30.0) + 1.0).abs() < f64::EPSILON);
    }

    #[test]
    fn lam_tron_nua_ve_chan() {
        assert!((py_round(0.125, 2) - 0.12).abs() < 1e-15);
        assert!((py_round(2.675, 2) - 2.67).abs() < 1e-15);
        assert!((py_round(0.375, 2) - 0.38).abs() < 1e-15);
    }
}
