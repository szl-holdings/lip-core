//! Exact (correctly rounded) summation of binary64 floats.
//!
//! Port of the CPython `math.fsum` algorithm (Shewchuk's cascade, from
//! CPython `Modules/mathmodule.c`, `math_fsum`). The SZL reference mirror
//! (`lip_interp.py`) computes norms and affine forwards with `math.fsum`;
//! this port reproduces those results bit-for-bit, which the fixture
//! battery asserts.

/// Exact summation of a slice of binary64 values, correctly rounded
/// (round-half-to-even), mirroring CPython `math.fsum`.
///
/// Finite inputs produce the correctly rounded sum. Non-finite inputs are
/// accumulated CPython-style: infinities and NaNs take over the result, and
/// `-inf + +inf` yields NaN. The public `interp` API rejects non-finite
/// inputs before ever reaching this function.
pub fn fsum(values: &[f64]) -> f64 {
    // Sorted, non-overlapping partial sums (Shewchuk).
    let mut partials: Vec<f64> = Vec::new();
    let mut special_sum = 0.0f64;
    let mut inf_sum = 0.0f64;

    for &x0 in values {
        if !x0.is_finite() {
            if x0.is_infinite() {
                inf_sum += x0;
            }
            special_sum += x0;
            // CPython resets the partials when a special value appears.
            partials.clear();
            continue;
        }

        let mut x = x0;
        let mut i = 0usize;
        let mut j = 0usize;
        while j < partials.len() {
            let mut y = partials[j];
            if x.abs() < y.abs() {
                std::mem::swap(&mut x, &mut y);
            }
            let hi = x + y;
            let lo = y - (hi - x);
            if lo != 0.0 {
                partials[i] = lo;
                i += 1;
            }
            x = hi;
            j += 1;
        }
        partials.truncate(i);
        partials.push(x);
    }

    if special_sum != 0.0 {
        // -inf + +inf: CPython raises ValueError; we return NaN.
        return if inf_sum.is_nan() {
            f64::NAN
        } else {
            special_sum
        };
    }

    // Final rounding: sum the partials from the top, stopping when the sum
    // becomes inexact, then apply CPython's half-even fixup.
    let mut hi = 0.0f64;
    let mut lo = 0.0f64;
    let mut n = partials.len();
    if n > 0 {
        n -= 1;
        hi = partials[n];
        while n > 0 {
            let x = hi;
            n -= 1;
            let y = partials[n];
            hi = x + y;
            let yr = hi - x;
            lo = y - yr;
            if lo != 0.0 {
                break;
            }
        }
        // Make half-even rounding work across multiple partials (CPython
        // fixup so that e.g. sum([1e-16, 1, 1e16]) rounds the last digit
        // correctly; guarantees commutativity).
        if n > 0 && ((lo < 0.0 && partials[n - 1] < 0.0) || (lo > 0.0 && partials[n - 1] > 0.0)) {
            let y = lo * 2.0;
            let x = hi + y;
            let yr = x - hi;
            if y == yr {
                hi = x;
            }
        }
    }
    hi
}

#[cfg(test)]
mod tests {
    use super::fsum;

    #[test]
    fn fsum_matches_documented_cpython_results() {
        // Values mirrored from CPython's test_math.py fsum cases (finite only).
        assert_eq!(fsum(&[0.0]), 0.0);
        assert_eq!(fsum(&[1.0, 2.0, 3.0]), 6.0);
        assert_eq!(fsum(&[1e16, 1.0, -1e16]), 1.0);
        assert_eq!(fsum(&[1e16, 1.0, 1.0, -1e16]), 2.0);
        assert_eq!(fsum(&[1e-16, 1.0, 1e16]), 1e16 + 2.0);
        assert_eq!(fsum(&[1e16, -1e16, 1.0]), 1.0);
    }

    #[test]
    fn fsum_is_commutative_on_random_shape_data() {
        let xs = [0.33, -1.7, 2.0, 0.05];
        let a = fsum(&xs);
        let b = fsum(&[xs[3], xs[2], xs[1], xs[0]]);
        assert_eq!(a, b);
    }
}
