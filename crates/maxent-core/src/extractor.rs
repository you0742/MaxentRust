//! 원본 density.Extractor와 SampleSet2.read의 도구용 포팅.
//!
//! Getval과 ToBRTFormat이 쓰는 경로만 옮겼다: 표본 파일에서 출현점을 읽고,
//! 레이어 열이 없으면 격자에서 값을 추출하고, nRandom개 배경점을 저수지 표본으로
//! 고른다. 캐시 격자(.mxe) 생성은 자바 Extractor.CachedGridFilename이 하지만
//! 러스트는 원본 파일을 직접 읽으므로 생략한다(값은 같다).

use crate::grid::Grid;
use crate::params;

/// 표본 한 행: 좌표와 레이어별 값. 결측은 NaN.
pub struct ExtractedSample {
    pub name: String,
    pub lon: f64,
    pub lat: f64,
    pub vals: Vec<f64>,
}

/// 추출 결과: 치수, 출현 표본, 배경 점과 그 값, 레이어 이름.
pub struct Extracted {
    pub layer_names: Vec<String>,
    pub xmin: f64,
    pub ymin: f64,
    pub cell: f64,
    pub rows: usize,
    pub cols: usize,
    pub samples: Vec<ExtractedSample>,
    pub bg: Vec<(f64, f64)>,
    /// bg_vals[레이어][배경 점].
    pub bg_vals: Vec<Vec<f64>>,
}

/// 자바 SampleSet.NODATA_value.
pub const NODATA: f64 = -9999.0;

