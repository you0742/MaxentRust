//! 원본 density.tools의 부속 도구를 대응하는 함수 모음.
//! 각 함수는 자바 도구의 계산식과 입출력을 그대로 재현한다.

use crate::grid::Grid;
use std::collections::HashSet;

/// 자바 Stats.correlation: 모분산 표준편차를 쓰는 피어슨 상관계수.
pub fn correlation(x: &[f64], y: &[f64]) -> f64 {
    if x.len() != y.len() || x.is_empty() { return 0.0; }
    let n = x.len() as f64;
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    let stddev = |v: &[f64]| {
        let m = mean(v);
        (v.iter().map(|a| (a - m) * (a - m)).sum::<f64>() / v.len() as f64).sqrt()
    };
    let sx = stddev(x);
    let sy = stddev(y);
    if sx == 0.0 || sy == 0.0 { return 0.0; }
    let sum: f64 = x.iter().zip(y.iter()).map(|(a, b)| a * b).sum();
    (sum / n - mean(x) * mean(y)) / (sx * sy)
}

/// 자바 Correlation: 두 격자에서 모두 값이 있는 셀로 상관계수를 구한다.
pub fn correlation_grids(g1: &Grid, g2: &Grid) -> f64 {
    let mut x = vec![];
    let mut y = vec![];
    for r in 0..g1.rows {
        for c in 0..g1.cols {
            let a = g1.at(r, c);
            let b = g2.at(r, c);
            if !a.is_nan() && !b.is_nan() { x.push(a); y.push(b); }
        }
    }
    correlation(&x, &y)
}

/// 자바 Mask: 두 격자 모두 값이 있는 셀만 남긴다.
pub fn mask_grid(g: &Grid, m: &Grid) -> Grid {
    let mut out = Grid::new(g.xmin, g.ymin, g.cell, g.cols, g.rows);
    for r in 0..g.rows {
        for c in 0..g.cols {
            let a = g.at(r, c);
            let b = m.at(r, c);
            out.values[r * g.cols + c] = if !a.is_nan() && !b.is_nan() { a } else { f64::NAN };
        }
    }
    out
}

/// 자바 Threshold: 임계값 이상이면 1, 미만이면 0.
pub fn threshold_grid(g: &Grid, threshold: f64) -> Grid {
    let mut out = Grid::new(g.xmin, g.ymin, g.cell, g.cols, g.rows);
    for r in 0..g.rows {
        for c in 0..g.cols {
            let v = g.at(r, c);
            out.values[r * g.cols + c] = if !v.is_nan() && v >= threshold { 1.0 } else if v.is_nan() { f64::NAN } else { 0.0 };
        }
    }
    out
}

/// 자바 Sum: 격자의 유효 셀 합.
pub fn sum_grid(g: &Grid) -> f64 {
    g.values.iter().filter(|v| !v.is_nan()).sum()
}

/// 자바 Addconstant: 모든 유효 셀에 오프셋을 더한다.
pub fn add_constant(g: &Grid, offset: f64) -> Grid {
    let mut out = Grid::new(g.xmin, g.ymin, g.cell, g.cols, g.rows);
    for i in 0..g.values.len() {
        out.values[i] = if g.values[i].is_nan() { f64::NAN } else { g.values[i] + offset };
    }
    out
}

/// 자바 Union: 적어도 하나의 격자에 값이 있는 셀은 1, 그 외는 결측(nodata 0).
pub fn union_grid(grids: &[Grid]) -> Grid {
    let g0 = &grids[0];
    let mut out = Grid::new(g0.xmin, g0.ymin, g0.cell, g0.cols, g0.rows);
    for r in 0..g0.rows {
        for c in 0..g0.cols {
            let any = grids.iter().any(|g| !g.at(r, c).is_nan());
            out.values[r * g0.cols + c] = if any { 1.0 } else { f64::NAN };
        }
    }
    out
}

/// 자바 Count: 유효 셀 수, 합, 임계값 이상 비율, (선택) 범주별 개수를 세는다.
pub fn count_grid(g: &Grid, threshold: f64, categories: bool) -> (usize, usize, f64, f64, Vec<(f64, usize)>) {
    let total = g.rows * g.cols;
    let mut cnt = 0usize;
    let mut tcnt = 0usize;
    let mut sum = 0.0f64;
    let mut map: std::collections::HashMap<u64, (f64, usize)> = std::collections::HashMap::new();
    for r in 0..g.rows {
        for c in 0..g.cols {
            let v = g.at(r, c);
            if v.is_nan() { continue; }
            cnt += 1;
            sum += v;
            if threshold == -1.0 || v >= threshold { tcnt += 1; }
            if categories {
                let key = v.to_bits();
                let e = map.entry(key).or_insert((v, 0));
                e.1 += 1;
            }
        }
    }
    let fraction = if cnt > 0 { tcnt as f64 / cnt as f64 } else { 0.0 };
    let mut cats: Vec<(f64, usize)> = map.into_values().collect();
    cats.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    (cnt, total, fraction, sum, cats)
}

