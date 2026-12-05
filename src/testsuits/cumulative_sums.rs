use super::{util::*, super::USE_U8};
use crate::{get_bit_unchecked_u64, Sample, TestResult};

pub(crate) fn cumulative_sums_forward(sample: &Sample) -> TestResult {
    if USE_U8 {
        cumulative_sums_forward_u8(sample)
    } else {
        cumulative_sums_forward_u64(sample)
    }
}

pub(crate) fn cumulative_sums_backward(sample: &Sample) -> TestResult {
    if USE_U8 {
        cumulative_sums_backward_u8(sample)
    } else {
        cumulative_sums_backward_u64(sample)
    }
}

////////////////////////////////////////////////////////////////

fn cumulative_sums_p_value(n: i32, z: i32) -> f64 {
    // GB/T 32915-2026, 5.12.2: floor the complete fraction, including negative bounds.
    let (n, z) = (i64::from(n), i64::from(z));
    let n_over_z = n as f64 / z as f64;
    let upper = ((n_over_z - 1.0) / 4.0).floor() as i64;
    let lower1 = ((-n_over_z + 1.0) / 4.0).floor() as i64;
    let lower2 = ((-n_over_z - 3.0) / 4.0).floor() as i64;
    let mut sum1 = 0.0;
    for k in lower1..=upper {
        sum1 += normal(((4 * k + 1) * z) as f64 / sqrt(n as f64));
        sum1 -= normal(((4 * k - 1) * z) as f64 / sqrt(n as f64));
    }

    let mut sum2 = 0.0;
    for k in lower2..=upper {
        sum2 += normal(((4 * k + 3) * z) as f64 / sqrt(n as f64));
        sum2 -= normal(((4 * k + 1) * z) as f64 / sqrt(n as f64));
    }

    return 1.0 - sum1 + sum2;
}

/// 累加和检测
#[cfg(test)]
pub(crate) fn cumulative_sums_forward_epsilon(sample: &Sample) -> TestResult {
    let pv = cumulative_sums_inner_epsilon(&sample.e, true);
    TestResult { pv, qv: pv }
}

#[cfg(test)]
pub(crate) fn cumulative_sums_backward_epsilon(sample: &Sample) -> TestResult {
    let pv = cumulative_sums_inner_epsilon(&sample.e, false);
    TestResult { pv, qv: pv }
}

fn cumulative_sums_inner_epsilon(e: &[u8], forward: bool) -> f64 {
    let n = e.len() as i32;
    let mut S = 0;
    let mut sup = 0;
    let mut inf = 0;
    let mut z = 0;

    if forward {
        for k in e {
            S += 2 * (*k as i32) - 1;
            if S > sup {
                sup += 1;
            }
            if S < inf {
                inf -= 1;
            }
            z = if sup > -inf { sup } else { -inf };
        }
    } else {
        for k in e.iter().rev() {
            S += 2 * (*k as i32) - 1;
            if S > sup {
                sup += 1;
            }
            if S < inf {
                inf -= 1;
            }
            z = if sup > -inf { sup } else { -inf };
        }
    }

    cumulative_sums_p_value(n, z)
}

////////////////////////////////////////////////////////////////

/// 累加和检测
pub(crate) fn cumulative_sums_forward_u64(sample: &Sample) -> TestResult {
    let pv = cumulative_sums_inner_u64(&sample.b64, sample.len(), true);
    TestResult { pv, qv: pv }
}

pub(crate) fn cumulative_sums_backward_u64(sample: &Sample) -> TestResult {
    let pv = cumulative_sums_inner_u64(&sample.b64, sample.len(), false);
    TestResult { pv, qv: pv }
}

fn cumulative_sums_inner_u64(b64: &[u64], n: usize, forward: bool) -> f64 {
    let n = n as i32;
    let mut S = 0;
    let mut sup = 0;
    let mut inf = 0;
    let mut z = 0;

    if forward {
        for i in 0..n {
            let k = get_bit_unchecked_u64(b64, i as usize) as i32;
            S += 2 * k - 1;
            if S > sup {
                sup += 1;
            }
            if S < inf {
                inf -= 1;
            }
            z = if sup > -inf { sup } else { -inf };
        }
    } else {
        for i in (0..n).rev() {
            let k = get_bit_unchecked_u64(b64, i as usize) as i32;
            S += 2 * k - 1;
            if S > sup {
                sup += 1;
            }
            if S < inf {
                inf -= 1;
            }
            z = if sup > -inf { sup } else { -inf };
        }
    }

    cumulative_sums_p_value(n, z)
}

//////////////////////////////////////////////////////////////////
///

/// 累加和检测
pub(crate) fn cumulative_sums_forward_u8(sample: &Sample) -> TestResult {
    let pv = cumulative_sums_inner_u8(&sample.b, sample.len(), true);
    TestResult { pv, qv: pv }
}

pub(crate) fn cumulative_sums_backward_u8(sample: &Sample) -> TestResult {
    let pv = cumulative_sums_inner_u8(&sample.b, sample.len(), false);
    TestResult { pv, qv: pv }
}

