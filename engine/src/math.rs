//! Numbers. Everything in the engine is an `f64`, as it was measured and tuned.
//!
//! Sine, power and the other curves come from the browser's own `Math`. Its last digit differs from Rust's
//! library (about 1 value in 100 for `sin`, 1 in 10 for `pow`), and over a race of three minutes that is enough
//! to send a car somewhere else than the recorded rides say.
pub use std::f64::consts::PI;
pub const TAU: f64 = PI * 2.0;
pub type V2 = [f64; 2];
pub type V3 = [f64; 3];
/// Red, green, material, blue: the four numbers every corner of a mesh carries for the shader.
pub type Warna = [f64; 4];

#[cfg(target_arch = "wasm32")]
mod curves {
    use js_sys::Math;
    use std::cell::Cell;
    // A room runs the same steps on different JS engines. Use Wasm's math library
    // and a per-tick seed inside those steps only. Rendering keeps its own noise.
    thread_local!(static SEED: Cell<Option<u32>> = const { Cell::new(None) });
    // Terrain computed during the solo warm-up uses JS math. Keep its cache
    // separate from the one shared by the room simulation and the server.
    pub fn synced_math() -> bool {
        SEED.get().is_some()
    }
    pub fn synced<T>(seed: u32, f: impl FnOnce() -> T) -> T {
        let old = SEED.replace(Some(seed));
        let out = f();
        SEED.set(old);
        out
    }
    #[inline]
    pub fn sin(x: f64) -> f64 {
        if SEED.get().is_some() { x.sin() } else { Math::sin(x) }
    }
    #[inline]
    pub fn cos(x: f64) -> f64 {
        if SEED.get().is_some() { x.cos() } else { Math::cos(x) }
    }
    #[inline]
    pub fn tan(x: f64) -> f64 {
        if SEED.get().is_some() { x.tan() } else { Math::tan(x) }
    }
    #[inline]
    pub fn asin(x: f64) -> f64 {
        if SEED.get().is_some() { x.asin() } else { Math::asin(x) }
    }
    #[inline]
    pub fn acos(x: f64) -> f64 {
        if SEED.get().is_some() { x.acos() } else { Math::acos(x) }
    }
    #[inline]
    pub fn atan(x: f64) -> f64 {
        if SEED.get().is_some() { x.atan() } else { Math::atan(x) }
    }
    #[inline]
    pub fn atan2(y: f64, x: f64) -> f64 {
        if SEED.get().is_some() { y.atan2(x) } else { Math::atan2(y, x) }
    }
    #[inline]
    pub fn exp(x: f64) -> f64 {
        if SEED.get().is_some() { x.exp() } else { Math::exp(x) }
    }
    #[inline]
    pub fn log(x: f64) -> f64 {
        if SEED.get().is_some() { x.ln() } else { Math::log(x) }
    }
    #[inline]
    pub fn log2(x: f64) -> f64 {
        if SEED.get().is_some() { x.log2() } else { Math::log2(x) }
    }
    #[inline]
    pub fn tanh(x: f64) -> f64 {
        if SEED.get().is_some() { x.tanh() } else { Math::tanh(x) }
    }
    #[inline]
    pub fn asinh(x: f64) -> f64 {
        if SEED.get().is_some() { x.asinh() } else { Math::asinh(x) }
    }
    #[inline]
    pub fn pow(x: f64, y: f64) -> f64 {
        if SEED.get().is_some() { x.powf(y) } else { Math::pow(x, y) }
    }
    #[inline]
    pub fn random() -> f64 {
        if let Some(seed) = SEED.get() {
            let n = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            SEED.set(Some(n));
            return n as f64 / 4294967296.0;
        }
        Math::random()
    }
}
#[cfg(not(target_arch = "wasm32"))]
mod curves {
    use std::cell::Cell;
    pub fn synced_math() -> bool {
        true
    }
    pub fn synced<T>(seed: u32, f: impl FnOnce() -> T) -> T {
        let old = SEED.replace(seed as u64 + 1);
        let out = f();
        SEED.set(old);
        out
    }
    pub fn sin(x: f64) -> f64 {
        x.sin()
    }
    pub fn cos(x: f64) -> f64 {
        x.cos()
    }
    pub fn tan(x: f64) -> f64 {
        x.tan()
    }
    pub fn asin(x: f64) -> f64 {
        x.asin()
    }
    pub fn acos(x: f64) -> f64 {
        x.acos()
    }
    pub fn atan(x: f64) -> f64 {
        x.atan()
    }
    pub fn atan2(y: f64, x: f64) -> f64 {
        y.atan2(x)
    }
    pub fn exp(x: f64) -> f64 {
        x.exp()
    }
    pub fn log(x: f64) -> f64 {
        x.ln()
    }
    pub fn log2(x: f64) -> f64 {
        x.log2()
    }
    pub fn tanh(x: f64) -> f64 {
        x.tanh()
    }
    pub fn asinh(x: f64) -> f64 {
        x.asinh()
    }
    pub fn pow(x: f64, y: f64) -> f64 {
        x.powf(y)
    }
    thread_local!(static SEED: Cell<u64> = const { Cell::new(0x9e37_79b9_7f4a_7c15) });
    pub fn random() -> f64 {
        SEED.with(|s| {
            let mut x = s.get();
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            s.set(x);
            (x >> 11) as f64 / (1u64 << 53) as f64
        })
    }
}
pub use curves::*;