/// 자바 Extractor.extractSamples(files, nRandom, trainsamples, null, layers, species).
/// allowpartialdata가 거짓이면 결측이 있는 표본을 버린다.
pub fn extract(
    file_names: &[String],
    n_random: usize,
    sample_file: &str,
    layer_names: &[String],
    species: Option<&str>,
    allowpartialdata: bool,
    rng_seed: i64,
) -> std::io::Result<Extracted> {
    let mut grids: Vec<Grid> = Vec::with_capacity(file_names.len());
    for f in file_names {
        grids.push(Grid::read_grid(f, NODATA)?);
    }
    let g0 = &grids[0];
    for (i, g) in grids.iter().enumerate().skip(1) {
        if g.cols != g0.cols || g.rows != g0.rows
            || (g.xmin - g0.xmin).abs() > 1e-9
            || (g.ymin - g0.ymin).abs() > 1e-9
            || (g.cell - g0.cell).abs() > 1e-9 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("파일 {}과 {}의 지리적 치수가 다르다", file_names[0], file_names[i]),
            ));
        }
    }
    let n = layer_names.len();

    // 표본 파일 읽기: 자바 SampleSet2.read.
    let mut csv = crate::csv::Csv::open(sample_file)?;
    let headers = csv.headers.clone();
    if headers.len() < 3 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("표본 파일 {}에 필요한 열이 부족하다", sample_file),
        ));
    }
    // 레이어 이름 → 표본 파일의 환경 열 인덱스(firstEnvVar 기준).
    let mut layer_to_column = vec![-1i64; n];
    for j in 0..n {
        for (i, h) in headers.iter().enumerate().skip(3) {
            if layer_names[j] == *h {
                layer_to_column[j] = i as i64;
                break;
            }
        }
    }
    let missing_fields = layer_to_column.iter().any(|c| *c == -1);
    // 자바 longFirst: 두 번째 열이 위도이고 세 번째가 경도면 바꾼다.
    let c2 = headers[1].to_lowercase();
    let c3 = headers[2].to_lowercase();
    let long_first = !(c2.contains("lat") && !c3.contains("lat"));
    if !long_first {
        params::utils::warn(&format!("interpreting {} column of sample file as latitude", headers[1]));
    }

    let species_set: Option<String> = species.map(|s| s.to_string());
    let mut samples: Vec<ExtractedSample> = Vec::new();
    // 격자에서 채워야 하는 열: 표본 파일에 없는 열.
    while let Some(fields) = csv.get_record() {
        let spid = fields[0].replace('"', "");
        if let Some(sp) = &species_set {
            if *sp != spid { continue; }
        }
        let mut x: f64;
        let mut y: f64;
        let mut r: i64 = -1;
        let mut c: i64 = -1;
        match (fields[1].parse::<f64>(), fields[2].parse::<f64>()) {
            (Ok(xx), Ok(yy)) => {
                x = xx;
                y = yy;
                if !long_first { std::mem::swap(&mut x, &mut y); }
                let cf = ((x - g0.xmin) / g0.cell).floor();
                let rf = g0.rows as f64 - 1.0 - ((y - g0.ymin) / g0.cell).floor();
                if cf.is_finite() && rf.is_finite() && cf >= 0.0 && rf >= 0.0
                    && (cf as usize) < g0.cols && (rf as usize) < g0.rows {
                    r = rf as i64;
                    c = cf as i64;
                }
            }
            _ => { x = 0.0; y = 0.0; }
        }
        let mut vals = vec![NODATA; n];
        let mut skipped = false;
        for j in 0..n {
            let idx = layer_to_column[j];
            if idx >= 0 {
                let i = idx as usize;
                if i < fields.len() && !fields[i].trim().is_empty() {
                    vals[j] = fields[i].parse().unwrap_or(NODATA);
                }
            }
            if vals[j] == NODATA && idx >= 0 {
                params::utils::warn2(
                    &format!("표본 파일 {}의 좌표 {},{}에 변수 {}의 값이 없다",
                        sample_file, x, y, layer_names[j]),
                    "samplemissingsomedata",
                );
                if !allowpartialdata { skipped = true; break; }
            }
        }
        if skipped { continue; }
        if missing_fields && (r < 0 || c < 0) {
            params::utils::warn2(
                &format!("표본 파일 {}의 좌표 {},{}가 환경 데이터의 경계 밖이라 건너뛴다",
                    sample_file, x, y),
                "sampleoutofbounds",
            );
            continue;
        }
        samples.push(ExtractedSample { name: spid, lon: x, lat: y, vals });
    }

    // 격자에서 값 채우기: 자바 extractSample. 스캔은 (행, 열) 순으로 하지만
    // 출력 순서는 표본 파일 순서를 유지한다(자바는 train.getSamples() 순으로 출력).
    let samples_len = samples.len();
    let mut indexed: Vec<(usize, ExtractedSample)> = samples.into_iter().enumerate().collect();
    indexed.sort_by(|a, b| {
        let ra = g0.rows as f64 - 1.0 - ((a.1.lat - g0.ymin) / g0.cell).floor();
        let ca = ((a.1.lon - g0.xmin) / g0.cell).floor();
        let rb = g0.rows as f64 - 1.0 - ((b.1.lat - g0.ymin) / g0.cell).floor();
        let cb = ((b.1.lon - g0.xmin) / g0.cell).floor();
        ra.partial_cmp(&rb).unwrap_or(std::cmp::Ordering::Equal)
            .then(ca.partial_cmp(&cb).unwrap_or(std::cmp::Ordering::Equal))
    });
    let mut extracted: Vec<Option<ExtractedSample>> = (0..samples_len).map(|_| None).collect();
    for (orig, mut s) in indexed {
        let mut cntmissing = 0;
        let mut warned = false;
        for j in 0..n {
            if layer_to_column[j] >= 0 {
                // 표본 파일에 있던 값: 결측이면 세기만 한다.
                if s.vals[j] == NODATA { cntmissing += 1; }
                continue;
            }
            let rf = g0.rows as f64 - 1.0 - ((s.lat - g0.ymin) / g0.cell).floor();
            let cf = ((s.lon - g0.xmin) / g0.cell).floor();
            if rf < 0.0 || cf < 0.0 || rf as usize >= g0.rows || cf as usize >= g0.cols {
                cntmissing += 1;
                s.vals[j] = NODATA;
                continue;
            }
            let (r, c) = (rf as usize, cf as usize);
            if !grids[j].has_data(r, c) {
                cntmissing += 1;
                s.vals[j] = NODATA;
                if !warned {
                    params::utils::warn2(
                        &format!("표본 좌표 {},{}에 변수 {}의 데이터가 없다",
                            s.lon, s.lat, layer_names[j]),
                        "samplemissingsomedata",
                    );
                    warned = true;
                }
            } else {
                // 자바 LazyGrid.eval은 float을 돌려준다.
                s.vals[j] = grids[j].at(r, c) as f32 as f64;
            }
        }
        if cntmissing == n || (cntmissing > 0 && !allowpartialdata) {
            params::utils::warn(&format!(
                "{}, {}의 표본을 건너뛴다{}",
                s.lon, s.lat,
                if cntmissing == n { " (환경 데이터가 전혀 없다)" } else { "" }
            ));
            continue;
        }
        extracted[orig] = Some(s);
    }
    let kept: Vec<ExtractedSample> = extracted.into_iter().flatten().collect();

    // 배경 점: 자바 readSamples의 저수지 표본. 모든 격자에 값이 있는 셀만.
    let mut rng = crate::random::JRandom::new(rng_seed);
    let mut bg: Vec<(f64, f64)> = Vec::new();
    let mut bg_vals: Vec<Vec<f64>> = vec![Vec::new(); n];
    if n_random > 0 {
        let mut seen: u64 = 0;
        for r in 0..g0.rows {
            for c in 0..g0.cols {
                let mut ok = true;
                let mut vals = vec![0.0f64; n];
                for j in 0..n {
                    if grids[j].has_data(r, c) {
                        vals[j] = grids[j].at(r, c) as f32 as f64;
                    } else { ok = false; break; }
                }
                if !ok { continue; }
                seen += 1;
                let x = g0.xmin + (c as f64 + 0.5) * g0.cell;
                let y = g0.ymin + (g0.rows as f64 - r as f64 - 0.5) * g0.cell;
                if bg.len() < n_random {
                    bg.push((x, y));
                    for j in 0..n { bg_vals[j].push(vals[j]); }
                } else {
                    let rnd = if seen < i32::MAX as u64 {
                        rng.next_int(seen as i32)
                    } else {
                        (rng.next_long() % seen as i64) as i32
                    };
                    if rnd >= 0 && (rnd as usize) < n_random {
                        bg[rnd as usize] = (x, y);
                        for j in 0..n { bg_vals[j][rnd as usize] = vals[j]; }
                    }
                }
            }
        }
    }

    Ok(Extracted {
        layer_names: layer_names.to_vec(),
        xmin: g0.xmin,
        ymin: g0.ymin,
        cell: g0.cell,
        rows: g0.rows,
        cols: g0.cols,
        samples: kept,
        bg,
        bg_vals,
    })
}

