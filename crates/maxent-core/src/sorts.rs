//! 원본 density.DoubleIndexSort, density.FloatIndexSort, density.DoubleIterator 대응.
//! 자바 퀵소트는 안정 정렬이 아니므로 동률의 인덱스 순서까지 재현한다.

/// 자바 density.DoubleIndexSort: 값으로 인덱스를 오름차순 정렬한다.
/// NaN이나 -무한이 있으면 자바처럼 예외(패닉)를 낸다.
pub struct DoubleIndexSort;

impl DoubleIndexSort {
    pub fn sort(vals: &[f64]) -> Vec<usize> {
        let mut a: Vec<usize> = (0..vals.len()).collect();
        for &v in vals {
            if v.is_nan() {
                panic!("NaN encountered in DoubleIndexSort");
            }
            if v == f64::NEG_INFINITY {
                panic!("-0.0 encountered in DoubleIndexSort");
            }
        }
        sort1(&mut a, 0, vals.len(), vals);
        a
    }
}

fn swap<T>(x: &mut [T], a: usize, b: usize) {
    x.swap(a, b);
}

fn vecswap<T>(x: &mut [T], a: usize, b: usize, n: usize) {
    for i in 0..n {
        swap(x, a + i, b + i);
    }
}

fn med3(x: &[usize], a: usize, b: usize, c: usize, vals: &[f64]) -> usize {
    if vals[x[a]] < vals[x[b]] {
        if vals[x[b]] < vals[x[c]] { b }
        else if vals[x[a]] < vals[x[c]] { c }
        else { a }
    } else {
        if vals[x[b]] > vals[x[c]] { b }
        else if vals[x[a]] > vals[x[c]] { c }
        else { a }
    }
}

fn sort1(x: &mut [usize], off: usize, len: usize, vals: &[f64]) {
    // 가장 작은 배열은 삽입 정렬.
    if len < 7 {
        for i in off..off + len {
            let mut j = i as isize;
            while j > off as isize && vals[x[(j - 1) as usize]] > vals[x[j as usize]] {
                swap(x, j as usize, (j - 1) as usize);
                j -= 1;
            }
        }
        return;
    }
    // 분할 원소 v를 고른다.
    let mut m = off + len / 2;
    if len > 7 {
        let mut l = off;
        let mut n = off + len - 1;
        if len > 40 {
            let s = len / 8;
            l = med3(x, l, l + s, l + 2 * s, vals);
            m = med3(x, m - s, m, m + s, vals);
            n = med3(x, n - 2 * s, n - s, n, vals);
        }
        m = med3(x, l, m, n, vals);
    }
    let v = vals[x[m]];
    // 불변식: v* (<v)* (>v)* v*. 자바는 부호 있는 인덱스라 c가 -1까지 갈 수 있다.
    let mut a = off as isize;
    let mut b = a;
    let mut c = (off + len - 1) as isize;
    let mut d = c;
    loop {
        while b <= c && vals[x[b as usize]] <= v {
            if vals[x[b as usize]] == v {
                swap(x, a as usize, b as usize);
                a += 1;
            }
            b += 1;
        }
        while c >= b && vals[x[c as usize]] >= v {
            if vals[x[c as usize]] == v {
                swap(x, c as usize, d as usize);
                d -= 1;
            }
            c -= 1;
        }
        if b > c {
            break;
        }
        swap(x, b as usize, c as usize);
        b += 1;
        c -= 1;
    }
    // 분할 원소를 가운데로 되돌린다.
    let n = off + len;
    let s = std::cmp::min((a - off as isize) as usize, (b - a) as usize);
    vecswap(x, off, (b - s as isize) as usize, s);
    let s = std::cmp::min((d - c) as usize, (n as isize - d - 1) as usize);
    vecswap(x, b as usize, (n as isize - s as isize) as usize, s);
    // 분할되지 않은 부분만 재귀 정렬.
    if b - a > 1 {
        sort1(x, off, (b - a) as usize, vals);
    }
    if d - c > 1 {
        sort1(x, n - (d - c) as usize, (d - c) as usize, vals);
    }
}

/// 자바 density.FloatIndexSort: float 값 버전.
/// 원본에서는 주석 처리된 Project.toCumulative에서만 쓰인다.
pub struct FloatIndexSort;

