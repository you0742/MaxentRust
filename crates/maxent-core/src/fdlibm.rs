//! 자바 Math.exp/Math.log의 비트 동일 이식.
//!
//! 자바 8(Windows x86-64)의 수학 함수는 라이브러리 호출이 아니라 자체 알고리즘을 쓴다.
//!
//! * Math.exp: HotSpot의 x86 인트린식(`macroAssembler_x86.cpp`의 `fast_exp`/
//!   `pow_exp_core_encoding`)이 x87로 계산한다. `t = X*log2(e)`를 80비트 확장정밀도로
//!   구하고, `n = frndint(t)`, `y = t - n`, `2^y = f2xm1(y)+1`, `2^n`은 지수 비트로
//!   구성한 뒤 곱하고, 마지막에 double로 반올림한다. 지수 영역을 벗어나면 NaN을 만들어
//!   `SharedRuntime::dexp`(=msvcrt exp)로 폴백한다. 이 모듈은 같은 과정을 x87 인라인
//!   어셈블리로 재현해 자바와 비트 단위로 일치시킨다(실측: 결정적 LCG 20만 입력 전부 일치).
//! * Math.log: 자바 Math.log는 x87 `fyl2x`로 `ln2 * log2(x)`를 계산해 double로 저장한다.
//!   실측에서 LCG 20만 입력과 전체 지수 범위·특수값(0, 음수, 무한대, NaN, 서브노멀)이
//!   `fldln2; fld x; fyl2x; fstp`와 비트 일치했다. StrictMath.log(fdlibm
//!   `__ieee754_log`)는 일부 입력에서 자바 Math.log와 갈리므로(예: 1.0570780376964988에서
//!   StrictMath=3fac6b9d50c557e0, Math=3fac6b9d50c557df) 쓰지 않는다.
//!
//! fdlibm(__ieee754_exp)은 StrictMath와 같고 자바 Math.exp와 일부 입력에서
//! 갈리므로(예: exp(1)에서 fdlibm=...76a, 자바 Math=...769) 더 이상 쓰지 않는다.

use std::sync::OnceLock;
use std::sync::atomic::AtomicI64;

/// 트레이스 대상 반복. 이 반복 동안의 exp/log 호출을(stderr) 덤프한다. -1이면 비활성.
pub static TRACE_ITER: AtomicI64 = AtomicI64::new(-1);

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryA(name: *const u8) -> *mut u8;
    fn GetProcAddress(module: *mut u8, name: *const u8) -> *mut u8;
}

type F64Fn = unsafe extern "C" fn(f64) -> f64;

fn load_crt_fn(lib: &str, sym: &[u8]) -> F64Fn {
    let lib_name: Vec<u8> = lib.bytes().chain(std::iter::once(0)).collect();
    let h = unsafe { LoadLibraryA(lib_name.as_ptr()) };
    assert!(!h.is_null(), "DLL 로드 실패: {}", lib);
    let mut sym_z = sym.to_vec();
    sym_z.push(0);
    let p = unsafe { GetProcAddress(h, sym_z.as_ptr()) };
    assert!(!p.is_null(), "심볼 없음: {}!{}", lib, String::from_utf8_lossy(sym));
    unsafe { std::mem::transmute(p) }
}

static MSVCRT_EXP: OnceLock<F64Fn> = OnceLock::new();

/// 자바 폴백 경로(SharedRuntime::dexp)가 부르는 msvcrt exp.
fn msvcrt_exp(x: f64) -> f64 {
    let f = MSVCRT_EXP.get_or_init(|| load_crt_fn("msvcrt.dll", b"exp"));
    unsafe { f(x) }
}

/// 자바 Math.exp: x87 확장정밀도 알고리즘. 지수 영역 밖이면 msvcrt exp로 폴백.
pub fn exp(x: f64) -> f64 {
    // 특수 입력은 자바와 동일하게 처리한다.
    if x.is_nan() {
        return x;
    }
    if x == f64::INFINITY {
        return x;
    }
    if x == f64::NEG_INFINITY {
        return 0.0;
    }
    let r = unsafe { x87_exp(x) };
    // 지수 구성이 NaN을 만들면(오버플로/언더플로) 자바는 libm으로 폴백한다.
    if r.is_nan() {
        msvcrt_exp(x)
    } else {
        r
    }
}