/// 자바 Scatter: 무작위 셀 10000개를 뽑아 모든 격자의 값을 한 줄에 출력한다.
pub fn scatter(grids: &[Grid]) -> Vec<String> {
    let mut rng = crate::random::JRandom::new(0);
    let nr = grids[0].rows as i32;
    let nc = grids[0].cols as i32;
    let mut out = vec![];
    for _ in 0..10000 {
        let r = rng.next_int(nr) as usize;
        let c = rng.next_int(nc) as usize;
        let has = grids.iter().all(|g| !g.at(r, c).is_nan());
        if has {
            let line = grids.iter().map(|g| format!(" {}", g.at(r, c))).collect::<Vec<_>>().join("");
            out.push(line);
        }
    }
    out
}

/// 자바 Coarsen: (2*radius+1) 블록 합으로 격자를 줄인다.
pub fn coarsen(g: &Grid, radius: usize) -> Grid {
    let reduce = 2 * radius + 1;
    let rr = (g.rows as f64 / reduce as f64).ceil() as usize;
    let cc = (g.cols as f64 / reduce as f64).ceil() as usize;
    let mut out = Grid::new(g.xmin, g.ymin, g.cell * reduce as f64, cc, rr);
    for r in 0..rr {
        for c in 0..cc {
            let mut sum = 0.0;
            let mut any = false;
            for dr in 0..reduce {
                for dc in 0..reduce {
                    let sr = r * reduce + dr;
                    let sc = c * reduce + dc;
                    if sr < g.rows && sc < g.cols {
                        let v = g.at(sr, sc);
                        if !v.is_nan() { sum += v; any = true; }
                    }
                }
            }
            out.values[r * cc + c] = if any { sum } else { f64::NAN };
        }
    }
    out
}

/// 자바 Plus: 여러 격자의 평균. 모든 격자에 값이 있는 셀만 살린다.
pub fn plus_grid(grids: &[Grid]) -> Grid {
    let g0 = &grids[0];
    let nf = grids.len() as f64;
    let mut out = Grid::new(g0.xmin, g0.ymin, g0.cell, g0.cols, g0.rows);
    for r in 0..g0.rows {
        for c in 0..g0.cols {
            let mut sum = 0.0;
            let mut all = true;
            for g in grids {
                let v = g.at(r, c);
                if v.is_nan() { all = false; }
                sum += v;
            }
            out.values[r * g0.cols + c] = if all { sum / nf } else { f64::NAN };
        }
    }
    out
}

/// 자바 ToBoolean: 값이 있는 셀은 1.
pub fn to_boolean(g: &Grid) -> Grid {
    let mut out = Grid::new(g.xmin, g.ymin, g.cell, g.cols, g.rows);
    for i in 0..g.values.len() {
        out.values[i] = if g.values[i].is_nan() { f64::NAN } else { 1.0 };
    }
    out
}

/// 자바 Checkerboard: 표본을 격자 블록의 홀짝으로 학습/시험 CSV로 나눈다.
/// 자바는 범위 검사를 하지 않고 toRow/toCol 음수 인덱스를 그대로 쓴다.
/// 반환은 (학습 행, 시험 행)으로, 각 행은 원본 CSV 줄 그대로다.
pub fn checkerboard(rows: &[String], header: &str, bpr: usize, bpc: usize, offset: f64, g: &Grid) -> (Vec<String>, Vec<String>) {
    let exclude_edge = 0.15;
    let mut train = vec![header.to_string()];
    let mut test = vec![header.to_string()];
    for row in rows {
        let f: Vec<&str> = row.split(',').collect();
        if f.len() < 3 { continue; }
        let x: f64 = f[1].trim().trim_matches('"').parse().unwrap_or(f64::NAN);
        let y: f64 = f[2].trim().trim_matches('"').parse().unwrap_or(f64::NAN);
        if x.is_nan() || y.is_nan() { continue; }
        // 자바 GridDimension.toRow/toCol: 음수 인덱스 허용.
        let r = g.rows as i64 - 1 - ((y - g.ymin) / g.cell).floor() as i64;
        let c = ((x - g.xmin) / g.cell).floor() as i64;
        let rb = (r as f64 * bpc as f64 / g.rows as f64 + offset) as i64;
        let cb = (c as f64 * bpr as f64 / g.cols as f64 + offset) as i64;
        let rb_f = r as f64 * bpc as f64 / g.rows as f64 + offset;
        let cb_f = c as f64 * bpr as f64 / g.cols as f64 + offset;
        if rb_f - rb as f64 > 1.0 - exclude_edge || cb_f - cb as f64 > 1.0 - exclude_edge { continue; }
        let is_train = ((rb + cb) % 2) == 0;
        if is_train { train.push(row.clone()); } else { test.push(row.clone()); }
    }
    (train, test)
}

