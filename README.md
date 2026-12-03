**English** | [Русский](README.ru.md)

# SIMD in Rust: Practical Code Examples

Companion repository with runnable examples for the **EagleBlog** guide:
- 🇺🇸 [Speeding Up the Speedable: SIMD and What GTA Has to Do With It](https://eagle2000.space/en/rust/rust-simd-and-gta/)
- 🇷🇺 [Ускоряем ускоряемое: SIMD и при чём тут GTA](https://eagle2000.space/rust/rust-simd-and-gta/)

---

## Contents

| File | What it demonstrates | Run command |
| --- | --- | --- |
| `examples/01_autovectorization.rs` | Automatic vectorization of a plain loop by LLVM | `cargo run --release --example 01_autovectorization` |
| `examples/02_intrinsics_sse_neon.rs` | Direct `std::arch` intrinsics (`x86_64` SSE & `aarch64` ARM NEON) with tail handling | `cargo run --release --example 02_intrinsics_sse_neon` |
| `examples/03_wide_crate.rs` | Portable SIMD on stable Rust with [`wide`](https://crates.io/crates/wide) and zero `unsafe` | `cargo run --release --example 03_wide_crate` |
| `examples/04_pulp_crate.rs` | Runtime CPU dispatch (AVX2 / SSE2 / NEON) via [`pulp`](https://github.com/sarah-quinones/pulp) | `cargo run --release --example 04_pulp_crate` |
| `examples/05_portable_simd_nightly.rs` | Experimental `std::simd::Simd<f32, 4>` (requires `nightly`) | `cargo +nightly run --release --example 05_portable_simd_nightly --features nightly_simd` |
| `examples/06_benchmark.rs` | Quick timing comparison on 10,000,003 `f32` elements using `std::time::Instant` | `cargo run --release --example 06_benchmark` |
| `benches/simd_bench.rs` | Statistical [`criterion`](https://crates.io/crates/criterion) benchmark with throughput (elem/s) | `cargo bench` |

---

## Inspecting Generated Assembly

To verify that the compiler actually emitted vector instructions (such as `addps` / `vaddps` on `x86_64` or `fadd.4s` on ARM64):

```bash
RUSTFLAGS="--emit=asm" cargo build --release --example 01_autovectorization
```

Or using [`cargo-show-asm`](https://crates.io/crates/cargo-show-asm):

```bash
cargo asm --example 01_autovectorization --release add_slices
```

---

## Links

- Blog: [eagle2000.space/en/](https://eagle2000.space/en/)
- Hashnode: [eagleblog.hashnode.dev](https://eagleblog.hashnode.dev/)
- YouTube: [@prog_lighthouse](https://www.youtube.com/@prog_lighthouse)