/// 자바 Double.toString과 같은 표기: 정수 값은 ".0"을 붙인다.
/// 동률(버릴 자리가 정확히 5)일 때 자바는 짝수 끝자리 후보를 고르지만
/// 러스트는 위로 간다. 동률을 감지해 마지막 자리가 홀수면 1을 내린다.
pub fn java_double(v: f64) -> String {
    if v.is_nan() { return "NaN".to_string(); }
    if v.is_infinite() { return if v > 0.0 { "Infinity" } else { "-Infinity" }.to_string(); }
    let s = format!("{}", v);
    if !s.contains('.') && !s.contains('e') && !s.contains('E') {
        return format!("{}.0", s);
    }
    // 정확한 십진 전개에서 동률이면 짝수 끝자리 표기로 바꾼다.
    if let Some(fixed) = java_double_tie_even(v, &s) { fixed } else { s }
}

/// 러스트 표기가 동률 반올림 결과인지 확인하고, 동률이었으면 짝수 끝자리
/// 표기를 돌려준다. 동률이 아니거나 끝자리가 이미 짝수면 None을 돌려준다.
/// 러스트는 동률에서 올림 후보를 내므로, 정확한 전개를 잘라낸 절단값 t와 t+1
/// 중 자바가 고를 짝수 후보만 남긴다. 접두부 일치에 의존하지 않고 절단값과
/// 완전 일치를 검사한다.
fn java_double_tie_even(v: f64, rust: &str) -> Option<String> {
    if rust.contains('e') || rust.contains('E') { return None; }
    let exact = exact_decimal(v);
    let dot = rust.find('.')?;
    let frac = &rust[dot + 1..];
    // 같은 값이므로 정수부가 같다. 정확한 전개의 소수부에서 러스트 자리수만
    // 잘라낸 절단값 t를 만든다.
    let exact_frac = exact.get(dot + 1..)?;
    if frac.len() > exact_frac.len() { return None; }
    let t = &exact_frac[..frac.len()];
    let extra = &exact_frac[frac.len()..];
    // 버릴 부분이 정확히 "5"로 시작해 모두 0이면 동률이다.
    if !(extra.starts_with('5') && extra[1..].chars().all(|c| c == '0')) { return None; }
    // 러스트는 동률에서 올림 후보를 내므로 frac은 절단값 t 또는 t+1이어야 한다.
    let t_up = increment_last(t);
    if frac != t && frac != t_up { return None; }
    // 짝수 후보: 러스트 끝자리가 홀수면 짝수 후보는 t(러스트 끝자리 -1)이고,
    // 이미 짝수면 러스트 표기가 그대로 짝수 후보이다. 홀수를 1 내릴 때는
    // 빌림이 없으므로 끝자리만 바꾸면 된다.
    let last = rust.chars().last()?;
    if !last.is_ascii_digit() { return None; }
    if (last as u8 - b'0') % 2 == 0 { return None; }
    let mut out = rust.to_string();
    let len = out.len();
    out.replace_range(len - 1..len, &((last as u8 - 1) as char).to_string());
    Some(out)
}

