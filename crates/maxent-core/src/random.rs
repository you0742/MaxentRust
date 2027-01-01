//! 자바 java.util.Random과 동일한 48비트 LCG 난수 생성기.

pub struct JRandom {
    seed: i64,
}

impl JRandom {
    pub fn new(s: i64) -> JRandom {
        JRandom { seed: (s ^ 0x5DEECE66D) & 0xFFFF_FFFF_FFFF }
    }
    /// 현재 내부 상태. 자바처럼 반복 사이에 생성기 상태를 넘길 때 쓴다.
    pub fn state(&self) -> i64 { self.seed }
    /// 상태를 직접 복원한다.
    pub fn from_state(s: i64) -> JRandom { JRandom { seed: s } }

    fn next(&mut self, bits: i32) -> i32 {
        self.seed = (self.seed.wrapping_mul(0x5DEECE66D).wrapping_add(0xB)) & 0xFFFF_FFFF_FFFF;
        ((self.seed >> (48 - bits)) & ((1i64 << bits) - 1)) as i32
    }

    pub fn next_int(&mut self, bound: i32) -> i32 {
        let r = self.next(31);
        let m = bound - 1;
        if (bound & m) == 0 {
            ((bound as i64 * r as i64) >> 31) as i32
        } else {
            // 자바 Random.nextInt: u - (u%bound) + m 이 32비트 부호 오버플로(음수)면
            // 다시 뽑는다. i64로 계산하면 오버플로를 못 보므로 2^31 미만일 때만 반환한다.
            let mut u = r;
            loop {
                let v = u % bound;
                let t = (u as i64) - (v as i64) + (m as i64);
                if t < (1i64 << 31) {
                    return v;
                }
                u = self.next(31);
            }
        }
    }

    pub fn next_long(&mut self) -> i64 {
        ((self.next(32) as i64) << 32) | (self.next(32) as i64 & 0xFFFF_FFFF)
    }

    /// 자바 Random.nextDouble(): next(26)<<27 + next(27) 를 2^53 으로 나눈 값.
    pub fn next_double(&mut self) -> f64 {
        let hi = self.next(26) as i64;
        let lo = self.next(27) as i64;
        (((hi << 27) + lo) as f64) / ((1u64 << 53) as f64)
    }
}
