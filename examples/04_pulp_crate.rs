//! Пример 4: Рантайм-диспетчеризация SIMD через крейт `pulp`.
//!
//! `pulp` сам определяет возможности процессора в рантайме (AVX-512, AVX2, SSE2, NEON)
//! и безопасно (без ручного `unsafe`) запускает оптимальную векторную реализацию,
//! а также сам делит срез на векторный `head` и скалярный `tail`.
//!
//! Запуск:
//!   cargo run --release --example 04_pulp_crate

use pulp::{Arch, Simd, WithSimd};

struct AddSlices<'a> {
    a: &'a [f32],
    b: &'a [f32],
    out: &'a mut [f32],
}

impl<'a> WithSimd for AddSlices<'a> {
    type Output = ();

    #[inline(always)]
    fn with_simd<S: Simd>(self, simd: S) -> Self::Output {
        let len = self.a.len().min(self.b.len()).min(self.out.len());
        let (a_head, a_tail) = S::as_simd_f32s(&self.a[..len]);
        let (b_head, b_tail) = S::as_simd_f32s(&self.b[..len]);
        let (out_head, out_tail) = S::as_mut_simd_f32s(&mut self.out[..len]);

        for ((&va, &vb), vout) in a_head.iter().zip(b_head).zip(out_head) {
            *vout = simd.add_f32s(va, vb);
        }

        for ((&va, &vb), vout) in a_tail.iter().zip(b_tail).zip(out_tail) {
            *vout = va + vb;
        }
    }
}

struct ScaleInPlace<'a> {
    data: &'a mut [f32],
    factor: f32,
}

impl<'a> WithSimd for ScaleInPlace<'a> {
    type Output = ();

    #[inline(always)]
    fn with_simd<S: Simd>(self, simd: S) -> Self::Output {
        let (head, tail) = S::as_mut_simd_f32s(self.data);
        let factor = simd.splat_f32s(self.factor);

        for x in head {
            *x = simd.mul_f32s(factor, *x);
        }
        for x in tail {
            *x *= self.factor;
        }
    }
}

fn main() {
    let arch = Arch::new();

    let a = [1.0_f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
    let b = [10.0_f32; 9];
    let mut out = [0.0_f32; 9];

    arch.dispatch(AddSlices {
        a: &a,
        b: &b,
        out: &mut out,
    });
    println!("pulp AddSlices:   {:?}", out);
    assert_eq!(out, [11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0]);

    let mut scaled = vec![1.0_f32, 2.0, 3.0, 4.0, 5.0];
    arch.dispatch(ScaleInPlace {
        data: &mut scaled,
        factor: 3.0,
    });
    println!("pulp ScaleInPlace:{:?}", scaled);
    assert_eq!(scaled, [3.0, 6.0, 9.0, 12.0, 15.0]);
}
