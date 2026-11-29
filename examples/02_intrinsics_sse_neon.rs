//! Пример 2: Прямое управление SIMD через `std::arch` (SSE на x86_64 и NEON на aarch64)
//! с корректной обработкой «хвоста» массива, не кратного 4 элементам.
//!
//! Запуск:
//!   cargo run --release --example 02_intrinsics_sse_neon

pub fn add_slices_intrinsics(a: &[f32], b: &[f32], out: &mut [f32]) {
    let len = a.len().min(b.len()).min(out.len());
    let mut a_chunks = a[..len].chunks_exact(4);
    let mut b_chunks = b[..len].chunks_exact(4);
    let mut out_chunks = out[..len].chunks_exact_mut(4);

    for ((ca, cb), cout) in (&mut a_chunks).zip(&mut b_chunks).zip(&mut out_chunks) {
        add_4_lanes(ca, cb, cout);
    }

    // Обработка «хвоста» (0..3 оставшихся элемента) скалярно
    for ((&va, &vb), vout) in a_chunks
        .remainder()
        .iter()
        .zip(b_chunks.remainder())
        .zip(out_chunks.into_remainder())
    {
        *vout = va + vb;
    }
}

#[inline(always)]
fn add_4_lanes(a: &[f32], b: &[f32], out: &mut [f32]) {
    debug_assert!(a.len() == 4 && b.len() == 4 && out.len() == 4);

    #[cfg(target_arch = "x86_64")]
    unsafe {
        use std::arch::x86_64::{_mm_add_ps, _mm_loadu_ps, _mm_storeu_ps};
        let va = _mm_loadu_ps(a.as_ptr());
        let vb = _mm_loadu_ps(b.as_ptr());
        let sum = _mm_add_ps(va, vb);
        _mm_storeu_ps(out.as_mut_ptr(), sum);
        return;
    }

    #[cfg(target_arch = "aarch64")]
    unsafe {
        use std::arch::aarch64::{vaddq_f32, vld1q_f32, vst1q_f32};
        let va = vld1q_f32(a.as_ptr());
        let vb = vld1q_f32(b.as_ptr());
        let sum = vaddq_f32(va, vb);
        vst1q_f32(out.as_mut_ptr(), sum);
        return;
    }

    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        for i in 0..4 {
            out[i] = a[i] + b[i];
        }
    }
}

fn main() {
    // Специально берём длину 10 (не кратную 4), чтобы проверить обработку «хвоста»!
    let a = [1.0_f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
    let b = [10.0_f32; 10];
    let mut out = [0.0_f32; 10];

    add_slices_intrinsics(&a, &b, &mut out);
    println!("Результат std::arch (+ хвост): {:?}", out);
    assert_eq!(out, [11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0]);
}