/// 십진 문자열의 마지막 숫자를 1 올린다. 9에서 0으로 바뀌면 왼쪽 자리로 올림을
/// 전파해 연속된 9를 처리하고, 올림이 가장 왼쪽을 넘으면 '1'을 앞에 붙인다.
/// 부호·소수점처럼 숫자가 아닌 문자는 건너뛴다. 빈 문자열은 그대로 돌려준다.
fn increment_last(s: &str) -> String {
    if s.is_empty() { return String::new(); }
    let mut bytes: Vec<u8> = s.bytes().collect();
    let mut i = bytes.len();
    while i > 0 && !bytes[i - 1].is_ascii_digit() { i -= 1; }
    if i == 0 { return s.to_string(); }
    i -= 1;
    if bytes[i] != b'9' {
        bytes[i] += 1;
        return String::from_utf8(bytes).unwrap_or_else(|_| s.to_string());
    }
    bytes[i] = b'0';
    let mut j = i;
    while j > 0 {
        j -= 1;
        if bytes[j].is_ascii_digit() {
            if bytes[j] == b'9' { bytes[j] = b'0'; }
            else { bytes[j] += 1; return String::from_utf8(bytes).unwrap_or_else(|_| s.to_string()); }
        }
    }
    let mut out = Vec::with_capacity(bytes.len() + 1);
    out.push(b'1');
    out.extend_from_slice(&bytes);
    String::from_utf8(out).unwrap_or_else(|_| s.to_string())
}

/// double의 정확한 십진 전개를 구한다(이진수이므로 유한).
/// m * 2^e를 자리열로: e<0이면 5^(-e)배, e>=0이면 2^e배. i128 곱은 오버플로가
/// 나므로 십진 자리열을 직접 곱한다.
pub(crate) fn exact_decimal(v: f64) -> String {
    let bits = v.to_bits();
    let sign = bits >> 63;
    let exp = ((bits >> 52) & 0x7ff) as i64;
    let mant = bits & 0xfffffffffffff;
    let (m, e): (i128, i64) = if exp == 0 {
        (mant as i128, -1074)
    } else {
        ((mant as i128) | (1i128 << 52), exp - 1075)
    };
    let mut s = m.to_string();
    let (mult, times): (u32, usize) = if e < 0 { (5, (-e) as usize) } else { (2, e as usize) };
    for _ in 0..times { s = mul_small_str(&s, mult); }
    let mut out = String::new();
    if sign == 1 { out.push('-'); }
    if e < 0 {
        // 소수점을 -e칸 왼쪽에 놓는다.
        let int_len = s.len() as i64 - (-e);
        if int_len <= 0 {
            out.push('0');
            out.push('.');
            for _ in 0..(-int_len) { out.push('0'); }
            out.push_str(&s);
        } else if int_len >= s.len() as i64 {
            out.push_str(&s);
            for _ in 0..(int_len - s.len() as i64) { out.push('0'); }
        } else {
            let split = int_len as usize;
            out.push_str(&s[..split]);
            out.push('.');
            out.push_str(&s[split..]);
        }
    } else {
        out.push_str(&s);
    }
    out
}