impl FloatIndexSort {
    pub fn sort(vals: &[f32]) -> Vec<usize> {
        let mut a: Vec<usize> = (0..vals.len()).collect();
        for &v in vals {
            if v.is_nan() {
                panic!("NaN encountered in FloatIndexSort");
            }
            if v == f32::NEG_INFINITY {
                panic!("-0.0 encountered in FloatIndexSort");
            }
        }
        sort1f(&mut a, 0, vals.len(), vals);
        a
    }
}

fn med3f(x: &[usize], a: usize, b: usize, c: usize, vals: &[f32]) -> usize {
    if vals[x[a]] < vals[x[b]] {
        if vals[x[b]] < vals[x[c]] { b }
        else if vals[x[a]] < vals[x[c]] { c }
        else { a }
    } else {
        if vals[x[b]] > vals[x[c]] { b }
        else if vals[x[a]] > vals[x[c]] { c }
        else { a }
    }
}

fn sort1f(x: &mut [usize], off: usize, len: usize, vals: &[f32]) {
    if len < 7 {
        for i in off..off + len {
            let mut j = i as isize;
            while j > off as isize && vals[x[(j - 1) as usize]] > vals[x[j as usize]] {
                swap(x, j as usize, (j - 1) as usize);
                j -= 1;
            }
        }
        return;
    }
    let mut m = off + len / 2;
    if len > 7 {
        let mut l = off;
        let mut n = off + len - 1;
        if len > 40 {
            let s = len / 8;
            l = med3f(x, l, l + s, l + 2 * s, vals);
            m = med3f(x, m - s, m, m + s, vals);
            n = med3f(x, n - 2 * s, n - s, n, vals);
        }
        m = med3f(x, l, m, n, vals);
    }
    let v = vals[x[m]];
    let mut a = off as isize;
    let mut b = a;
    let mut c = (off + len - 1) as isize;
    let mut d = c;
    loop {
        while b <= c && vals[x[b as usize]] <= v {
            if vals[x[b as usize]] == v {
                swap(x, a as usize, b as usize);
                a += 1;
            }
            b += 1;
        }
        while c >= b && vals[x[c as usize]] >= v {
            if vals[x[c as usize]] == v {
                swap(x, c as usize, d as usize);
                d -= 1;
            }
            c -= 1;
        }
        if b > c {
            break;
        }
        swap(x, b as usize, c as usize);
        b += 1;
        c -= 1;
    }
    let n = off + len;
    let s = std::cmp::min((a - off as isize) as usize, (b - a) as usize);
    vecswap(x, off, (b - s as isize) as usize, s);
    let s = std::cmp::min((d - c) as usize, (n as isize - d - 1) as usize);
    vecswap(x, b as usize, (n as isize - s as isize) as usize, s);
    if b - a > 1 {
        sort1f(x, off, (b - a) as usize, vals);
    }
    if d - c > 1 {
        sort1f(x, n - (d - c) as usize, (d - c) as usize, vals);
    }
}

/// 자바 density.DoubleIterator: n개의 값을 순서대로 내는 추상 이터레이터.
/// 원본은getNext를 서브클래스가 구현하고, getvals로 한 번에 모은다.
pub struct DoubleIterator {
    i: usize,
    n: usize,
    next: Box<dyn FnMut(usize) -> f64>,
}

impl DoubleIterator {
    pub fn new(n: usize, f: impl FnMut(usize) -> f64 + 'static) -> Self {
        DoubleIterator { i: 0, n, next: Box::new(f) }
    }
    pub fn has_next(&self) -> bool { self.i < self.n }
    pub fn reset(&mut self) { self.i = 0; }
    pub fn get_next(&mut self) -> f64 {
        let v = (self.next)(self.i);
        self.i += 1;
        v
    }
    /// 자바 getvals(div): 처음부터 다시 순회하며 각 값을 div로 나눈다.
    pub fn get_vals(&mut self, div: f64) -> Vec<f64> {
        self.reset();
        let mut out = Vec::with_capacity(self.n);
        while self.has_next() {
            out.push(self.get_next() / div);
        }
        out
    }
}