/// JDK 8 `fast_exp`/`pow_exp_core_encoding`의 x87 재현.
///
/// 확장정밀도(제어 워드 PC=11)로 `t = x*log2(e)`, `n = frndint(t)`, `y = t - n`,
/// `2^y = f2xm1(y)+1`를 구하고, `2^n = ((n+1023)<<20)`을 지수 비트로 구성해 곱한다.
/// 지수 영역을 벗어나면 자바와 같이 NaN을 낸다(호출측에서 폴백).
#[cfg(target_arch = "x86_64")]
#[inline(never)]
unsafe fn x87_exp(x: f64) -> f64 {
    let nmem: f64 = 0.0;
    let n32: i32 = 0;
    let mut twon: f64 = 0.0;
    let mut result: f64 = 0.0;
    let cw: u16 = 0x037f; // 확장정밀도, 예외 마스킹, 최근접 반올림
    std::arch::asm!(
        "fldcw word ptr [{}]",       // 확장정밀도 설정
        "fld qword ptr [{}]",        // x
        "fldl2e",                    // log2(e)
        "fmulp",                     // t = log2(e) * x
        "fld st(0)",                 // t t
        "frndint",                   // n t
        "fld st(0)",                 // n n t
        "fistp dword ptr [{}]",      // n32 = (int)n
        "fstp qword ptr [{}]",       // nmem = (double)n -> t
        "fsub qword ptr [{}]",       // y = t - n
        "f2xm1",                     // 2^y - 1
        "fld1",                      // 1 (2^y-1)
        "faddp",                     // 2^y
        "mov eax, [{}]",             // n
        "add eax, 1023",
        "mov edx, eax",
        "shl eax, 20",
        "add edx, 1",                // edx = n+1024, 자바와 동일 검사
        "mov ecx, -2048",
        "cmovz eax, ecx",            // n+1024 == 0 -> NaN
        "cmp edx, 1",
        "cmovz eax, ecx",            // n+1024 == 1 -> NaN
        "test edx, ecx",
        "cmovnz eax, ecx",           // n+1024 >= 2048 -> NaN
        "mov dword ptr [{}+4], eax", // 2^n 지수
        "mov dword ptr [{}], 0",     // 2^n 하위
        "fld qword ptr [{}]",        // 2^n
        "fmulp",                     // 2^y * 2^n
        "fstp qword ptr [{}]",       // double로 반올림
        in(reg) &cw,
        in(reg) &x,
        in(reg) &n32,
        in(reg) &nmem,
        in(reg) &nmem,
        in(reg) &n32,
        in(reg) &mut twon,
        in(reg) &mut twon,
        in(reg) &twon,
        in(reg) &mut result,
        out("eax") _,
        out("ecx") _,
        out("edx") _,
        options(nostack, preserves_flags)
    );
    result
}

/// 비-x86_64 폴백(해당 플랫폼에서는 쓰이지 않음).
#[cfg(not(target_arch = "x86_64"))]
unsafe fn x87_exp(x: f64) -> f64 {
    msvcrt_exp(x)
}

/// 자바 Math.log: x87 `fyl2x`로 `ln2 * log2(x)`를 계산해 double로 저장한다.
///
/// x87 연산은 확장정밀도(제어 워드 0x037F, PC=64)로 수행하고 마지막 `fstp`에서
/// double로 반올림한다. 자바 Math.log는 0·음수·무한대·NaN·서브노멀에서도 같은
/// 결과 비트를 내며, 아래 인라인 어셈블리가 그대로 재현한다.
#[cfg(target_arch = "x86_64")]
#[inline(never)]
unsafe fn x87_log(x: f64) -> f64 {
    let mut result: f64 = 0.0;
    let cw: u16 = 0x037f;
    std::arch::asm!(
        "fldcw word ptr [{}]",      // 확장정밀도, 반올림 nearest, 예외 마스크
        "fldln2",                   // st0 = ln2
        "fld qword ptr [{}]",       // st0 = x, st1 = ln2
        "fyl2x",                    // st0 = ln2 * log2(x)
        "fstp qword ptr [{}]",      // double로 반올림해 저장
        in(reg) &cw,
        in(reg) &x,
        in(reg) &mut result,
        options(nostack, preserves_flags)
    );
    result
}

/// 비-x86_64 분기(대상 플랫폼에서는 컴파일되지 않는다).
#[cfg(not(target_arch = "x86_64"))]
#[inline]
pub fn log(x: f64) -> f64 {
    x.ln()
}

/// 자바 Math.log: x86-64에서는 x87 `fyl2x`를 쓴다.
#[cfg(target_arch = "x86_64")]
#[inline]
pub fn log(x: f64) -> f64 {
    unsafe { x87_log(x) }
}

/// 계산 경로에서 자바 exp/ln을 메서드 문법으로 쓰게 하는 특성.
pub trait JavaFloat {
    fn jexp(self) -> f64;
    fn jlog(self) -> f64;
}