/// 자바 Histogram: 각 레이어의 min/max와 비닝 빈도(전체 합으로 나눈 분수).
/// 반환은 (레이어별 min, max, 정규화 빈도)다.
pub fn histogram(grids: &[Grid], nbins: usize) -> (Vec<f64>, Vec<f64>, Vec<Vec<f64>>) {
    let mut min = vec![0.0; grids.len()];
    let mut max = vec![0.0; grids.len()];
    let mut freq = vec![vec![0.0; nbins]; grids.len()];
    for (j, g) in grids.iter().enumerate() {
        let mut started = false;
        for r in 0..g.rows {
            for c in 0..g.cols {
                let v = g.at(r, c);
                if v.is_nan() { continue; }
                if !started { min[j] = v; max[j] = v; started = true; }
                if min[j] > v { min[j] = v; }
                if max[j] < v { max[j] = v; }
            }
        }
        let span = max[j] - min[j];
        if span <= 0.0 { continue; }
        for r in 0..g.rows {
            for c in 0..g.cols {
                let v = g.at(r, c);
                if v.is_nan() { continue; }
                let mut bin = ((v - min[j]) / span * nbins as f64) as usize;
                if bin >= nbins { bin = nbins - 1; }
                freq[j][bin] += 1.0;
            }
        }
        let sum: f64 = freq[j].iter().sum();
        if sum > 0.0 { for b in freq[j].iter_mut() { *b /= sum; } }
    }
    (min, max, freq)
}

/// 자바 Interpolate: 두 격자 사이를 연도 간 선형 보간한다.
pub fn interpolate(g0: &Grid, g1: &Grid, y0: i32, y1: i32, year: i32) -> Grid {
    let mut out = Grid::new(g0.xmin, g0.ymin, g0.cell, g0.cols, g0.rows);
    let denom = (y1 - y0) as f64;
    for r in 0..g0.rows {
        for c in 0..g0.cols {
            let v0 = g0.at(r, c);
            let v1 = g1.at(r, c);
            out.values[r * g0.cols + c] = if v0.is_nan() || v1.is_nan() {
                f64::NAN
            } else {
                v0 + (v1 - v0) * (year - y0) as f64 / denom
            };
        }
    }
    out
}

/// 자바 CsvToGrid: CSV의 x,y 열로 격자를 만든다. 값이 있는 셀은 1, 나머지 0.
/// 헤더는 자바 CsvOnePass처럼 소문자로 맞춰 찾고, 숫자는 쉼표를 지우고 읽는다.
pub fn csv_to_grid(rows: &[String], header: &str, xcol: &str, ycol: &str, dim: &Grid) -> Grid {
    let heads: Vec<String> = header.split(',')
        .map(|s| s.trim().trim_matches('"').to_lowercase()).collect();
    let xcol = xcol.to_lowercase();
    let ycol = ycol.to_lowercase();
    let xi = heads.iter().position(|h| *h == xcol).unwrap_or(1);
    let yi = heads.iter().position(|h| *h == ycol).unwrap_or(2);
    let mut out = Grid::new(dim.xmin, dim.ymin, dim.cell, dim.cols, dim.rows);
    // 자바는 hasData가 항상 참이므로 빈 셀도 0으로 기록된다.
    for v in out.values.iter_mut() { *v = 0.0; }
    for row in rows {
        let f: Vec<&str> = row.split(',').collect();
        if f.len() <= xi.max(yi) { continue; }
        let x: f64 = f[xi].trim().trim_matches('"').replace(',', "").parse().unwrap_or(f64::NAN);
        let y: f64 = f[yi].trim().trim_matches('"').replace(',', "").parse().unwrap_or(f64::NAN);
        if x.is_nan() || y.is_nan() { continue; }
        // 자바 inBounds: 격자 범위 안일 때만.
        if x < dim.xmin || y < dim.ymin || x > dim.xmin + dim.cols as f64 * dim.cell || y > dim.ymin + dim.rows as f64 * dim.cell { continue; }
        let c = ((x - dim.xmin) / dim.cell).floor() as usize;
        let r = dim.rows - 1 - ((y - dim.ymin) / dim.cell).floor() as usize;
        if r < dim.rows && c < dim.cols { out.values[r * dim.cols + c] = 1.0; }
    }
    out
}

/// 자바 SubSample: interval 간격으로 격자를 표본 추출한다.
pub fn subsample(g: &Grid, interval: usize) -> Grid {
    let interval = interval.max(1);
    let nr = (g.rows + interval - 1) / interval;
    let nc = (g.cols + interval - 1) / interval;
    let mut out = Grid::new(g.xmin, g.ymin, g.cell * interval as f64, nc, nr);
    for r in 0..nr {
        for c in 0..nc {
            out.values[r * nc + c] = g.at(r * interval, c * interval);
        }
    }
    out
}

/// 자바 Reproject: 새 차원으로 격자를 다시 샘플링한다(가장 가까운 셀).
pub fn reproject(g: &Grid, xmin: f64, ymin: f64, cell: f64, nr: usize, nc: usize) -> Grid {
    let mut out = Grid::new(xmin, ymin, cell, nc, nr);
    for r in 0..nr {
        for c in 0..nc {
            // 자바 dim2.toXY(r,c): 셀 중심 좌표.
            let x = xmin + (c as f64 + 0.5) * cell;
            let y = ymin + (nr as f64 - r as f64 - 0.5) * cell;
            out.values[r * nc + c] = g.sample(x, y);
        }
    }
    out
}

