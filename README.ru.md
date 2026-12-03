[English](README.md) | **Русский**

# SIMD в Rust: практические примеры кода

Репозиторий с запускаемыми примерами к статье блога **EagleBlog** (и выпуску подкаста «Rust в деталях»):
- 🇷🇺 [Ускоряем ускоряемое: SIMD и при чём тут GTA](https://eagle2000.space/rust/rust-simd-and-gta/)
- 🇺🇸 [Speeding Up the Speedable: SIMD and What GTA Has to Do With It](https://eagle2000.space/en/rust/rust-simd-and-gta/)

---

## Содержимое

| Файл | Что демонстрирует | Команда запуска |
| --- | --- | --- |
| `examples/01_autovectorization.rs` | Автоматическая векторизация обычного цикла компилятором LLVM | `cargo run --release --example 01_autovectorization` |
| `examples/02_intrinsics_sse_neon.rs` | Прямые интринсики `std::arch` (`x86_64` SSE и `aarch64` ARM NEON) + обработка «хвоста» | `cargo run --release --example 02_intrinsics_sse_neon` |
| `examples/03_wide_crate.rs` | Переносимый SIMD на stable Rust с крейтом [`wide`](https://crates.io/crates/wide) без `unsafe` | `cargo run --release --example 03_wide_crate` |
| `examples/04_pulp_crate.rs` | Рантайм-диспетчеризация CPU (AVX2 / SSE2 / NEON) через [`pulp`](https://github.com/sarah-quinones/pulp) | `cargo run --release --example 04_pulp_crate` |
| `examples/05_portable_simd_nightly.rs` | Экспериментальный `std::simd::Simd<f32, 4>` (требует `nightly`) | `cargo +nightly run --release --example 05_portable_simd_nightly --features nightly_simd` |
| `examples/06_benchmark.rs` | Быстрый замер времени на 10 000 003 `f32` через `std::time::Instant` | `cargo run --release --example 06_benchmark` |
| `benches/simd_bench.rs` | Статистический бенчмарк на [`criterion`](https://crates.io/crates/criterion) с пропускной способностью (elem/s) | `cargo bench` |

---

## Проверка сгенерированного ассемблера

Чтобы убедиться, что компилятор действительно сгенерировал векторные инструкции (например, `addps` / `vaddps` на x86_64 или `fadd.4s` на ARM64):

```bash
RUSTFLAGS="--emit=asm" cargo build --release --example 01_autovectorization
```

Или с помощью [`cargo-show-asm`](https://crates.io/crates/cargo-show-asm):

```bash
cargo asm --example 01_autovectorization --release add_slices
```

---

## Ссылки

- Блог: [eagle2000.space](https://eagle2000.space/)
- Telegram-канал: «Маяк программиста» ([t.me/prog_lighthouse](https://t.me/prog_lighthouse))