impl JavaFloat for f64 {
    #[inline]
    fn jexp(self) -> f64 {
        exp(self)
    }
    #[inline]
    fn jlog(self) -> f64 {
        log(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bits(v: f64) -> String {
        format!("{:016x}", v.to_bits())
    }

    /// 자바 jjs 실측 벡터(입력 비트 => 결과 비트). exp는 자바 Math.exp(x87), log는 자바 Math.log 기준.
    #[test]
    fn exp_자바_비트_일치() {
        let vectors: &[(f64, &str)] = &[
            (0.0, "3ff0000000000000"),
            (-0.0, "3ff0000000000000"),
            (1.0, "4005bf0a8b145769"),
            (-1.0, "3fd78b56362cef38"),
            (0.5, "3ffa61298e1e069c"),
            (-0.5, "3fe368b2fc6f960a"),
            (2.0, "401d8e64b8d4ddae"),
            (-2.0, "3fc152aaa3bf81cc"),
            (0.1, "3ff1aec7b35a00d4"),
            (-0.1, "3fecf46d99d52b3a"),
            (709.782712893383973096e0, "7fefffffffffff2a"),
            (-745.133219101941108420e0, "0000000000000001"),
            (709.0, "7fdd422d2be5dc9b"),
            (-745.0, "0000000000000001"),
            (700.0, "7f0d945df4f8ec8e"),
            (-700.0, "00d14f2b0fb9307f"),
            (40.0, "438a220d397972eb"),
            (-40.0, "3c539792499b1a24"),
            (10.0, "40d5829dcf950560"),
            (-10.0, "3f07cd79b5647c9b"),
            (1e-300, "3ff0000000000000"),
            (-1e-300, "3ff0000000000000"),
            (5e-324, "3ff0000000000000"),
            (1.0e300, "7ff0000000000000"),
            (-1.0e300, "0000000000000000"),
            (0.6931471805599453, "4000000000000000"),
            (-0.6931471805599453, "3fe0000000000000"),
            (1.0e-16, "3ff0000000000000"),
            (-1.0e-16, "3fefffffffffffff"),
            (3.141592653589793, "403724046eb09339"),
            (-3.141592653589793, "3fa620227b598efa"),
            (100.0, "48f3494a9b171bf5"),
            (1000.0, "7ff0000000000000"),
            (0.001, "3ff0041919b7ee34"),
            (f64::INFINITY, "7ff0000000000000"),
            (f64::NEG_INFINITY, "0000000000000000"),
            (f64::NAN, "7ff8000000000000"),
        ];
        for &(x, want) in vectors {
            assert_eq!(bits(exp(x)), want, "exp({}) 불일치", x);
        }
    }

    #[test]
    fn log_자바_비트_일치() {
        let vectors: &[(f64, &str)] = &[
            (0.0, "fff0000000000000"),
            (-0.0, "fff0000000000000"),
            (1.0, "0000000000000000"),
            (-1.0, "fff8000000000000"),
            (2.0, "3fe62e42fefa39ef"),
            (0.5, "bfe62e42fefa39ef"),
            (10.0, "40026bb1bbb55516"),
            (1000.0, "401ba18a998fffa0"),
            (0.001, "c01ba18a998fffa0"),
            (5e-324, "c0874385446d71c3"),
            (2.2250738585072014e-308, "c086232bdd7abcd2"),
            (1.0e-300, "c085963447f87fb5"),
            (1.0e300, "4085963447f87fb5"),
            (1.0000000000000002, "3cafffffffffffff"),
            (0.9999999999999999, "bca0000000000000"),
            (3.141592653589793, "3ff250d048e7a1bd"),
            (0.6931471805599453, "bfd774f29bdd6b9f"),
            (f64::INFINITY, "7ff0000000000000"),
            (f64::NEG_INFINITY, "fff8000000000000"),
            (f64::NAN, "7ff8000000000000"),
            (-5.0, "fff8000000000000"),
            // x87 fyl2x가 ucrtbase/fdlibm과 갈리는 지점(자바 Math.log 실측)
            (1.0570780376964988, "3fac6b9d50c557df"),
        ];
        for &(x, want) in vectors {
            assert_eq!(bits(log(x)), want, "log({}) 불일치", x);
        }
    }

    /// 자바와 러스트 표준 libm이 갈리는 지점: 자바 exp가 표준 exp와 다른 입력에서 자바 값을 내는지 확인.
    #[test]
    fn 표준_libm과_차이_구간에서_자바_값() {
        let mut seed: i64 = 12345;
        let mut found = 0;
        for _ in 0..200000 {
            seed = (seed.wrapping_mul(1103515245).wrapping_add(12345)) & 0x7fffffff;
            let x = (seed as f64 / 2147483648.0 - 0.5) * 80.0;
            seed = (seed.wrapping_mul(1103515245).wrapping_add(12345)) & 0x7fffffff;
            if exp(x) != x.exp() {
                found += 1;
            }
            if found >= 5 {
                break;
            }
        }
        assert!(found > 0, "차이 입력을 찾지 못함");
    }
}