/// 자바 Stats.auc: 동률 처리를 포함한 단일 AUC. 결측은 제외한다.
pub fn auc(pres: &[f64], absence: &[f64]) -> f64 {
    let mut d: Vec<f64> = pres.iter().copied().filter(|v| v.is_finite()).collect();
    let mut y: Vec<f64> = absence.iter().copied().filter(|v| v.is_finite()).collect();
    if d.is_empty() || y.is_empty() { return f64::NAN; }
    d.sort_by(|a, b| a.total_cmp(b));
    y.sort_by(|a, b| a.total_cmp(b));
    let (dn, yn) = (d.len(), y.len());
    let (mut dc, mut yc) = (0usize, 0usize);
    let mut auc2 = 0i64;
    while dc < dn || yc < yn {
        let t = if dc < dn && (yc == yn || d[dc] < y[yc]) { d[dc] } else { y[yc] };
        let (mut de, mut ye) = (0i64, 0i64);
        while dc < dn && d[dc] == t { de += 1; dc += 1; }
        while yc < yn && y[yc] == t { ye += 1; yc += 1; }
        let l = yc as i64 - ye;
        auc2 += de * l * 2 + de * ye;
    }
    auc2 as f64 / (dn as f64 * yn as f64 * 2.0)
}

/// 자바 SampleSet.spatialFilter: 무작위 순열 후 mindist 이내 점제를 버린다.
pub fn spatial_filter(pts: &[(f64, f64)], mindist: f64, rng: &mut crate::random::JRandom) -> Vec<(f64, f64)> {
    let n = pts.len();
    let rnd: Vec<f64> = (0..n).map(|_| rng.next_double()).collect();
    // 자바 SampleSet.spatialFilter는 randomPermutation(DoubleIndexSort)으로 순서를 정한다.
    let order = crate::sorts::DoubleIndexSort::sort(&rnd);
    let mut kept: Vec<(f64, f64)> = Vec::new();
    for &j in &order {
        let s = pts[j];
        let close = kept.iter().any(|k| {
            let dlat = s.0 - k.0;
            let dlon = s.1 - k.1;
            (dlat * dlat + dlon * dlon).sqrt() < mindist
        });
        if !close { kept.push(s); }
    }
    kept
}

/// 자바 Jiggle: 레이어 값에 백분율만큼의 무작위 잡음을 더한다.
/// 반환은 잡음이 더된 행(원본 첫 두 열은 그대로).
pub fn jiggle_rows(rows: &[String], min: &[f64], max: &[f64], percent: f64, rng: &mut crate::random::JRandom) -> Vec<String> {
    let nlayers = min.len();
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let f: Vec<&str> = row.split(',').collect();
        if f.len() < nlayers + 3 { out.push(row.clone()); continue; }
        let mut line = format!("{},{}", f[0], f[1]);
        line.push(',');
        line.push_str(f[2]);
        for i in 0..nlayers {
            let v: f64 = f[i + 3].trim().trim_matches('"').parse().unwrap_or(f64::NAN);
            let v = if v.is_nan() { v } else {
                v + (2.0 * (rng.next_double() - 0.5) * percent) * (max[i] - min[i]) / 100.0
            };
            line.push_str(&format!(",{}", v));
        }
        out.push(line);
    }
    out
}

/// 자바 Reduce: interval 간격으로 격자를 줄인다. 새 셀 중심에 가장 가까운 원본 값을 쓴다.
pub fn reduce_grid(g: &Grid, interval: f64) -> Grid {
    if interval < 1.0 { return g.clone(); }
    let nrows = ((g.rows as f64) / interval).ceil() as usize;
    let ncols = ((g.cols as f64) / interval).ceil() as usize;
    let cell2 = g.cell * interval;
    let mut out = Grid::new(g.xmin, g.ymin, cell2, ncols, nrows);
    let mut best = vec![f64::INFINITY; nrows * ncols];
    for r in 0..g.rows {
        for c in 0..g.cols {
            let v = g.at(r, c);
            if v.is_nan() { continue; }
            let x = g.xmin + (c as f64 + 0.5) * g.cell;
            let y = g.ymin + (g.rows as f64 - r as f64 - 0.5) * g.cell;
            let c2 = (((x - g.xmin) / cell2).floor()) as usize;
            let r2 = (nrows as f64 - 1.0 - ((y - g.ymin) / cell2).floor()) as usize;
            if r2 >= nrows || c2 >= ncols { continue; }
            let x2 = g.xmin + (c2 as f64 + 0.5) * cell2;
            let y2 = g.ymin + (nrows as f64 - r2 as f64 - 0.5) * cell2;
            let dist = (x - x2) * (x - x2) + (y - y2) * (y - y2);
            let idx = r2 * ncols + c2;
            if dist < best[idx] { best[idx] = dist; out.values[idx] = v; }
        }
    }
    for v in out.values.iter_mut() { if v.is_nan() { *v = f64::NAN; } }
    out
}

/// 자바 RestrictToOccupied(임계값 없음): 표본까지의 거리에 따라 격자 값을 줄인다.
pub fn restrict_to_occupied(g: &Grid, samples: &[(usize, usize)], mindist: f64, maxdist: f64) -> Grid {
    let mut out = Grid::new(g.xmin, g.ymin, g.cell, g.cols, g.rows);
    for r in 0..g.rows {
        for c in 0..g.cols {
            let val = g.at(r, c);
            if val.is_nan() { out.values[r * g.cols + c] = f64::NAN; continue; }
            let mut mind = f64::INFINITY;
            for &(rr, cc) in samples {
                let d = (r as f64 - rr as f64) * (r as f64 - rr as f64)
                    + (c as f64 - cc as f64) * (c as f64 - cc as f64);
                if d < mind { mind = d; }
            }
            let d = mind.sqrt();
            out.values[r * g.cols + c] = if d <= mindist { val }
                else if d >= maxdist { 0.0 }
                else { val * (maxdist - d) / (maxdist - mindist) };
        }
    }
    out
}

