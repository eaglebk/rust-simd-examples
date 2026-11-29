//! Пример 3: Переносимый SIMD на stable Rust с помощью крейта `wide` (без `unsafe`).
//!
//! Запуск:
//!   cargo run --release --example 03_wide_crate

use wide::f32x4;

pub fn add_slices_wide(a: &[f32], b: &[f32], out: &mut [f32]) {
    let len = a.len().min(b.len()).min(out.len());
    let mut a_chunks = a[..len].chunks_exact(4);
    let mut b_chunks = b[..len].chunks_exact(4);
    let mut out_chunks = out[..len].chunks_exact_mut(4);

    for ((ca, cb), cout) in (&mut a_chunks).zip(&mut b_chunks).zip(&mut out_chunks) {
        let va = f32x4::from([ca[0], ca[1], ca[2], ca[3]]);
        let vb = f32x4::from([cb[0], cb[1], cb[2], cb[3]]);
        let sum = va + vb;
        cout.copy_from_slice(&sum.to_array());
    }

    // Скалярный «хвост»
    for ((&va, &vb), vout) in a_chunks
        .remainder()
        .iter()
        .zip(b_chunks.remainder())
        .zip(out_chunks.into_remainder())
    {
        *vout = va + vb;
    }
}

fn main() {
    let a = [1.0_f32, 2.0, 3.0, 4.0, 5.0, 6.0];
    let b = [10.0_f32, 20.0, 30.0, 40.0, 50.0, 60.0];
    let mut out = [0.0_f32; 6];

    add_slices_wide(&a, &b, &mut out);
    println!("Результат wide::f32x4: {:?}", out);
    assert_eq!(out, [11.0, 22.0, 33.0, 44.0, 55.0, 66.0]);
}
