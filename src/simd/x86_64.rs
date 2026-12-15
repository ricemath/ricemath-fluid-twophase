//! AVX2 arithmetic in scalar operation order. No fused operations.
use crate::Float;
use core::arch::x86_64::{
    _mm256_add_pd, _mm256_add_ps, _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps,
    _mm256_mul_pd, _mm256_mul_ps, _mm256_set1_pd, _mm256_set1_ps, _mm256_storeu_pd,
    _mm256_storeu_ps, _mm256_sub_pd, _mm256_sub_ps,
};
use num_core::Scalar;

pub(super) fn compute<T: Float>(
    x: &[T],
    slip: &[T],
    heavy: T,
    light: T,
    out: &mut [T],
    kind: u8,
) -> usize {
    assert!(out.len() >= x.len() && (kind != 2 || slip.len() == x.len()));
    // Float is sealed to f32 and f64. The mantissa selects the exact primitive type.
    // Each view retains its original length, alignment, lifetime and exclusive output access.
    if T::MANTISSA_DIGITS == 53 {
        // SAFETY: T is f64, as established by the sealed Float trait and mantissa.
        let x = unsafe { core::slice::from_raw_parts(x.as_ptr().cast::<f64>(), x.len()) };
        // SAFETY: T is f64; the input slice is valid for its original length.
        let slip = unsafe { core::slice::from_raw_parts(slip.as_ptr().cast::<f64>(), slip.len()) };
        // SAFETY: T is f64 and the output slice is exclusively borrowed.
        let out =
            unsafe { core::slice::from_raw_parts_mut(out.as_mut_ptr().cast::<f64>(), out.len()) };
        // SAFETY: the caller checked AVX2 support; slice lengths were checked above.
        unsafe { lanes_f64(x, slip, heavy.to_f64(), light.to_f64(), out, kind) }
    } else {
        // SAFETY: T is f32, the only other sealed Float type.
        let x = unsafe { core::slice::from_raw_parts(x.as_ptr().cast::<f32>(), x.len()) };
        // SAFETY: T is f32; the input slice is valid for its original length.
        let slip = unsafe { core::slice::from_raw_parts(slip.as_ptr().cast::<f32>(), slip.len()) };
        // SAFETY: T is f32 and the output slice is exclusively borrowed.
        let out =
            unsafe { core::slice::from_raw_parts_mut(out.as_mut_ptr().cast::<f32>(), out.len()) };
        let heavy = f32::from_f64(heavy.to_f64());
        let light = f32::from_f64(light.to_f64());
        // SAFETY: the caller checked AVX2 support; slice lengths were checked above.
        unsafe { lanes_f32(x, slip, heavy, light, out, kind) }
    }
}

macro_rules! lanes {
    ($name:ident, $t:ty, $width:literal, $load:ident, $store:ident, $splat:ident,
     $add:ident, $sub:ident, $mul:ident, $div:ident) => {
        #[target_feature(enable = "avx2")]
        unsafe fn $name(
            x: &[$t],
            slip: &[$t],
            heavy: $t,
            light: $t,
            out: &mut [$t],
            kind: u8,
        ) -> usize {
            let one = $splat(1.0);
            let heavy = $splat(heavy);
            let light = $splat(light);
            let mut done = 0;
            for (input, output) in x.chunks_exact($width).zip(out.chunks_exact_mut($width)) {
                // SAFETY: chunks_exact gives a full vector of readable lanes; AVX2 is enabled.
                let quality = unsafe { $load(input.as_ptr()) };
                let rest = $sub(one, quality);
                let value = if kind == 1 {
                    let ratio = $div(light, heavy);
                    $div(light, $add(quality, $mul(rest, ratio)))
                } else {
                    let a = $mul(quality, heavy);
                    let tail = if kind == 2 {
                        // SAFETY: slip has x.len() lanes; done marks a full vector in x.
                        let s = unsafe { $load(slip.as_ptr().wrapping_add(done)) };
                        $mul($mul(s, rest), light)
                    } else {
                        $mul(rest, light)
                    };
                    $div(a, $add(a, tail))
                };
                // SAFETY: output holds a full vector of exclusively borrowed lanes.
                unsafe { $store(output.as_mut_ptr(), value) };
                done += $width;
            }
            done
        }
    };
}
lanes!(
    lanes_f64,
    f64,
    4,
    _mm256_loadu_pd,
    _mm256_storeu_pd,
    _mm256_set1_pd,
    _mm256_add_pd,
    _mm256_sub_pd,
    _mm256_mul_pd,
    _mm256_div_pd
);
lanes!(
    lanes_f32,
    f32,
    8,
    _mm256_loadu_ps,
    _mm256_storeu_ps,
    _mm256_set1_ps,
    _mm256_add_ps,
    _mm256_sub_ps,
    _mm256_mul_ps,
    _mm256_div_ps
);