/// 자바 RandomSample: 격자에서 무작위 배경 점 n개를 뽑아 좌표와 레이어 값을 반환한다.
/// 원본 Extractor.readSamples와 같은 저수지 표본(전체 유효 셀 행 우선 훑기).
pub fn random_sample_grids(grids: &[Grid], n: usize, rng: &mut crate::random::JRandom) -> Vec<(f64, f64, Vec<f64>)> {
    let g0 = &grids[0];
    let mut bg: Vec<(f64, f64, Vec<f64>)> = Vec::new();
    let mut seen: u64 = 0;
    for r in 0..g0.rows {
        for c in 0..g0.cols {
            let vals: Vec<f64> = grids.iter().map(|g| g.at(r, c)).collect();
            if vals.iter().any(|v| v.is_nan()) { continue; }
            seen += 1;
            let x = g0.xmin + (c as f64 + 0.5) * g0.cell;
            let y = g0.ymin + (g0.rows as f64 - r as f64 - 0.5) * g0.cell;
            if bg.len() < n {
                bg.push((x, y, vals));
            } else {
                let rnd = if seen < i32::MAX as u64 { rng.next_int(seen as i32) }
                    else { (rng.next_long() % seen as i64) as i32 };
                if rnd >= 0 && (rnd as usize) < n { bg[rnd as usize] = (x, y, vals); }
            }
        }
    }
    bg
}

/// 자바 JackAUC: 한 잠키프 격자에서 표본점 값과 그 값보다 작은 셀의 비율을 구한다.
pub fn jackauc_frac(grid: &Grid, x: f64, y: f64) -> (f64, f64) {
    let val = grid.sample(x, y);
    let mut cnt = 0usize;
    let mut sum = 0usize;
    for r in 0..grid.rows {
        for c in 0..grid.cols {
            let v = grid.at(r, c);
            if v.is_nan() { continue; }
            cnt += 1;
            if v < val { sum += 2; }
            if v == val { sum += 1; }
        }
    }
    let frac = if cnt > 0 { sum as f64 / (2.0 * cnt as f64) } else { 0.0 };
    (val, frac)
}

/// 자바 Csv2Grid: 행·열 색인과 값 열을 가진 CSV로 격자를 만든다.
/// geographic이면 행·열은 좌표이고 dim의 toRow/toCol로 셀에 mapped 된다.
/// CSV에 없는 셀은 결측이다.
pub fn csv2grid(rows: &[String], header: &str, rowname: &str, colname: &str,
                convertcol: &str, dim: &Grid, geographic: bool) -> Grid {
    // 자바 Csv2Grid는 CsvOnePass를 쓰므로 헤더를 소문자로 맞춘다.
    let heads: Vec<String> = header.split(',')
        .map(|s| s.trim().trim_matches('"').to_lowercase()).collect();
    let rowname = rowname.to_lowercase();
    let colname = colname.to_lowercase();
    let convertcol = convertcol.to_lowercase();
    let ri = heads.iter().position(|h| *h == rowname).unwrap_or(0);
    let ci = heads.iter().position(|h| *h == colname).unwrap_or(1);
    let vi = heads.iter().position(|h| *h == convertcol).unwrap_or(heads.len() - 1);
    let mut map: std::collections::HashMap<(i64, i64), f64> = std::collections::HashMap::new();
    for row in rows {
        let f: Vec<&str> = row.split(',').collect();
        if f.len() <= ri.max(ci).max(vi) { continue; }
        let (rr, cc) = if geographic {
            let x: f64 = f[ci].trim().trim_matches('"').replace(',', "").parse().unwrap_or(f64::NAN);
            let y: f64 = f[ri].trim().trim_matches('"').replace(',', "").parse().unwrap_or(f64::NAN);
            if x.is_nan() || y.is_nan() { continue; }
            (dim.rows as i64 - 1 - ((y - dim.ymin) / dim.cell).floor() as i64,
             ((x - dim.xmin) / dim.cell).floor() as i64)
        } else {
            let rr: i64 = f[ri].trim().trim_matches('"').replace(',', "").parse().unwrap_or(i64::MIN);
            let cc: i64 = f[ci].trim().trim_matches('"').replace(',', "").parse().unwrap_or(i64::MIN);
            (rr, cc)
        };
        let v: f64 = f[vi].trim().trim_matches('"').replace(',', "").parse().unwrap_or(f64::NAN);
        map.insert((rr, cc), v);
    }
    let mut out = Grid::new(dim.xmin, dim.ymin, dim.cell, dim.cols, dim.rows);
    for r in 0..dim.rows {
        for c in 0..dim.cols {
            out.values[r * dim.cols + c] = *map.get(&(r as i64, c as i64)).unwrap_or(&f64::NAN);
        }
    }
    out
}