/// The smaller of two, `NaN` if either is, and -0 below 0.
#[inline(always)]
pub fn min(a: f64, b: f64) -> f64 {
    if a < b {
        a
    } else if b < a {
        b
    } else if a == b {
        if a.is_sign_negative() { a } else { b }
    } else {
        f64::NAN
    }
}
#[inline(always)]
pub fn max(a: f64, b: f64) -> f64 {
    if a > b {
        a
    } else if b > a {
        b
    } else if a == b {
        if a.is_sign_negative() { b } else { a }
    } else {
        f64::NAN
    }
}
pub fn min_of(a: &[f64]) -> f64 {
    a.iter().fold(f64::INFINITY, |s, &v| min(s, v))
}
pub fn max_of(a: &[f64]) -> f64 {
    a.iter().fold(f64::NEG_INFINITY, |s, &v| max(s, v))
}
#[inline(always)]
pub fn clamp(x: f64, a: f64, b: f64) -> f64 {
    min(b, max(a, x))
}
#[inline(always)]
pub fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
/// Smooth step from a to b.
#[inline(always)]
pub fn sst(a: f64, b: f64, x: f64) -> f64 {
    let x = clamp((x - a) / (b - a), 0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
#[inline(always)]
pub fn sq(x: f64) -> f64 {
    x * x
}
/// To the nearest whole number, halves upward.
#[inline(always)]
pub fn round(x: f64) -> f64 {
    let c = x.ceil();
    if c - 0.5 > x { c - 1.0 } else { c }
}
#[inline(always)]
pub fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}
/// `x`, or `other` where x is zero or not a number.
#[inline(always)]
pub fn nz(x: f64, other: f64) -> f64 {
    if x == 0.0 || x.is_nan() { other } else { x }
}
/// The low 32 bits of a whole number, as integer arithmetic wraps them.
#[inline(always)]
pub fn i32_of(x: f64) -> i32 {
    x as i64 as i32
}
/// Length of a vector, summed up the way the browser's `Math.hypot` does it, to the last bit.
#[inline(always)]
pub fn hypot(a: &[f64]) -> f64 {
    let m = a.iter().fold(0.0, |m: f64, v| max(m, v.abs()));
    if m == 0.0 || m.is_infinite() || m.is_nan() {
        return if a.iter().any(|v| v.is_infinite()) { f64::INFINITY } else { m };
    }
    match *a {
        [x] => x.abs(),
        [x, y] => (sq(x.abs() / m) + sq(y.abs() / m)).sqrt() * m,
        [x, y, z] => {
            let (p, q) = (sq(x.abs() / m), sq(y.abs() / m));
            let r = sq(z.abs() / m) - ((p + q) - p - q);
            (p + q + r).sqrt() * m
        }
        _ => {
            let (mut sum, mut lost) = (0.0, 0.0);
            for v in a {
                let n = v.abs() / m;
                let add = n * n - lost;
                let next = sum + add;
                lost = (next - sum) - add;
                sum = next;
            }
            sum.sqrt() * m
        }
    }
}

#[inline(always)]
pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
#[inline(always)]
pub fn nrm(a: V3) -> V3 {
    let l = nz(hypot(&a), 1.0);
    [a[0] / l, a[1] / l, a[2] / l]
}
#[inline(always)]
pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
#[inline(always)]
pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
#[inline(always)]
pub fn mul(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
#[inline(always)]
pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn halves_round_upward() {
        assert_eq!([-1.5, -0.5, 0.5, 1.5, 2.4].map(round), [-1.0, 0.0, 1.0, 2.0, 2.0]);
        assert_eq!(round(0.49999999999999994), 0.0);
    }
    #[test]
    fn extremes_keep_nan_and_signed_zero() {
        assert!(min(f64::NAN, 1.0).is_nan() && max(1.0, f64::NAN).is_nan());
        assert!(min(0.0, -0.0).is_sign_negative() && !max(-0.0, 0.0).is_sign_negative());
    }
}
