//! Example 5: Portable `std::simd` (experimental API, requires nightly Rust).
//!
//! Run on nightly:
//!   cargo +nightly run --release --example 05_portable_simd_nightly --features nightly_simd

#![cfg_attr(feature = "nightly_simd", feature(portable_simd))]

#[cfg(feature = "nightly_simd")]
fn main() {
    use std::simd::Simd;

    let a = Simd::<f32, 4>::from_array([1.0, 2.0, 3.0, 4.0]);
    let b = Simd::<f32, 4>::from_array([10.0, 20.0, 30.0, 40.0]);
    let sum = a + b;

    println!("std::simd result: {:?}", sum.to_array());
    assert_eq!(sum.to_array(), [11.0, 22.0, 33.0, 44.0]);
}

#[cfg(not(feature = "nightly_simd"))]
fn main() {
    println!("This example uses unstable std::simd.");
    println!("Run it with the nightly toolchain and the nightly_simd feature:");
    println!("  cargo +nightly run --release --example 05_portable_simd_nightly --features nightly_simd");
}