/// 자바 Mid.pred: 레이어 값의 정규화 위치로 출현 확률을 만든다.
/// s<0.3이면 s+0.7, s>0.7이면 (1-s)+0.7을 곱한다.
pub fn mid_pred(vals: &[f64], min: &[f64], max: &[f64]) -> f64 {
    let mut p = 1.0;
    for i in 0..vals.len() {
        let span = max[i] - min[i];
        if span <= 0.0 { continue; }
        let s = (vals[i] - min[i]) / span;
        if s < 0.3 { p *= s + 0.7; }
        if s > 0.7 { p *= (1.0 - s) + 0.7; }
    }
    p
}

/// 자바 Mid.apply: 모든 레이어에 값이 있는 셀에 mid_pred를 쓴다.
/// min/max는 자바가 배경 점 10000개(저수지 표본, Random(0))의 값으로 정한다.
pub fn mid_apply(grids: &[Grid]) -> Grid {
    let nf = grids.len();
    let mut rng = crate::random::JRandom::new(0);
    let bg = crate::tools::random_sample_grids(grids, 10000, &mut rng);
    let mut min = vec![f64::MAX; nf];
    let mut max = vec![f64::MIN; nf];
    for (_, _, vals) in &bg {
        for i in 0..nf {
            if vals[i] < min[i] { min[i] = vals[i]; }
            if vals[i] > max[i] { max[i] = vals[i]; }
        }
    }
    let g0 = &grids[0];
    let mut out = Grid::new(g0.xmin, g0.ymin, g0.cell, g0.cols, g0.rows);
    for r in 0..g0.rows {
        for c in 0..g0.cols {
            let vals: Vec<f64> = grids.iter().map(|g| g.at(r, c)).collect();
            out.values[r * g0.cols + c] = if vals.iter().any(|v| v.is_nan()) { f64::NAN }
                else { mid_pred(&vals, &min, &max) };
        }
    }
    out
}

/// 자바 tools.Node: 거리 변환 우선순위 큐의 노드.
#[derive(Clone, Copy)]
pub struct Node { pub r: usize, pub c: usize, pub heap_index: i64, pub qweight: f64 }

/// 자바 tools.NodePriorityQueue: qweight 기준 이진 힙.
pub struct NodePriorityQueue { heap: Vec<Node>, num_elements: usize }

impl NodePriorityQueue {
    pub fn new(n: usize) -> NodePriorityQueue {
        NodePriorityQueue { heap: Vec::with_capacity(n), num_elements: 0 }
    }
    fn heap_set(&mut self, i: usize, nd: Node) {
        if i < self.heap.len() { self.heap[i] = nd; } else { self.heap.push(nd); }
        self.heap[i].heap_index = i as i64;
    }
    pub fn insert(&mut self, nd: Node) {
        let i = self.num_elements;
        self.num_elements += 1;
        self.heap_set(i, nd);
        // 자바 reducedWeight: 힙 인덱스에서 부모보다 작으면 올린다.
        let mut j = nd.heap_index as usize;
        while j > 0 && self.heap[(j - 1) / 2].qweight > nd.qweight {
            let parent = self.heap[(j - 1) / 2];
            self.heap_set(j, parent);
            j = (j - 1) / 2;
        }
        self.heap_set(j, nd);
    }
    pub fn contains(&self, heap_index: i64) -> bool { heap_index != -1 }
    pub fn is_empty(&self) -> bool { self.num_elements == 0 }
    pub fn delete_min(&mut self) -> Node {
        let result = self.heap[0];
        self.num_elements -= 1;
        let target = self.heap[self.num_elements];
        let mut i = 0;
        while 2 * i + 2 < self.num_elements {
            let c1 = self.heap[2 * i + 1];
            let c2 = self.heap[2 * i + 2];
            if c1.qweight >= target.qweight && c2.qweight >= target.qweight { break; }
            let child = if self.heap[2 * i + 1].qweight <= self.heap[2 * i + 2].qweight { 2 * i + 1 } else { 2 * i + 2 };
            self.heap_set(i, self.heap[child]);
            i = child;
        }
        if 2 * i + 1 < self.num_elements && self.heap[2 * i + 1].qweight < target.qweight {
            self.heap_set(i, self.heap[2 * i + 1]);
            i = 2 * i + 1;
        }
        self.heap_set(i, target);
        result
    }
    pub fn get(&self, i: usize) -> Node { self.heap[i] }
    pub fn set_weight(&mut self, i: usize, w: f64) { self.heap[i].qweight = w; }
}

/// 자바 tools.DeBiasedFeature.eval: 편향을 뺀 특성값.
pub fn debiased_feature(f_val: f64, bias_val: f64, sample_mean: f64) -> f64 {
    sample_mean + bias_val * (f_val - sample_mean)
}

/// 자바 tools.NceasMonge: 예측값과 표본 id를 짝지어 dataset,siteid,pred 행을 만든다.
pub fn nceas_monge(pred_values: &[f64], samples: &[(String, String)]) -> Vec<(String, String, f64)> {
    samples.iter().enumerate()
        .map(|(j, (ds, sid))| (ds.clone(), sid.clone(), pred_values.get(j).copied().unwrap_or(f64::NAN)))
        .collect()
}

