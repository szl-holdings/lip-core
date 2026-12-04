//! The `interp_v1` write rule and its supporting arithmetic.

use crate::exact_sum::fsum;

/// The write rule this crate implements (observed upstream constant).
pub const WRITE_RULE: &str = "interp_v1";

/// Upstream norm clamp epsilon (observed upstream constant `EPS = 1e-6`).
pub const EPS: f64 = 1e-6;

/// Errors returned by this crate's arithmetic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InterpError {
    /// An input vector contained a non-finite value. The reference mirror
    /// rejects NaN/Inf explicitly (upstream torch would propagate them);
    /// this crate fails closed the same way.
    NonFiniteInput,
    /// `h` and `delta` must have the same length.
    LengthMismatch { h: usize, delta: usize },
}

/// Euclidean norm computed with exact summation:
/// `sqrt(fsum(x_i * x_i))`, mirroring the reference mirror's
/// `math.sqrt(math.fsum(x * x for x in xs))`.
pub fn norm(xs: &[f64]) -> f64 {
    fsum(&xs.iter().map(|&x| x * x).collect::<Vec<f64>>()).sqrt()
}

/// Coordinate-wise standardization `z = (e - mu) / max(s, EPS)`,
/// mirroring the upstream EPS guard on the scale.
pub fn standardize(e: &[f64], mu: &[f64], s: &[f64]) -> Result<Vec<f64>, InterpError> {
    if e.len() != mu.len() || e.len() != s.len() {
        return Err(InterpError::LengthMismatch {
            h: e.len(),
            delta: mu.len(),
        });
    }
    if e.iter().any(|v| !v.is_finite())
        || mu.iter().any(|v| !v.is_finite())
        || s.iter().any(|v| !v.is_finite())
    {
        return Err(InterpError::NonFiniteInput);
    }
    Ok(e.iter()
        .zip(mu.iter().zip(s.iter()))
        .map(|(&ei, (&mi, &si))| (ei - mi) / si.max(EPS))
        .collect())
}

/// The `interp_v1` write rule (observed: paper arXiv 2610.30215 Eq. (1),
/// upstream `rule.py`, commit `9af4696c`):
///
/// ```text
/// u = h / max(|h|, EPS),  v = delta / max(|delta|, EPS),
/// m = (1 - alpha) * u + alpha * v,
/// out = (|h| / max(|m|, EPS)) * m
/// ```
///
/// Documented consequences (asserted by the fixture battery):
/// * `|out| == |h|` when `|m| > EPS` (norm preservation),
/// * `alpha = 0` leaves `h` unchanged,
/// * `alpha = 1` is `delta`'s direction at `h`'s norm,
/// * `h = 0` gives `0`,
/// * `delta = 0` with `alpha < 1` gives `h`,
/// * `alpha = 1` with `delta = 0` gives `0` (EPS consequence, disclosed).
pub fn interp(h: &[f64], delta: &[f64], alpha: f64) -> Result<Vec<f64>, InterpError> {
    if h.len() != delta.len() {
        return Err(InterpError::LengthMismatch {
            h: h.len(),
            delta: delta.len(),
        });
    }
    if h.iter().any(|v| !v.is_finite())
        || delta.iter().any(|v| !v.is_finite())
        || !alpha.is_finite()
    {
        return Err(InterpError::NonFiniteInput);
    }
    if h.is_empty() {
        return Ok(Vec::new());
    }

    let hn = norm(h);
    let u: Vec<f64> = h.iter().map(|&x| x / hn.max(EPS)).collect();
    let dn = norm(delta);
    let v: Vec<f64> = delta.iter().map(|&x| x / dn.max(EPS)).collect();
    let m: Vec<f64> = u
        .iter()
        .zip(v.iter())
        .map(|(&ui, &vi)| (1.0 - alpha) * ui + alpha * vi)
        .collect();
    let mn = norm(&m);
    let scale = hn / mn.max(EPS);
    Ok(m.iter().map(|&mi| scale * mi).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn norm_uses_exact_summation() {
        let xs = [0.33, -1.7, 2.0, 0.05];
        assert_eq!(norm(&xs), 2.6460158729682632_f64);
    }

    #[test]
    fn alpha_zero_is_identity() {
        let h = [0.33, -1.7, 2.0, 0.05];
        let d = [1.0, 2.0, -1.0, 0.5];
        let out = interp(&h, &d, 0.0).unwrap();
        assert_eq!(out, vec![0.33, -1.7000000000000002, 2.0, 0.05]);
    }

    #[test]
    fn length_mismatch_fails_closed() {
        let e = interp(&[1.0], &[1.0, 2.0], 0.5);
        assert_eq!(e, Err(InterpError::LengthMismatch { h: 1, delta: 2 }));
    }

    #[test]
    fn non_finite_fails_closed() {
        let e = interp(&[f64::NAN], &[1.0], 0.5);
        assert_eq!(e, Err(InterpError::NonFiniteInput));
    }
}
