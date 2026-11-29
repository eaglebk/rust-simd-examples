//! Пример 6: Мини-бенчмарк сложения массивов из 10 000 000 элементов f32.
//! Сравниваем: скалярный цикл, std::arch (SSE/NEON), wide::f32x4 и pulp::Arch.
//!
//! Запуск:
//!   cargo run --release --example 06_benchmark

use pulp::{Arch, Simd, WithSimd};
use std::hint::black_box;
use std::time::Instant;
use wide::f32x4;

#[inline(never)]
fn add_scalar(a: &[f32], b: &[f32], out: &mut [f32]) {
    let len = a.len().min(b.len()).min(out.len());
    for i in 0..len {
        out[i] = a[i] + b[i];
    }
}

#[inline(never)]
fn add_intrinsics(a: &[f32], b: &[f32], out: &mut [f32]) {
    let len = a.len().min(b.len()).min(out.len());
    let mut a_chunks = a[..len].chunks_exact(4);
    let mut b_chunks = b[..len].chunks_exact(4);
    let mut out_chunks = out[..len].chunks_exact_mut(4);

    for ((ca, cb), cout) in (&mut a_chunks).zip(&mut b_chunks).zip(&mut out_chunks) {
        #[cfg(target_arch = "x86_64")]
        unsafe {
            use std::arch::x86_64::{_mm_add_ps, _mm_loadu_ps, _mm_storeu_ps};
            let va = _mm_loadu_ps(ca.as_ptr());
            let vb = _mm_loadu_ps(cb.as_ptr());
            _mm_storeu_ps(cout.as_mut_ptr(), _mm_add_ps(va, vb));
        }
        #[cfg(target_arch = "aarch64")]
        unsafe {
            use std::arch::aarch64::{vaddq_f32, vld1q_f32, vst1q_f32};
            let va = vld1q_f32(ca.as_ptr());
            let vb = vld1q_f32(cb.as_ptr());
            vst1q_f32(cout.as_mut_ptr(), vaddq_f32(va, vb));
        }
        #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
        for i in 0..4 {
            cout[i] = ca[i] + cb[i];
        }
    }

    for ((&va, &vb), vout) in a_chunks
        .remainder()
        .iter()
        .zip(b_chunks.remainder())
        .zip(out_chunks.into_remainder())
    {
        *vout = va + vb;
    }
}

#[inline(never)]
fn add_wide(a: &[f32], b: &[f32], out: &mut [f32]) {
    let len = a.len().min(b.len()).min(out.len());
    let mut a_chunks = a[..len].chunks_exact(4);
    let mut b_chunks = b[..len].chunks_exact(4);
    let mut out_chunks = out[..len].chunks_exact_mut(4);

    for ((ca, cb), cout) in (&mut a_chunks).zip(&mut b_chunks).zip(&mut out_chunks) {
        let va = f32x4::from([ca[0], ca[1], ca[2], ca[3]]);
        let vb = f32x4::from([cb[0], cb[1], cb[2], cb[3]]);
        cout.copy_from_slice(&(va + vb).to_array());
    }

    for ((&va, &vb), vout) in a_chunks
        .remainder()
        .iter()
        .zip(b_chunks.remainder())
        .zip(out_chunks.into_remainder())
    {
        *vout = va + vb;
    }
}

struct PulpAdd<'a> {
    a: &'a [f32],
    b: &'a [f32],
    out: &'a mut [f32],
}

impl<'a> WithSimd for PulpAdd<'a> {
    type Output = ();

    #[inline(always)]
    fn with_simd<S: Simd>(self, simd: S) -> Self::Output {
        let len = self.a.len().min(self.b.len()).min(self.out.len());
        let (ah, at) = S::as_simd_f32s(&self.a[..len]);
        let (bh, bt) = S::as_simd_f32s(&self.b[..len]);
        let (oh, ot) = S::as_mut_simd_f32s(&mut self.out[..len]);

        for ((&va, &vb), vout) in ah.iter().zip(bh).zip(oh) {
            *vout = simd.add_f32s(va, vb);
        }
        for ((&va, &vb), vout) in at.iter().zip(bt).zip(ot) {
            *vout = va + vb;
        }
    }
}

fn bench(name: &str, iters: usize, mut f: impl FnMut()) {
    // Прогрев
    f();
    let start = Instant::now();
    for _ in 0..iters {
        f();
    }
    let elapsed = start.elapsed();
    println!("{name:<24} | {iters} прогонов: {:?}", elapsed);
}

fn main() {
    const N: usize = 10_000_003; // специально не кратно 4/8/16
    const ITERS: usize = 20;

    let a = vec![1.5_f32; N];
    let b = vec![2.5_f32; N];
    let mut out = vec![0.0_f32; N];
    let arch = Arch::new();

    bench("scalar / LLVM auto", ITERS, || {
        add_scalar(black_box(&a), black_box(&b), black_box(&mut out));
    });
    bench("std::arch (SSE/NEON)", ITERS, || {
        add_intrinsics(black_box(&a), black_box(&b), black_box(&mut out));
    });
    bench("wide::f32x4", ITERS, || {
        add_wide(black_box(&a), black_box(&b), black_box(&mut out));
    });
    bench("pulp::Arch::dispatch", ITERS, || {
        arch.dispatch(PulpAdd {
            a: black_box(&a),
            b: black_box(&b),
            out: black_box(&mut out),
        });
    });

    assert!((out[0] - 4.0).abs() < f32::EPSILON);
    assert!((out[N - 1] - 4.0).abs() < f32::EPSILON);
}
