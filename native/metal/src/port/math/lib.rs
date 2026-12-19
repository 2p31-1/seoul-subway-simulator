//! `Math.*` with the results of Chrome.
//!
//! V8 15.8 (Chrome 158) takes its elementary functions from LLVM's libc,
//! which rounds them correctly, so any other correctly rounded
//! implementation gives the same bits. Only `atan` is rounded less
//! strictly there and follows its steps. Older V8, such as the one in Node
//! 26, carries fdlibm and differs in the last bit for about 5 % of inputs;
//! so do JavaScriptCore and the system libm. `tests` compares all of them
//! with values recorded from Chrome by `scripts/port/math-truth.mjs`.
mod atan;
pub use atan::atan;

pub fn sin(x: f64) -> f64 {
    pxfm::f_sin(x)
}
pub fn cos(x: f64) -> f64 {
    pxfm::f_cos(x)
}
/// Both at about half the cost. The same bits as `sin` and `cos` for 120
/// million values, across all magnitudes.
pub fn sin_cos(x: f64) -> (f64, f64) {
    pxfm::f_sincos(x)
}
pub fn tan(x: f64) -> f64 {
    pxfm::f_tan(x)
}
pub fn asin(x: f64) -> f64 {
    pxfm::f_asin(x)
}
pub fn acos(x: f64) -> f64 {
    pxfm::f_acos(x)
}
pub fn atan2(y: f64, x: f64) -> f64 {
    pxfm::f_atan2(y, x)
}
pub fn exp(x: f64) -> f64 {
    pxfm::f_exp(x)
}
pub fn expm1(x: f64) -> f64 {
    pxfm::f_expm1(x)
}
pub fn log(x: f64) -> f64 {
    pxfm::f_log(x)
}
pub fn log1p(x: f64) -> f64 {
    pxfm::f_log1p(x)
}
pub fn log2(x: f64) -> f64 {
    pxfm::f_log2(x)
}
pub fn log10(x: f64) -> f64 {
    pxfm::f_log10(x)
}
pub fn cbrt(x: f64) -> f64 {
    pxfm::f_cbrt(x)
}
/// Still the fdlibm formula in V8, on top of the functions above.
pub fn asinh(x: f64) -> f64 {
    let a = x.abs();
    if !x.is_finite() || a < 2f64.powi(-28) {
        return x;
    }
    let high = (a.to_bits() >> 32) as u32;
    let w = if high > 0x41B00000 {
        log(a) + std::f64::consts::LN_2
    } else if high > 0x40000000 {
        log(2. * a + 1. / ((x * x + 1.).sqrt() + a))
    } else {
        let t = x * x;
        log1p(a + t / (1. + (1. + t).sqrt()))
    };
    if x > 0. { w } else { -w }
}
pub fn sinh(x: f64) -> f64 {
    let h = if x < 0. { -0.5 } else { 0.5 };
    let a = x.abs();
    if a < 22. {
        if a < 3.725290298461914e-9 {
            return x;
        }
        let t = expm1(a);
        return if a < 1. { h * (2. * t - t * t / (t + 1.)) } else { h * (t + t / (t + 1.)) };
    }
    if a < 709.7822265625 {
        return h * exp(a);
    }
    if a <= 710.4758600739439 {
        let w = exp(0.5 * a);
        let t = h * w;
        return t * w;
    }
    x * 1.0e307
}
/// V8 calls the C library here, as Rust does on Apple systems. The
/// WebAssembly build has no such library and is off by one unit in the
/// last place for 0.3 % of inputs.
pub fn tanh(x: f64) -> f64 {
    if cfg!(target_arch = "wasm32") { pxfm::f_tanh(x) } else { x.tanh() }
}
/// `Math.pow` and `**`. V8 shortcuts squares and square roots and leaves
/// the rest to the C library.
pub fn pow(x: f64, y: f64) -> f64 {
    if y.is_nan() || y.is_infinite() && x.abs() == 1. {
        return f64::NAN;
    }
    if y == 2. {
        x * x
    } else if y == 0.5 {
        if x.is_infinite() { f64::INFINITY } else { (x + 0.).sqrt() }
    } else {
        x.powf(y)
    }
}
/// `Math.hypot`: scaled by the largest magnitude. V8 writes out
/// the cases of two and three numbers, which amounts to the same sum.
pub fn hypot(list: &[f64]) -> f64 {
    if list.iter().any(|v| v.is_infinite()) {
        return f64::INFINITY;
    }
    if list.iter().any(|v| v.is_nan()) {
        return f64::NAN;
    }
    if let [v] = list {
        return v.abs();
    }
    let top = list.iter().fold(0f64, |a, v| a.max(v.abs()));
    if top == 0. {
        return 0.;
    }
    let (mut sum, mut lost) = (0f64, 0f64);
    for v in list {
        let n = v.abs() / top;
        let summand = n * n - lost;
        let next = sum + summand;
        lost = (next - sum) - summand;
        sum = next;
    }
    sum.sqrt() * top
}

