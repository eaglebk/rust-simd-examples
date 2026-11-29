//! Пример 1: Автоматическая векторизация обычного цикла компилятором LLVM.
//!
//! Запуск в релизном режиме:
//!   cargo run --release --example 01_autovectorization

#[inline(never)]
pub fn add_slices(a: &[f32], b: &[f32], out: &mut [f32]) {
    let len = a.len().min(b.len()).min(out.len());
    // Срезы одинаковой длины помогают LLVM убрать проверки границ (bounds checks)
    // и заменить цикл на SIMD-инструкции.
    let a = &a[..len];
    let b = &b[..len];
    let out = &mut out[..len];

    for i in 0..len {
        out[i] = a[i] + b[i];
    }
}

fn main() {
    let a = [1.0_f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
    let b = [10.0_f32, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0];
    let mut out = [0.0_f32; 8];

    add_slices(&a, &b, &mut out);
    println!("Результат автовекторизации: {:?}", out);
    assert_eq!(out, [11.0, 22.0, 33.0, 44.0, 55.0, 66.0, 77.0, 88.0]);
}