/// 자바 tools.GetvalAll: 모든 레이어에 값이 있는 셀의 좌표와 값을 탭으로 출력한다.
pub fn getval_all(grids: &[Grid]) -> Vec<String> {
    let g0 = &grids[0];
    let mut out = vec![format!("X\tY{}", grids.iter().map(|_| "\tval").collect::<Vec<_>>().join(""))];
    for r in 0..g0.rows {
        for c in 0..g0.cols {
            let vals: Vec<f64> = grids.iter().map(|g| g.at(r, c)).collect();
            if vals.iter().any(|v| v.is_nan()) { continue; }
            let x = g0.xmin + (c as f64 + 0.5) * g0.cell;
            let y = g0.ymin + (g0.rows as f64 - r as f64 - 0.5) * g0.cell;
            let mut line = format!("{}\t{}", x, y);
            for v in &vals { line.push_str(&format!("\t{}", v)); }
            out.push(line);
        }
    }
    out
}

/// 자바 tools.FromBRTFormat: 예측 파일을 행 우선으로 격자에 채운다.
pub fn from_brt(pred_values: &[f64], nrows: usize, ncols: usize) -> Grid {
    let mut out = Grid::new(0.0, 0.0, 1.0, ncols, nrows);
    for i in 0..nrows * ncols {
        out.values[i] = pred_values.get(i).copied().unwrap_or(f64::NAN);
    }
    out
}

/// 자바 tools.RandomSample3: 값이 있는 무작위 셀 n개를 뽑아 좌표와 값을 출력한다.
pub fn random_sample3(grids: &[Grid], n: usize, rng: &mut crate::random::JRandom) -> Vec<(f64, f64, Vec<f64>)> {
    let g0 = &grids[0];
    let nr = g0.rows as i32;
    let nc = g0.cols as i32;
    let mut out = Vec::new();
    while out.len() < n {
        let r = rng.next_int(nr) as usize;
        let c = rng.next_int(nc) as usize;
        let vals: Vec<f64> = grids.iter().map(|g| g.at(r, c)).collect();
        if vals.iter().any(|v| v.is_nan()) { continue; }
        let x = g0.xmin + (c as f64 + 0.5) * g0.cell;
        let y = g0.ymin + (g0.rows as f64 - r as f64 - 0.5) * g0.cell;
        out.push((x, y, vals));
    }
    out
}

/// 자바 PMedian의 측정 유형.
#[derive(Clone, Copy, PartialEq)]
pub enum PMeasure { L1, L2, Max, Geom, Err }

/// 자바 PMedian.measure: 차이 벡터에 대한 측정값.
pub fn pmedian_measure(d: &[f64], m: PMeasure) -> f64 {
    if d.is_empty() { return 0.0; }
    match m {
        PMeasure::L1 => d.iter().map(|v| v.abs()).sum::<f64>() / d.len() as f64,
        PMeasure::L2 => (d.iter().map(|v| v * v).sum::<f64>()).sqrt() / d.len() as f64,
        PMeasure::Max | PMeasure::Err => d.iter().map(|v| v.abs()).fold(0.0, f64::max),
        PMeasure::Geom => {
            let mut x = d[0];
            for v in &d[1..] { x *= v; }
            x.powf(1.0 / d.len() as f64)
        }
    }
}

/// 자바 PMedian.measure(a,b,scale): 변수별 차이를 스케일로 나눈 뒤 측정한다.
pub fn pmedian_measure_scaled(a: &[f64], b: &[f64], scale: &[f64], is_cat: &[bool], m: PMeasure) -> f64 {
    let d: Vec<f64> = a.iter().zip(b.iter()).zip(scale.iter()).zip(is_cat.iter())
        .map(|(((x, y), s), c)| {
            if *c { if x == y { 0.0 } else { 1.0 } }
            else if *s == 0.0 { if x == y { 0.0 } else { 1.0 } }
            else { (x - y) / s }
        }).collect();
    pmedian_measure(&d, m)
}

/// 자바 PMedian.width: 변수별 범위 폭과 최소·최대를 돌려준다.
pub fn pmedian_width(a: &[Vec<f64>], is_cat: &[bool]) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let dim = a[0].len();
    let mut mins = vec![0.0; dim];
    let mut maxs = vec![0.0; dim];
    let mut cat_vals: Vec<HashSet<u64>> = (0..dim).map(|_| HashSet::new()).collect();
    for (i, row) in a.iter().enumerate() {
        for j in 0..dim {
            if is_cat[j] { cat_vals[j].insert(row[j].to_bits()); }
            else {
                if i == 0 || row[j] < mins[j] { mins[j] = row[j]; }
                if i == 0 || row[j] > maxs[j] { maxs[j] = row[j]; }
            }
        }
    }
    let width: Vec<f64> = (0..dim).map(|j| if is_cat[j] { cat_vals[j].len() as f64 } else { maxs[j] - mins[j] }).collect();
    (width, mins, maxs)
}