// WebAssembly has no system libm, so pow is not exported, nor is hypot.
// Node's own agree with Chrome.
macro_rules! export {
    ($($name:ident $symbol:ident),+) => { $(
        #[cfg(target_arch = "wasm32")]
        #[unsafe(no_mangle)]
        pub extern "C" fn $symbol(x: f64) -> f64 { $name(x) }
    )+ };
}
export!(sin js_sin, cos js_cos, tan js_tan, asin js_asin, acos js_acos, atan js_atan, exp js_exp, expm1 js_expm1,
    log js_log, log1p js_log1p, log2 js_log2, log10 js_log10, cbrt js_cbrt, asinh js_asinh, sinh js_sinh, tanh js_tanh);
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn js_atan2(y: f64, x: f64) -> f64 {
    atan2(y, x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sin_cos_has_the_bits_of_sin_and_cos() {
        let mut bits = 0x9e3779b97f4a7c15u64;
        for i in 0..400_000 {
            bits ^= bits << 13;
            bits ^= bits >> 7;
            bits ^= bits << 17;
            let unit = (bits >> 11) as f64 / (1u64 << 53) as f64 - 0.5;
            let x = [unit * 14., unit * 2e5, f64::from_bits(bits)][i % 3];
            if x.is_finite() {
                let (s, c) = sin_cos(x);
                assert_eq!([s.to_bits(), c.to_bits()], [sin(x).to_bits(), cos(x).to_bits()], "{x:e}");
            }
        }
    }

    /// `node scripts/port/math-truth.mjs <dir>` writes inputs and Chrome's
    /// results; `PORT_MATH_TRUTH=<dir> cargo test -p seoul-math -- --ignored` checks them.
    #[test]
    #[ignore = "needs PORT_MATH_TRUTH"]
    fn same_bits_as_chrome() {
        let dir = std::env::var_os("PORT_MATH_TRUTH").expect("PORT_MATH_TRUTH=<dir of math-truth.mjs>");
        let (mut failed, mut files) = (false, 0);
        for file in std::fs::read_dir(dir).unwrap() {
            let path = file.unwrap().path();
            if path.extension().is_none_or(|e| e != "bin") {
                continue;
            }
            let name = path.file_stem().unwrap().to_str().unwrap().to_owned();
            let one = |f: fn(f64) -> f64| -> (usize, Box<dyn Fn(&[f64]) -> f64>) { (1, Box::new(move |a| f(a[0]))) };
            let (n, call) = match name.as_str() {
                "sin" => one(sin),
                "cos" => one(cos),
                "tan" => one(tan),
                "asin" => one(asin),
                "acos" => one(acos),
                "atan" => one(atan),
                "exp" => one(exp),
                "expm1" => one(expm1),
                "log" => one(log),
                "log1p" => one(log1p),
                "log2" => one(log2),
                "log10" => one(log10),
                "cbrt" => one(cbrt),
                "asinh" => one(asinh),
                "sinh" => one(sinh),
                "tanh" => one(tanh),
                "atan2" => (2, Box::new(|a: &[f64]| atan2(a[0], a[1])) as Box<dyn Fn(&[f64]) -> f64>),
                "pow" => (2, Box::new(|a: &[f64]| pow(a[0], a[1])) as Box<dyn Fn(&[f64]) -> f64>),
                "hypot2" => (2, Box::new(hypot) as Box<dyn Fn(&[f64]) -> f64>),
                "hypot3" => (3, Box::new(hypot) as Box<dyn Fn(&[f64]) -> f64>),
                "hypot4" => (4, Box::new(hypot) as Box<dyn Fn(&[f64]) -> f64>),
                _ => panic!("{name}"),
            };
            let data: Vec<f64> =
                std::fs::read(&path).unwrap().chunks_exact(8).map(|b| f64::from_le_bytes(b.try_into().unwrap())).collect();
            let rows = data.chunks_exact(n + 1);
            let (total, mut bad, mut first) = (rows.len(), 0, None);
            for row in rows {
                let got = call(&row[..n]);
                if got.to_bits() != row[n].to_bits() && !(got.is_nan() && row[n].is_nan()) {
                    bad += 1;
                    first.get_or_insert((row.to_vec(), got));
                }
            }
            println!("{name:7} {total} samples, {bad} differ {}", first.map_or(String::new(), |f| format!("{f:?}")));
            failed |= bad > 0;
            files += 1;
        }
        assert!(!failed && files > 0, "{files} functions compared");
    }
}
