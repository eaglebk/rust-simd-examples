//! Пример 5: Переносимый `std::simd` (экспериментальный API, требует nightly Rust).
//!
//! Запуск на nightly:
//!   cargo +nightly run --release --example 05_portable_simd_nightly --features nightly_simd

#![cfg_attr(feature = "nightly_simd", feature(portable_simd))]

#[cfg(feature = "nightly_simd")]
fn main() {
    use std::simd::Simd;

    let a = Simd::<f32, 4>::from_array([1.0, 2.0, 3.0, 4.0]);
    let b = Simd::<f32, 4>::from_array([10.0, 20.0, 30.0, 40.0]);
    let sum = a + b;

    println!("Результат std::simd: {:?}", sum.to_array());
    assert_eq!(sum.to_array(), [11.0, 22.0, 33.0, 44.0]);
}

#[cfg(not(feature = "nightly_simd"))]
fn main() {
    println!("Этот пример использует нестабильный std::simd.");
    println!("Запустите его с nightly-тулчейном и фичей nightly_simd:");
    println!("  cargo +nightly run --release --example 05_portable_simd_nightly --features nightly_simd");
}
