#![allow(unused, dead_code, incomplete_features)]
use std::{cell::OnceCell, str::FromStr};

use astro_float::BigFloat;
use kbonaci::*;
// use dashu_float::DBig;
// use dashu_int::IBig;

static mut CONSTS: OnceCell<[BigFloat; 2]> = OnceCell::new();

fn main() {
    // #[allow(static_mut_refs)]
    // unsafe { CONSTS.set([
    // let sqrt5 = BigFloat::from_i8(5).sqrt();
    // let phi = (BigFloat::from_u8(1) + sqrt5) / BigFloat::from_i8(2);
    // BigFloat::from_str("5").unwrap().powf(&BigFloat::from_str("0.5").unwrap()),
    // (BigFloat::from_str("1").unwrap() + BigFloat::from_str("5").unwrap().powf(&BigFloat::from_str("0.5").unwrap())) / BigFloat::from_str("2").unwrap(),
    // ]).unwrap() };

    let p = 100000;
    for i in (10..100usize).step_by(100) {
        let input = BigFloat::from_u64(i as _, p).powi(i, p, astro_float::RoundingMode::None);
        // println!("{}", input.to_string().len());
        let start = std::time::Instant::now();
        let output = std::hint::black_box(big_explicit_fib(input, p));
        let duration = start.elapsed();
        dbg!(i, duration);
        println!(
            "Time elapsed in expensive_function() is: {} - {:?}",
            output.to_string(),
            duration
        );
        // dbg!(output);
    }
}

fn muls() -> BigInt {
    let mut x = BigInt::from_str("987654321234567890987654321209876543234567898765432345678987654323456789098765432123456789009876543212345678909876543234567890987654321234567890876543234987654321234567890987654321209876543234567898765432345678987654323456789098765432123456789009876543212345678909876543234567890987654321234567890876543234987654321234567890987654321209876543234567898765432345678987654323456789098765432123456789009876543212345678909876543234567890987654321234567890876543234").unwrap();
    for _ in 0..6 {
        x = x.mul_no_copy(&x);
    }
    dbg!(x.nums.len());
    x
}