/// 십진 자리열에 작은 정수 k를 곱한다.
fn mul_small_str(s: &str, k: u32) -> String {
    let mut digits: Vec<u8> = s.bytes().rev().map(|b| b - b'0').collect();
    let mut carry = 0u32;
    for d in digits.iter_mut() {
        let v = (*d as u32) * k + carry;
        *d = (v % 10) as u8;
        carry = v / 10;
    }
    while carry > 0 {
        digits.push((carry % 10) as u8);
        carry /= 10;
    }
    digits.iter().rev().map(|d| (d + b'0') as char).collect()
}

/// 자바 Getval.main: 표본 파일과 격자 파일들의 값을 한 행씩 출력한다.
/// 반환 행: 헤더와 표본 행(종, 경도, 위도, 레이어별 값, 결측은 -9999).
pub fn getval_lines(
    sample_file: &str,
    grid_files: &[String],
) -> std::io::Result<Vec<String>> {
    let layer_names: Vec<String> = grid_files.iter().map(|f| {
        // 자바 Layer(File)은 파일 이름만 써서 확장자를 뗀다.
        let name = std::path::Path::new(f)
            .file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| f.clone());
        params::utils::file_to_layer(&name)
    }).collect();
    let ext = extract(grid_files, 0, sample_file, &layer_names, None, true, 0)?;
    let mut out = Vec::new();
    // 헤더: 표본 파일의 헤더 줄에 레이어 이름을 덧붙인다.
    let mut header = String::new();
    if let Ok(csv) = crate::csv::Csv::open(sample_file) {
        header = csv.headers.join(",");
    }
    for name in &layer_names {
        header.push_str(",");
        header.push_str(name);
    }
    out.push(header);
    for s in &ext.samples {
        let mut line = format!("{},{},{}", s.name, s.lon, s.lat);
        for j in 0..layer_names.len() {
            let v = s.vals[j];
            line.push_str(&format!(",{}", if v.is_nan() || v == NODATA { "-9999".to_string() } else { java_double(v) }));
        }
        out.push(line);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tie_even_last_digit() {
        // 짝수 끝자리 동률: 자바는 아래(짝수) 후보를 고른다.
        assert_eq!(java_double(858.25787353515625), "858.2578735351562");
        assert_eq!(java_double(0.00100040435791015625), "0.0010004043579101562");
    }

    #[test]
    fn tie_odd_last_digit() {
        // 홀수 끝자리 동률: 자바는 위(짝수) 후보를 고른다.
        assert_eq!(java_double(0.00100231170654296875), "0.0010023117065429688");
    }

    #[test]
    fn tie_negative() {
        assert_eq!(java_double(-858.25787353515625), "-858.2578735351562");
        assert_eq!(java_double(-0.00100231170654296875), "-0.0010023117065429688");
        assert_eq!(java_double(-0.00100040435791015625), "-0.0010004043579101562");
    }

    #[test]
    fn increment_last_cases() {
        assert_eq!(increment_last("123"), "124");
        assert_eq!(increment_last("129"), "130");
        assert_eq!(increment_last("19"), "20");
        assert_eq!(increment_last("999"), "1000");
        assert_eq!(increment_last("0.99"), "1.00");
        assert_eq!(increment_last(""), "");
    }

    #[test]
    fn exact_decimal_no_i128_overflow() {
        // e=-43으로 i128을 초과하지만 문자열 곱셈으로 오버플로가 없다.
        let e = exact_decimal(858.25787353515625);
        assert!(e.starts_with("858.25787353515625"));
        assert_eq!(e.len(), 4 + 43);
    }

    #[test]
    fn exact_decimal_large_integer() {
        assert_eq!(exact_decimal(1267650600228229401496703205376.0),
                   "1267650600228229401496703205376");
    }

    #[test]
    fn exact_decimal_small() {
        let e = exact_decimal(0.5);
        assert!(e.starts_with("0.5"));
        assert_eq!(e.len(), 2 + 53);
    }

    #[test]
    fn negative_zero_double() {
        assert_eq!(java_double(-0.0), "-0.0");
        assert_eq!(java_double(0.0), "0.0");
    }
}