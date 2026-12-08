pub fn Data_Number_isFinite(a0: f64) -> bool {
    a0.is_finite()
}

pub fn Data_Number_floor(a0: f64) -> f64 {
    a0.floor()
}

pub fn Data_Number_ceil(a0: f64) -> f64 {
    a0.ceil()
}

pub fn Data_Number_round(a0: f64) -> f64 {
    a0.round()
}

pub fn Data_Number_abs(a0: f64) -> f64 {
    a0.abs()
}

pub fn Data_Number_acos(a0: f64) -> f64 { a0.acos() }
pub fn Data_Number_asin(a0: f64) -> f64 { a0.asin() }
pub fn Data_Number_atan(a0: f64) -> f64 { a0.atan() }
pub fn Data_Number_atan2(a0: f64, a1: f64) -> f64 { a0.atan2(a1) }
pub fn Data_Number_cos(a0: f64) -> f64 { a0.cos() }
pub fn Data_Number_exp(a0: f64) -> f64 { a0.exp() }
pub fn Data_Number_infinity() -> f64 { std::f64::INFINITY }
pub fn Data_Number_isNaN(a0: f64) -> bool { a0.is_nan() }
pub fn Data_Number_log(a0: f64) -> f64 { a0.ln() }
pub fn Data_Number_max(a0: f64, a1: f64) -> f64 { a0.max(a1) }
pub fn Data_Number_min(a0: f64, a1: f64) -> f64 { a0.min(a1) }
pub fn Data_Number_nan() -> f64 { std::f64::NAN }
pub fn Data_Number_pow(a0: f64, a1: f64) -> f64 { a0.powf(a1) }
pub fn Data_Number_remainder(a0: f64, a1: f64) -> f64 { a0 % a1 }
pub fn Data_Number_sign(a0: f64) -> f64 { a0.signum() }
pub fn Data_Number_sin(a0: f64) -> f64 { a0.sin() }
pub fn Data_Number_sqrt(a0: f64) -> f64 { a0.sqrt() }
pub fn Data_Number_tan(a0: f64) -> f64 { a0.tan() }
pub fn Data_Number_trunc(a0: f64) -> f64 { a0.trunc() }

#[inline]
pub fn Data_Number_fromString_fast(s: &str) -> Option<f64> {
    const POW10: [f64; 16] = [
        1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7,
        1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15,
    ];
    let bytes = s.as_bytes();
    if bytes.is_empty() {
        return None;
    }
    let mut i = 0;
    let negative = match bytes[0] {
        b'-' => { i = 1; true }
        b'+' => { i = 1; false }
        _ => false,
    };
    let mut mant: u64 = 0;
    let mut digits: usize = 0;
    let mut frac: usize = 0;
    let mut seen_dot = false;
    let mut fast_ok = true;
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_digit() {
            digits += 1;
            if digits > 15 {
                fast_ok = false;
                break;
            }
            mant = mant * 10 + (b - b'0') as u64;
            if seen_dot {
                frac += 1;
            }
        } else if b == b'.' && !seen_dot {
            seen_dot = true;
        } else {
            fast_ok = false;
            break;
        }
        i += 1;
    }
    if fast_ok && digits > 0 {
        let val = if frac == 0 { mant as f64 } else { (mant as f64) / POW10[frac] };
        return Some(if negative { -val } else { val });
    }
    match s.parse::<f64>() {
        Ok(parsed) if parsed.is_finite() => Some(parsed),
        _ => None,
    }
}

pub fn Data_Number_fromStringImpl() -> crate::UnknownType {
    crate::Value::Func4(purust_core::Func4::Static(|str_val: crate::UnknownType, is_finite: crate::UnknownType, just: crate::UnknownType, nothing: crate::UnknownType| -> crate::UnknownType {
        let s = str_val.unwrap_string_ref();
        if let Some(parsed) = Data_Number_fromString_fast(s) {
            let num = crate::mk_number(parsed);
            if is_finite.unwrap_func1()(num.clone()).unwrap_bool() {
                return just.unwrap_func1()(num);
            }
        } else if let Ok(parsed) = s.parse::<f64>() {
            let num = crate::mk_number(parsed);
            if is_finite.unwrap_func1()(num.clone()).unwrap_bool() {
                return just.unwrap_func1()(num);
            }
        }
        nothing
    }))
}