/// 자바 PMedian.pmedianDistance: 각 행의 최소 거리의 중앙값. (거리, 완전일치 비율)
pub fn pmedian_distance(a: &[Vec<f64>], b: &[Vec<f64>], scale: &[f64], is_cat: &[bool], m: PMeasure) -> (f64, f64) {
    let mut dist = vec![0.0; a.len()];
    let mut num_exact = 0;
    for (i, ra) in a.iter().enumerate() {
        let mut mind = 0.0;
        for (j, rb) in b.iter().enumerate() {
            let x = pmedian_measure_scaled(ra, rb, scale, is_cat, m);
            if j == 0 || x < mind { mind = x; }
        }
        if mind == 0.0 { num_exact += 1; }
        dist[i] = mind;
    }
    let frac = num_exact as f64 / a.len() as f64;
    (pmedian_median(&dist), frac)
}

/// 자바 PMedian.median.
pub fn pmedian_median(d: &[f64]) -> f64 {
    let mut s = d.to_vec();
    s.sort_by(|a, b| a.total_cmp(b));
    s[s.len() / 2]
}

/// 자바 PMedian.rangeMidPointShift.
pub fn pmedian_midpoint_shift(a: &[Vec<f64>], b: &[Vec<f64>], is_cat: &[bool], m: PMeasure) -> f64 {
    let (widthb, _mins_b, maxs_b) = pmedian_width(b, is_cat);
    let _ = widthb;
    let (_, mins_b, _) = pmedian_width(b, is_cat);
    let (widtha, mins_a, maxs_a) = pmedian_width(a, is_cat);
    let mut d = vec![];
    for i in 0..a[0].len() {
        if is_cat[i] { continue; }
        let mida = (mins_a[i] + maxs_a[i]) / 2.0;
        let midb = (mins_b[i] + maxs_b[i]) / 2.0;
        let shift = (mida - midb).abs();
        d.push(if widtha[i] == 0.0 { if shift == 0.0 { 0.0 } else { 1.0 } } else { shift / widtha[i] });
    }
    pmedian_measure(&d, m)
}

/// 자바 PMedian.rangeSizeReduction.
pub fn pmedian_size_reduction(a: &[Vec<f64>], b: &[Vec<f64>], is_cat: &[bool]) -> f64 {
    let (widtha, _, _) = pmedian_width(a, is_cat);
    let (widthb, _, _) = pmedian_width(b, is_cat);
    let d: Vec<f64> = (0..widtha.len()).map(|i| {
        let delta = if widtha[i] == 0.0 { 1.0 } else { widthb[i] / widtha[i] };
        delta.min(1.0)
    }).collect();
    1.0 - pmedian_measure(&d, PMeasure::Geom)
}

/// 자바 PMedian.rangeOverlap.
pub fn pmedian_overlap(a: &[Vec<f64>], b: &[Vec<f64>], is_cat: &[bool], dont_scale: bool) -> f64 {
    let (mut widtha, mins_a, maxs_a) = pmedian_width(a, is_cat);
    if dont_scale { for w in widtha.iter_mut() { *w = 1.0; } }
    let (_, mins_b, maxs_b) = pmedian_width(b, is_cat);
    let d: Vec<f64> = (0..a[0].len()).map(|i| {
        if is_cat[i] {
            let sa: HashSet<u64> = a.iter().map(|r| r[i].to_bits()).collect();
            let sb: HashSet<u64> = b.iter().map(|r| r[i].to_bits()).collect();
            let cnt = sa.iter().filter(|v| sb.contains(v)).count();
            cnt as f64 / sa.len() as f64
        } else {
            let o = maxs_a[i].min(maxs_b[i]) - mins_a[i].max(mins_b[i]);
            if o < 0.0 { 0.0 } else if widtha[i] == 0.0 { 1.0 } else { o / widtha[i] }
        }
    }).collect();
    pmedian_measure(&d, PMeasure::L1)
}

/// 자바 tools.RandomSample2: 분포 격자의 누적 임계값으로 표본을 뽑는다.
/// 반환은 각 표본의 (값, 셀 좌표). 시간 시드를 쓰는 자바와 달리 시드를 받는다.
pub fn random_sample2(distr: &Grid, n: usize, rng: &mut crate::random::JRandom) -> Vec<(f64, usize, usize)> {
    let mut cumulative: Vec<f64> = (0..n).map(|_| rng.next_double() * 100.0).collect();
    cumulative.sort_by(|a, b| a.total_cmp(b));
    let mut closest = vec![101.0; n];
    let mut where_set: Vec<(usize, usize)> = vec![(usize::MAX, usize::MAX); n];
    for r in 0..distr.rows {
        for c in 0..distr.cols {
            let val = distr.at(r, c);
            if val.is_nan() { continue; }
            let index = cumulative.binary_search_by(|v| v.total_cmp(&val)).unwrap_or_else(|i| i);
            for i in index..n {
                let d = (val - cumulative[i]).abs();
                if d < closest[i] { closest[i] = d; where_set[i] = (r, c); } else { break; }
            }
            for i in (0..index).rev() {
                let d = (val - cumulative[i]).abs();
                if d < closest[i] { closest[i] = d; where_set[i] = (r, c); } else { break; }
            }
        }
    }
    (0..n).map(|i| (cumulative[i], where_set[i].0, where_set[i].1)).collect()
}