#[inline]
fn cumulative_sums_inner_u8(b8: &[u8], n: usize, forward: bool) -> f64 {
    let n = n as i32;
    let mut S = 0;
    let mut sup = 0;
    let mut inf = 0;
    let z ;

    if forward {
        let full_chunks = b8.len() & (!7);
        for chunk in b8[..full_chunks].chunks_exact(8) {
            let b = u64::from_be_bytes(chunk.try_into().unwrap());
            for i in (1..63).rev() {
                S += ((b >> i) & 2) as i32 - 1;
                // a little faster
                if S > sup {
                    sup += 1;
                }
                if S < inf {
                    inf -= 1;
                }
                // if S > sup, then the MSB bit is 1
                // S += ((b >> i) & 2) as i32 - 1;
                // sup += (((sup - S) as u32) >> 31) as i32;
                // inf -= (((S - inf) as u32) >> 31) as i32;
            }

            // process bit 1 of b
            S += (b & 2) as i32 - 1;
            if S > sup {
                sup += 1;
            }
            if S < inf {
                inf -= 1;
            }

            // process bit 0 of b
            S += 2 * (b & 1) as i32 - 1;
            if S > sup {
                sup += 1;
            }
            if S < inf {
                inf -= 1;
            }
        }
        for b in &b8[full_chunks..] {
            // process bits 7,6,5,4,3,2 of b
            for i in [6, 5, 4, 3, 2, 1] {
                S += ((*b >> i) & 2) as i32 - 1;
                if S > sup {
                    sup += 1;
                }
                if S < inf {
                    inf -= 1;
                }
            }
            // process bit 1 of b
            S += (*b & 2) as i32 - 1;
            if S > sup {
                sup += 1;
            }
            if S < inf {
                inf -= 1;
            }

            // process bit 0 of b
            S += 2 * (*b & 1) as i32 - 1;
            if S > sup {
                sup += 1;
            }
            if S < inf {
                inf -= 1;
            }
        }
        z = if sup > -inf { sup } else { -inf };
    } else {
        for b in b8.iter().rev() {
            // process bit 0 of b
            S += 2 * (*b & 1) as i32 - 1;
            if S > sup {
                sup += 1;
            }
            if S < inf {
                inf -= 1;
            }
            // process bit 1 of b
            S += (*b & 2) as i32 - 1;
            if S > sup {
                sup += 1;
            }
            if S < inf {
                inf -= 1;
            }

            // process bits 2,3,4,5,6,7 of b
            for i in [1, 2, 3, 4, 5, 6] {
                S += ((*b >> i) & 2) as i32 - 1;
                if S > sup {
                    sup += 1;
                }
                if S < inf {
                    inf -= 1;
                }
            }
        }
        z = if sup > -inf { sup } else { -inf };
    }

    cumulative_sums_p_value(n, z)
}

#[cfg(test)]
mod tests {
    use super::{super::tests::*, *};
    use crate::{test_data::E, Sample};

    #[test]
    fn test_basic() {
        let tv = get_test_vec(crate::TestFuncs::CumulativeSumsForward);
        let sample: Sample = tv.0.into();
        assert_eq!(cumulative_sums_forward_u64(&sample), tv.2);
        assert_eq!(cumulative_sums_forward_epsilon(&sample), tv.2);

        let tv = get_test_vec(crate::TestFuncs::CumulativeSumsBackward);
        let sample: Sample = tv.0.into();
        assert_eq!(cumulative_sums_backward_epsilon(&sample), tv.2);
        assert_eq!(cumulative_sums_backward_u64(&sample), tv.2);
    }

    #[test]
    fn negative_fractional_bounds() {
        // Independent regression vector, not an Annex C example.
        for result in [cumulative_sums_forward(&"11101000".into()),
                       cumulative_sums_backward(&"00010111".into())] {
            assert!((result.pv - 0.575494771540).abs() < 1e-12);
            assert_eq!(result.qv, result.pv);
        }
    }

    #[test]
    fn test_e() {
        let tv = get_test_vec_e(crate::TestFuncs::CumulativeSumsForward);
        let sample: Sample = E.into();
        assert_eq!(tv.1, cumulative_sums_forward_epsilon(&sample));
        assert_eq!(tv.1, cumulative_sums_forward_u64(&sample));
        assert_eq!(tv.1, cumulative_sums_forward_u8(&sample));

        let tv = get_test_vec_e(crate::TestFuncs::CumulativeSumsBackward);
        let sample: Sample = E.into();
        assert_eq!(tv.1, cumulative_sums_backward_epsilon(&sample));
        assert_eq!(tv.1, cumulative_sums_backward_u64(&sample));
        assert_eq!(tv.1, cumulative_sums_backward_u8(&sample));
    }

    #[test]
    fn test_equal() {
        for nbits in 128 / 8..1000 {
            let sample: Sample = E[..nbits * 8].into();
            assert_eq!(
                cumulative_sums_backward_epsilon(&sample),
                cumulative_sums_backward_u64(&sample)
            );
            assert_eq!(
                cumulative_sums_backward_u8(&sample),
                cumulative_sums_backward_u64(&sample)
            );
            assert_eq!(
                cumulative_sums_forward_epsilon(&sample),
                cumulative_sums_forward_u64(&sample)
            );
            assert_eq!(
                cumulative_sums_forward_u8(&sample),
                cumulative_sums_forward_u64(&sample)
            );
        }
    }
}

#[cfg(test)]
mod bench {
    extern crate test;
    use super::*;
    use crate::{test_data::E, Sample};
    use test::Bencher;
    #[bench]
    fn bench_runs_epsilon(b: &mut Bencher) {
        let sample: Sample = E.into();

        // m= 1,081,497.27 ns/iter
        b.iter(|| {
            test::black_box(cumulative_sums_forward_epsilon(&sample));
        });
    }

    #[bench]
    fn bench_runs_u64(b: &mut Bencher) {
        let sample: Sample = E.into();

        // m= 952,014.06 ns/iter
        b.iter(|| {
            test::black_box(cumulative_sums_forward_u64(&sample));
        });
    }

    #[bench]
    fn bench_runs_u8(b: &mut Bencher) {
        let sample: Sample = E.into();

        // m= 965,607.30
        b.iter(|| {
            test::black_box(cumulative_sums_forward_u8(&sample));
        });
    }
}
