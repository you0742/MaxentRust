//! 원본 density.tools.ToBRTFormat·LimitingFactor·Eval·Utils의 포팅.
//!
//! BRT 형식 변환(학습·예측·인덱스 격자), 라임다스 파일 읽기와 한계 변수 격자,
//! 평가 파일 모음과 결과 지표 계산을 담는다.

use crate::extractor::{self, Extracted};
use crate::fdlibm::JavaFloat;
use crate::grid::{Grid, GridType};
use crate::grid::LazyGrid;
use crate::params;
use std::fs;
use std::path::Path;

// ---------------------------------------------------------------------------
// 자바 NumberFormat:NumberFormat.getNumberInstance(Locale.US), 그룹 사용 안 함.
// ---------------------------------------------------------------------------

/// 자바 NumberFormat(그룹 없음, 소수 최대 places 자리)의 출력. 자바는 값을
/// FloatingDecimal의 최단 왕복 자리열로 만든 뒤 DigitList의 HALF_EVEN 규칙으로
/// 반올림한다. 자리열이 정확 이진값과 다르면(올림됐거나 잘림) 동률 판정이
/// 이진값 반올림과 달라지므로, 자바 플래그(올림 여부·정확 변환 여부)를 그대로
/// 쓴다. 음의 영은 "-0"으로 보존한다.
pub fn format_java_decimal(v: f64, places: usize) -> String {
    if v.is_nan() {
        return "NaN".to_string();
    }
    if v.is_infinite() {
        return if v > 0.0 { "Infinity".to_string() } else { "-Infinity".to_string() };
    }
    // 자바 format(double)의 부호 판정: -0.0도 음수로 본다.
    let neg = v.is_sign_negative();
    let a = v.abs();
    if a == 0.0 {
        return if neg { "-0".to_string() } else { "0".to_string() };
    }
    // 최단 왕복 십진 자리열: 러스트 Display와 같은 자리열을 쓰되, 동률에서
    // 자바 FloatingDecimal은 짝수 끝자리를 고르므로 차이를 보정한다.
    let short = java_shortest(a);
    let (digits, dec_exp) = split_shortest(&short);
    // 자바 getChars: -3 < decExponent < 8이면 고정, 그 외에는 지수 표기이고
    // 유효 자리가 하나면 "D.0"으로 채워 자릿수에 '0'이 하나 더 들어간다.
    // 이 채워진 0이 동률 판정을 바꾼다(0.0005는 0이 된다).
    let mut dl: Vec<u8> = digits;
    if (dec_exp <= -3 || dec_exp >= 8) && dl.len() == 1 {
        dl.push(b'0');
    }
    // DigitList 플래그: 최단 자리열과 정확 이진값의 대소 관계.
    let exact = crate::extractor::exact_decimal(a);
    let ord = dec_cmp(&short, &exact);
    let all_exact = ord == std::cmp::Ordering::Equal;
    let rounded_up = ord == std::cmp::Ordering::Greater;
    // DigitList.set의 고정 소수점 분기.
    let mut decimal_at = dec_exp as i32;
    if -decimal_at > places as i32 {
        return if neg { "-0".to_string() } else { "0".to_string() };
    }
    if -decimal_at == places as i32 {
        // 경계 동률: 첫 자리만 남긴 상태에서 올림 여부를 정한다.
        if digitlist_round_up(&dl, 0, rounded_up, all_exact) {
            dl = vec![b'1'];
            decimal_at += 1;
        } else {
            return if neg { "-0".to_string() } else { "0".to_string() };
        }
    } else {
        // DigitList.round: 정수부 dec_exp 자리 + 소수부 places 자리로 자른다.
        let keep = places as i32 + decimal_at;
        if (keep as usize) < dl.len() {
            if digitlist_round_up(&dl, keep as usize, rounded_up, all_exact) {
                if carry_add(&mut dl, keep as usize) {
                    decimal_at += 1;
                }
            }
            dl.truncate(keep as usize);
            while dl.len() > 1 && *dl.last().unwrap() == b'0' {
                dl.pop();
            }
        }
    }
    render_decimal(&dl, decimal_at, places, neg)
}

/// 자바 NumberFormat("0.###")과 같은 출력: 소수부 최대 3자리.
pub fn format_brt(v: f64) -> String {
    format_java_decimal(v, 3)
}

/// 자바 NumberFormat.getNumberInstance()에 minimumFractionDigits만 지정한 출력.
/// 자바는 소수부를 places 자리로 반올림(HALF_EVEN)하고 places 자리로 채우며,
/// 정수부에 3자리 그룹 쉼표를 넣는다. 학습 로그의 시간·손실(6자리)과 특성
/// 설명(4자리)이 이 형식이다. format_java_decimal은 소수부 트레일링 0을
/// 자르므로 places 자리로 패딩하고 그룹을 넣는다.
pub fn format_java_nf(v: f64, places: usize) -> String {
    let s = format_java_decimal(v, places);
    let (sign, rest) = match s.strip_prefix('-') {
        Some(r) => ("-", r),
        None => ("", s.as_str()),
    };
    let (int_part, frac_part) = match rest.find('.') {
        Some(i) => (&rest[..i], &rest[i + 1..]),
        None => (rest, ""),
    };
    // 정수부 3자리 그룹.
    let mut grouped = String::new();
    let n = int_part.len();
    for (k, ch) in int_part.chars().enumerate() {
        if k > 0 && (n - k) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    // 소수부를 places 자리로 패딩.
    let mut frac = frac_part.to_string();
    while frac.len() < places {
        frac.push('0');
    }
    let mut out = String::from(sign);
    out.push_str(&grouped);
    if places > 0 {
        out.push('.');
        out.push_str(&frac);
    }
    out
}

/// 자바 Double.toString과 같은 표기: 최단 왕복 자리열을 자바의 고정/지수
/// 규칙으로 찍는다. -3 < decExponent < 8이면 고정 소수점, 그 외에는 지수이고
/// 유효 자리가 하나면 소수부에 0을 채운다("5.0E-4"). 정수 값도 ".0"을 붙인다
/// ("100.0"). GRD 헤더의.double 필드처럼 자바가 double로 이어 붙이는 곳에 쓴다.
pub fn java_double_string(v: f64) -> String {
    if v.is_nan() {
        return "NaN".to_string();
    }
    if v.is_infinite() {
        return if v > 0.0 { "Infinity".to_string() } else { "-Infinity".to_string() };
    }
    let neg = v.is_sign_negative();
    let a = v.abs();
    if a == 0.0 {
        return if neg { "-0.0".to_string() } else { "0.0".to_string() };
    }
    let short = java_shortest(a);
    let (digits, dec_exp) = split_shortest(&short);
    let mut out = String::new();
    if neg {
        out.push('-');
    }
    if dec_exp > -3 && dec_exp < 8 {
        out.push_str(&render_fixed_all(&digits, dec_exp));
    } else {
        out.push(digits[0] as char);
        out.push('.');
        if digits.len() > 1 {
            out.push_str(std::str::from_utf8(&digits[1..]).unwrap_or(""));
        } else {
            out.push('0');
        }
        out.push('E');
        if dec_exp <= 0 {
            out.push('-');
        }
        out.push_str(&(dec_exp - 1).abs().to_string());
    }
    out
}

/// 최단 자리열을 자바 고정 소수점 표기로 펼친다. 정수 값이면 소수부에 "0"을
/// 붙이고("100.0"), 값이 1 미만이면 "0."과 선행 0을 붙인다("0.0025").
fn render_fixed_all(digits: &[u8], dec_exp: i32) -> String {
    let mut out = String::new();
    if dec_exp <= 0 {
        out.push('0');
        out.push('.');
        if dec_exp < 0 {
            for _ in 0..(-dec_exp) {
                out.push('0');
            }
        }
        out.push_str(std::str::from_utf8(digits).unwrap_or(""));
    } else {
        let d = dec_exp as usize;
        for i in 0..d {
            out.push(if i < digits.len() { digits[i] as char } else { '0' });
        }
        out.push('.');
        if digits.len() > d {
            out.push_str(std::str::from_utf8(&digits[d..]).unwrap_or(""));
        } else {
            out.push('0');
        }
    }
    out
}

/// 자바 FloatingDecimal의 최단 십진 자리열. 러스트 Display는 최단 표기의
/// 두 후보가 정확히 같은 거리일 때 위쪽(끝자리 홀수)을 고르지만 자바는
/// HALF_EVEN으로 짝수 끝자리를 고른다(예: -225.600006103515625).
/// 홀수 끝자리일 때만 정확값이 아래 이웃과의 중점인지 확인해 내림 값으로 바꾼다.
fn java_shortest(a: f64) -> String {
    let s = format!("{}", a);
    let (digits, dec_exp) = split_shortest(&s);
    if digits.last().map(|d| (d - b'0') % 2 == 1).unwrap_or(false) {
        let mut mid_digits = digits.clone();
        *mid_digits.last_mut().unwrap() -= 1;
        mid_digits.push(b'5');
        let mid = shortest_fixed(&mid_digits, dec_exp);
        let exact = crate::extractor::exact_decimal(a);
        if dec_cmp(&exact, &mid) == std::cmp::Ordering::Equal {
            let mut corr = digits.clone();
            *corr.last_mut().unwrap() -= 1;
            return shortest_fixed(&corr, dec_exp);
        }
    }
    s
}

/// 자릿수 배열을 고정 소수점 문자열로(불필요한 .0 없이) 쓴다.
fn shortest_fixed(digits: &[u8], dec_exp: i32) -> String {
    let mut out = String::new();
    if dec_exp <= 0 {
        out.push_str("0.");
        for _ in 0..(-dec_exp) { out.push('0'); }
        out.push_str(std::str::from_utf8(digits).unwrap_or(""));
    } else {
        let d = dec_exp as usize;
        for i in 0..d {
            out.push(if i < digits.len() { digits[i] as char } else { '0' });
        }
        if digits.len() > d {
            out.push('.');
            out.push_str(std::str::from_utf8(&digits[d..]).unwrap_or(""));
        }
    }
    out
}

/// 러스트의 고정 표기 최단 자리열을 (유효 자리, decExponent)로 나눈다.
/// decExponent는 자바 FloatingDecimal의 것과 같은 값: 정수부 자리 수, 값이
/// 1 미만이면 소수부 선행 0 개수의 음수.
fn split_shortest(s: &str) -> (Vec<u8>, i32) {
    let (int_part, frac_part) = match s.find('.') {
        Some(i) => (&s[..i], &s[i + 1..]),
        None => (s, ""),
    };
    let all: Vec<u8> = int_part.bytes().chain(frac_part.bytes()).collect();
    let first = all.iter().position(|&b| b != b'0').unwrap_or(all.len());
    let digits = all[first..].to_vec();
    let dec_exp = if int_part.bytes().any(|b| b != b'0') {
        int_part.len() as i32
    } else {
        let z = frac_part.bytes().position(|b| b != b'0').unwrap_or(frac_part.len());
        -(z as i32)
    };
    (digits, dec_exp)
}

/// 비음수 고정 소수점 십진 문자열 두 개의 정확 대소.
fn dec_cmp(x: &str, y: &str) -> std::cmp::Ordering {
    let (xi, xf) = match x.find('.') {
        Some(i) => (&x[..i], &x[i + 1..]),
        None => (x, ""),
    };
    let (yi, yf) = match y.find('.') {
        Some(i) => (&y[..i], &y[i + 1..]),
        None => (y, ""),
    };
    let xs = xi.trim_start_matches('0');
    let ys = yi.trim_start_matches('0');
    let ord = xs.len().cmp(&ys.len()).then_with(|| xs.cmp(ys));
    if ord != std::cmp::Ordering::Equal {
        return ord;
    }
    let n = xf.len().max(yf.len());
    let xp = format!("{}{}", xf, "0".repeat(n - xf.len()));
    let yp = format!("{}{}", yf, "0".repeat(n - yf.len()));
    xp.cmp(&yp)
}

/// 자바 DigitList.shouldRoundUp의 HALF_EVEN 분기. keep는 남길 자릿수,
/// already_rounded는 FloatingDecimal이 올림했는지, all_decimal_digits는
/// 자리열이 정확 이진값인지.
fn digitlist_round_up(digits: &[u8], keep: usize, already_rounded: bool, all_decimal_digits: bool) -> bool {
    if keep >= digits.len() {
        return false;
    }
    let d = digits[keep];
    if d > b'5' {
        return true;
    }
    if d == b'5' {
        if keep == digits.len() - 1 {
            if already_rounded {
                return false;
            }
            if !all_decimal_digits {
                return true;
            }
            return keep > 0 && (digits[keep - 1] - b'0') % 2 != 0;
        }
        return digits[keep + 1..].iter().any(|&x| x != b'0');
    }
    false
}

/// 자바 DigitList.round의 올림: keep 직전 자리부터 캐리를 MSD로 옮긴다.
/// 전체가 9면 1로 바꾸고 지수를 올린다(반환값이 참이면 호출자가 지수를 올림).
fn carry_add(dl: &mut Vec<u8>, keep: usize) -> bool {
    let mut i = keep;
    loop {
        if i == 0 {
            dl[0] = b'1';
            dl.truncate(1);
            return true;
        }
        i -= 1;
        dl[i] += 1;
        if dl[i] <= b'9' {
            return false;
        }
        dl[i] = b'0';
    }
}

/// 자바 subformat의 고정 소수점 출력: 정수부, 소수부 순서로 찍고 유효 자리가
/// 다 떨어지면 소수부를 생략한다.
fn render_decimal(digits: &[u8], decimal_at: i32, places: usize, neg: bool) -> String {
    let mut out = String::new();
    if neg {
        out.push('-');
    }
    if decimal_at > 0 {
        for i in 0..decimal_at as usize {
            out.push(if i < digits.len() { digits[i] as char } else { '0' });
        }
    } else {
        out.push('0');
    }
    let mut idx = (decimal_at.max(0) as usize).min(digits.len());
    let mut frac = String::new();
    for i in 0..places {
        if idx >= digits.len() {
            break;
        }
        if (-1 - i as i32) > (decimal_at - 1) {
            frac.push('0');
        } else {
            frac.push(digits[idx] as char);
            idx += 1;
        }
    }
    if !frac.is_empty() {
        out.push('.');
        out.push_str(&frac);
    }
    out
}

// ---------------------------------------------------------------------------
// 확장자별 격자 쓰기: 자바 GridWriter가 확장자로 고르는 분기.
// ---------------------------------------------------------------------------

/// 자바 GridWriter: 확장자에 따라 .asc/.mxe/.grd/.bil로 쓴다.
pub fn write_grid_by_ext(g: &Grid, path: &str) -> std::io::Result<()> {
    let lower = path.to_lowercase();
    if lower.ends_with(".mxe") {
        g.write_mxe(path)
    } else if lower.ends_with(".grd") || lower.ends_with(".bil") {
        g.write_grd(path)
    } else {
        g.write_asc(path, g.nodata)
    }
}

// ---------------------------------------------------------------------------
// ToBRTFormat
// ---------------------------------------------------------------------------

/// 자바 ToBRTFormat.writeForTraining: 종 행과 배경 행을 가중치와 함께 쓴다.
fn write_for_training(prefix: &str, ext: &Extracted, species: Option<&str>, nsamples: usize)
    -> std::io::Result<()> {
    println!("Writing training data");
    let ss = &ext.samples;
    let ns = ss.len();
    let background_weight = ns as f64 / (ns as f64 + nsamples as f64);
    let species_weight = nsamples as f64 / (ns as f64 + nsamples as f64);
    let mut out = String::new();
    let head = species.unwrap_or("species");
    out.push_str(&format!("{},weight", head));
    for name in &ext.layer_names {
        out.push_str(&format!(",{}", name));
    }
    out.push('\n');
    for s in ss {
        out.push_str(&format!("1,{}", crate::extractor::java_double(species_weight)));
        for j in 0..ext.layer_names.len() {
            out.push_str(&format!(",{}", crate::extractor::java_double(s.vals[j])));
        }
        out.push('\n');
    }
    for i in 0..ext.bg.len() {
        out.push_str(&format!("0,{}", crate::extractor::java_double(background_weight)));
        for j in 0..ext.layer_names.len() {
            out.push_str(&format!(",{}", crate::extractor::java_double(ext.bg_vals[j][i])));
        }
        out.push('\n');
    }
    crate::textio::write_crlf(format!("{}_train.csv", prefix), &out)
}

/// 자바 ToBRTFormat.writeForPrediction: 모든 레이어에 값이 있는 셀을 행으로 쓰고
/// 인덱스 격자(값 1, 결측 마스킹)를 .mxe로 쓴다.
fn write_for_prediction(prefix: &str, file_names: &[String]) -> std::io::Result<()> {
    println!("Writing data for prediction");
    let mut grids: Vec<LazyGrid> = Vec::with_capacity(file_names.len());
    for f in file_names {
        grids.push(LazyGrid::new(f)?);
    }
    let rows = grids[0].rows;
    let cols = grids[0].cols;
    let mut out = String::new();
    for (i, g) in grids.iter().enumerate() {
        out.push_str(&format!("{}{}", if i == 0 { "" } else { "," }, g.name));
    }
    out.push('\n');
    let mut mask: Vec<bool> = vec![false; rows * cols];
    for r in 0..rows {
        for c in 0..cols {
            let mut ok = true;
            let mut vals: Vec<f64> = Vec::with_capacity(grids.len());
            for g in grids.iter_mut() {
                let v = g.eval(r, c)?;
                if v == g.nodata { ok = false; }
                vals.push(v);
            }
            if !ok { continue; }
            for (i, v) in vals.iter().enumerate() {
                out.push_str(&format!("{}{}", if i == 0 { "" } else { "," }, format_brt(*v)));
            }
            out.push('\n');
            mask[r * cols + c] = true;
        }
    }
    crate::textio::write_crlf(format!("{}_pred.csv", prefix), &out)?;
    // 인덱스 격자: 자바는 eval이 1인 익명 격자를 GridWriter로 쓴다.
    let mut idx = Grid::new(grids[0].xmin, grids[0].ymin, grids[0].cell, cols, rows);
    idx.grid_type = GridType::Float;
    for k in 0..rows * cols {
        idx.values[k] = if mask[k] { 1.0 } else { f64::NAN };
    }
    idx.name = "tmp".to_string();
    write_grid_by_ext(&idx, &format!("{}_index.mxe", prefix))
}

/// 자바 ToBRTFormat.go: 표본 파일과 격자 디렉터리로 BRT 형식 세 파일을 쓴다.
pub fn to_brt(sample_file: &str, grid_dir: &str, species: Option<&str>,
    nsamples: usize, prefix: &str) -> std::io::Result<()> {
    let file_names = params::utils::grid_file_names(grid_dir);
    let layer_names: Vec<String> = file_names.iter().map(|f| {
        let name = Path::new(f).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| f.clone());
        params::utils::file_to_layer(&name)
    }).collect();
    // 자바는 시드 0의 전역 생성자를 쓴다.
    let ext = extractor::extract(&file_names, nsamples, sample_file, &layer_names,
        species, false, 0)?;
    write_for_training(prefix, &ext, species, nsamples)?;
    write_for_prediction(prefix, &file_names)
}

// ---------------------------------------------------------------------------
// 라임다스 파일과 Project의 Pfeature 평가
// ---------------------------------------------------------------------------

/// 자바 Project.Pfeature의 종류. 이름은 레이어(변수) 이름이다.
#[derive(Clone, Debug)]
pub enum PKind {
    Linear(String),
    Square(String),
    Polyhedral(String),
    Product(String, String),
    Binary(String, f64),
    Threshold(String, f64),
    Hinge(String, f64, f64),
    RevHinge(String, f64, f64),
}

/// 라임다스 한 행: 특성 종류, 계수, 스케일(min·max), ScaledGrid 감싸기 여부.
#[derive(Clone, Debug)]
pub struct PFeat {
    pub kind: PKind,
    pub lambda: f64,
    pub min: f64,
    pub max: f64,
    pub wrapped: bool,
}

/// 자바 Project의 라임다스 파싱. 정상화 상수는 따로 돌려준다.
pub struct Lambdas {
    pub feats: Vec<PFeat>,
    pub lp_norm: f64,
    pub density_norm: f64,
    pub entropy: f64,
    pub num_background: i64,
    /// 자바 clampedGridMap: 선형 특성 이름별 클램프 범위(min, max).
    /// 곱·제곱·다면 특성의 기저_grid가 이 범위로 잘린다(doClamp 기본 TRUE).
    pub clamp_ranges: std::collections::HashMap<String, (f64, f64)>,
}

pub fn parse_lambdas(text: &str) -> Lambdas {
    let mut feats: Vec<PFeat> = Vec::new();
    let mut lp_norm = 0.0f64;
    let mut density_norm = 1.0f64;
    let mut entropy = -1.0f64;
    let mut num_background = 0i64;
    let mut clamp_ranges: std::collections::HashMap<String, (f64, f64)> =
        std::collections::HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() { continue; }
        // 자바 StringTokenizer(line, ","): 쉼표로 자른다.
        let parts: Vec<&str> = line.split(',').collect();
        let descr = parts[0].trim();
        let lambda: f64 = parts[1].trim().parse().unwrap_or(0.0);
        let mut min = 0.0f64;
        let mut max = 1.0f64;
        if parts.len() > 2 {
            min = parts[2].trim().parse().unwrap_or(0.0);
            max = parts[3].trim().parse().unwrap_or(1.0);
        }
        if descr == "linearPredictorNormalizer" { lp_norm = lambda; continue; }
        if descr == "densityNormalizer" { density_norm = lambda; continue; }
        if descr == "numBackgroundPoints" { num_background = lambda as i64; continue; }
        if descr == "entropy" { entropy = lambda; continue; }
        let kind = if let Some(i) = descr.find('*') {
            PKind::Product(descr[..i].to_string(), descr[i + 1..].to_string())
        } else if let Some(i) = descr.find("^2") {
            PKind::Square(descr[..i].to_string())
        } else if let Some(i) = descr.find("^p") {
            PKind::Polyhedral(descr[..i].to_string())
        } else if let Some(i) = descr.find('=') {
            // 이진: (이름=값)
            let f0 = descr[1..i].to_string();
            let val = descr[i + 1..descr.len() - 1].parse().unwrap_or(0.0);
            PKind::Binary(f0, val)
        } else if let Some(i) = descr.find('<') {
            // 임계: <값(이름)
            let f0 = descr[i + 1..descr.len() - 1].to_string();
            let val = descr[1..i].parse().unwrap_or(0.0);
            PKind::Threshold(f0, val)
        } else if let Some(i) = descr.find('\'') {
            // 힌지: '값(이름) — ScaledGrid로 감싸지 않는다.
            let f0 = descr[i + 1..].to_string();
            feats.push(PFeat { kind: PKind::Hinge(f0, min, max), lambda, min, max, wrapped: false });
            continue;
        } else if let Some(i) = descr.find('`') {
            // 역힌지: `값(이름) — ScaledGrid로 감싸지 않는다.
            let f0 = descr[i + 1..].to_string();
            feats.push(PFeat { kind: PKind::RevHinge(f0, -max, -min), lambda, min, max, wrapped: false });
            continue;
        } else {
            // 선형: 자바 clampedGridMap에 범위를 등록한다(곱·제곱·다면 기저 클램프용).
            clamp_ranges.insert(descr.to_string(), (min, max));
            PKind::Linear(descr.to_string())
        };
        feats.push(PFeat { kind, lambda, min, max, wrapped: true });
    }
    Lambdas { feats, lp_norm, density_norm, entropy, num_background, clamp_ranges }
}

impl Lambdas {
    /// 자바 Project의 plainsum+pred: 값 지도에서 예측을 계산한다.
    /// 기본 출력 형식은 cloglog(자바 params의 기본값).
    pub fn pred(&self, vals: &std::collections::HashMap<String, f64>) -> f64 {
        let mut sum = 0.0;
        for f in &self.feats {
            if f.lambda == 0.0 { continue; }
            sum += f.lambda * self.feval(f, vals);
        }
        let mut pred = (sum - self.lp_norm).jexp() / self.density_norm;
        if pred > 1.0 { pred = 1.0; }
        if self.entropy != -1.0 {
            pred = 1.0 - (-(pred * self.entropy.jexp())).jexp();
        }
        pred
    }

    /// 자바 Project의 특성 평가(doClamp 기본 TRUE): 곱·제곱·다면의 기저는 선형
    /// 특성 범위로 잘리고(ClampedGrid), 스케일된 특성(ScaledGrid)은 [0,1]로,
    /// 힌지는 원값이 max를 넘으면 1로 잘린다. 선형·이진·임계·힌지의 기저는 원값.
    pub fn feval(&self, f: &PFeat, vals: &std::collections::HashMap<String, f64>) -> f64 {
        let get = |n: &str| -> f64 { *vals.get(n).unwrap_or(&f64::NAN) };
        let clamped = |n: &str| -> f64 {
            let v = get(n);
            match self.clamp_ranges.get(n) {
                Some(&(lo, hi)) => v.clamp(lo, hi),
                None => v,
            }
        };
        let e = match &f.kind {
            PKind::Linear(n) => get(n),
            PKind::Square(n) => { let v = clamped(n); v * v }
            PKind::Polyhedral(n) => { let v = clamped(n); (v - v * v) / 4.0 }
            PKind::Product(a, b) => clamped(a) * clamped(b),
            PKind::Binary(n, val) => if get(n) == *val { 1.0 } else { 0.0 },
            PKind::Threshold(n, val) => if get(n) >= *val { 1.0 } else { 0.0 },
            PKind::Hinge(n, min, max) => {
                let x = get(n);
                if x <= *min { 0.0 } else if x > *max { 1.0 } else { (x - min) / (max - min) }
            }
            PKind::RevHinge(n, min, max) => {
                // 역힌지: 기저 값을 부호 뒤집어 힌지로 평가한다.
                let x = -get(n);
                if x <= *min { 0.0 } else if x > *max { 1.0 } else { (x - min) / (max - min) }
            }
        };
        if f.wrapped {
            ((e - f.min) / (f.max - f.min)).clamp(0.0, 1.0)
        } else {
            e
        }
    }

    /// 특성에서 참조하는 레이어 이름(중복 없음, 첫 등장 순서).
    pub fn used_names(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for f in &self.feats {
            let names: Vec<&str> = match &f.kind {
                PKind::Linear(n) => vec![n.as_str()],
                PKind::Square(n) | PKind::Polyhedral(n) | PKind::Binary(n, _)
                | PKind::Threshold(n, _) | PKind::Hinge(n, _, _) | PKind::RevHinge(n, _, _) => {
                    vec![n.as_str()]
                }
                PKind::Product(a, b) => vec![a.as_str(), b.as_str()],
            };
            for n in names {
                if !out.iter().any(|x| x == n) { out.push(n.to_string()); }
            }
        }
        out
    }
}

// ---------------------------------------------------------------------------
// LimitingFactor
// ---------------------------------------------------------------------------

/// 자바 LimitingFactor.go: 라임다스 파일과 투영 디렉터리에서 한계 변수 격자를 쓴다.
/// 반환은 (격자 이름, 레이어 이름) 목록.
pub fn limiting_factor(lambdafile: &str, projdir: &str, outfile: &str) -> std::io::Result<Vec<String>> {
    // 평균 파일: 라임다스 경로의 .lambdas를 떼운 이름 + _sampleAverages.csv.
    let root = if lambdafile.ends_with(".lambdas") {
        &lambdafile[..lambdafile.len() - ".lambdas".len()]
    } else {
        lambdafile
    };
    let mean_text = fs::read_to_string(format!("{}_sampleAverages.csv", root))
        .unwrap_or_default();
    // 첫 열(변수 이름)과 "Sample average" 열로 평균 지도를 만든다.
    let mut mean: std::collections::HashMap<String, f64> = std::collections::HashMap::new();
    {
        let mut csv = crate::csv::Csv::from_str(&format!("{}_sampleAverages.csv", root), &mean_text);
        let avg_idx = csv.headers.iter().position(|h| h == "Sample average");
        while let Some(fields) = csv.get_record() {
            if let Some(i) = avg_idx {
                if let Some(v) = fields.get(i).and_then(|s| s.parse::<f64>().ok()) {
                    mean.insert(fields[0].clone(), v);
                }
            }
        }
    }
    let lam_text = fs::read_to_string(lambdafile)?;
    let lam = parse_lambdas(&lam_text);

    // 투영 디렉터리에서 사용된 레이어만 고른다.
    let all = params::utils::grid_file_names(projdir);
    let used = lam.used_names();
    let mut grid_files: Vec<String> = Vec::new();
    let mut grid_names: Vec<String> = Vec::new();
    for f in &all {
        // 자바 Layer 이름은 파일 이름에서 확장자를 뗀 것이다.
        let base = std::path::Path::new(f).file_name()
            .map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| f.clone());
        let n = params::utils::file_to_layer(&base);
        if used.iter().any(|u| *u == n) {
            grid_files.push(f.clone());
            grid_names.push(n);
        }
    }
    let mut grids: Vec<LazyGrid> = Vec::with_capacity(grid_files.len());
    for f in &grid_files {
        grids.push(LazyGrid::new(f)?);
    }
    let means: Vec<f64> = grid_names.iter().map(|n| *mean.get(n).unwrap_or(&0.0)).collect();

    let rows = grids[0].rows;
    let cols = grids[0].cols;
    let mut result = Grid::new(grids[0].xmin, grids[0].ymin, grids[0].cell, cols, rows);
    result.grid_type = GridType::Float;
    result.nodata = -9999.0;
    result.name = "limiting".to_string();
    let ng = grids.len();
    for r in 0..rows {
        for c in 0..cols {
            let mut has = true;
            let mut vals: std::collections::HashMap<String, f64> = std::collections::HashMap::new();
            for i in 0..ng {
                // 자바 LazyGrid.eval는 float을 반환하고 (double)으로 넓힌다.
                let v = grids[i].eval(r, c)? as f32 as f64;
                if v == grids[i].nodata { has = false; break; }
                vals.insert(grid_names[i].clone(), v);
            }
            if !has {
                result.values[r * cols + c] = f64::NAN;
                continue;
            }
            // 자바는 예측을 float로 좁힌 뒤 차이를 낸다(projgrid.eval의 반환형).
            let v = lam.pred(&vals) as f32 as f64;
            let mut max = -1.0;
            let mut var = -1i32;
            for i in 0..ng {
                let mut mv = vals.clone();
                mv.insert(grid_names[i].clone(), means[i]);
                let diff = lam.pred(&mv) as f32 as f64 - v;
                if diff > max {
                    max = diff;
                    var = i as i32;
                }
            }
            result.values[r * cols + c] = var as f64;
        }
    }
    write_grid_by_ext(&result, outfile)?;
    println!("Index to output grid:");
    for (i, n) in grid_names.iter().enumerate() {
        println!("{} {}", i, n);
    }
    // 자바는DISPLAY로 클래스 색 PNG를 쓴다. 색 표는 자바와 같고,
    // 레이어가 10개를 넘으면 무작위 색을 덧붙인다.
    let png = {
        let stem = if outfile.len() > 4 { &outfile[..outfile.len() - 4] } else { outfile };
        format!("{}.png", stem)
    };
    let mut colors: Vec<(u8, u8, u8)> = vec![
        (230, 159, 0), (86, 180, 233), (0, 158, 115), (240, 228, 66),
        (0, 114, 178), (213, 94, 0), (204, 121, 167), (255, 255, 240),
        (240, 128, 128), (0, 0, 0),
    ];
    let mut rng = crate::random::JRandom::new(
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64).unwrap_or(0));
    while colors.len() < grid_names.len() {
        colors.push((rng.next_int(256) as u8, rng.next_int(256) as u8, rng.next_int(256) as u8));
    }
    let mut rgb = vec![0u8; rows * cols * 3];
    for r in 0..rows {
        for c in 0..cols {
            let v = result.values[r * cols + c];
            // 자바 Display는 결측 셀을 배경색(검정)으로 그린다.
            let (cr, cg, cb) = if v.is_nan() { (0, 0, 0) } else { colors[v as usize] };
            let k = (r * cols + c) * 3;
            rgb[k] = cr; rgb[k + 1] = cg; rgb[k + 2] = cb;
        }
    }
    crate::output::png_write(Path::new(&png), cols, rows, &rgb);
    Ok(grid_names)
}

// ---------------------------------------------------------------------------
// tools.Utils와 tools.Eval
// ---------------------------------------------------------------------------

/// 자바 tools.Utils의 평가·부재 지도. 종 이름 → 값 행렬과 사이트 목록.
#[derive(Default)]
pub struct EvalMaps {
    pub pres_vals: std::collections::HashMap<String, Vec<Vec<f64>>>,
    pub pres_sites: std::collections::HashMap<String, Vec<String>>,
    pub abs_vals: std::collections::HashMap<String, Vec<Vec<f64>>>,
    pub abs_sites: std::collections::HashMap<String, Vec<String>>,
}

/// 자바 tools.Utils.readEvalFile: 평가 파일 하나를 읽어 종별 평가·부재로 나눈다.
fn read_eval_file(file: &str, firstvar: i64, lastvar: i64, firstspecies: i64,
    lastspecies: i64, siteidloc: i64, region: &str, experiment: &str,
    maps: &mut EvalMaps) -> std::io::Result<()> {
    let mut csv = crate::csv::Csv::open(file)?;
    let mut lastvar = lastvar;
    let mut lastspecies = lastspecies;
    if lastspecies == -1 && firstspecies != -1 { lastspecies = csv.headers.len() as i64; }
    if lastvar == -1 && firstvar != -1 { lastvar = csv.headers.len() as i64; }
    let firstvar = firstvar as usize;
    let firstspecies = firstspecies as usize;
    let siteidloc = siteidloc as usize;
    let nspecies = (lastspecies - firstspecies as i64) as usize;
    let dim = (lastvar - firstvar as i64) as usize;
    let mut species_names: Vec<String> = Vec::with_capacity(nspecies);
    for i in 0..nspecies {
        species_names.push(csv.headers[i + firstspecies].to_lowercase());
    }
    let mut pres: Vec<Vec<Vec<f64>>> = vec![Vec::new(); nspecies];
    let mut abs: Vec<Vec<Vec<f64>>> = vec![Vec::new(); nspecies];
    let mut pres_sites: Vec<Vec<String>> = vec![Vec::new(); nspecies];
    let mut abs_sites: Vec<Vec<String>> = vec![Vec::new(); nspecies];
    while let Some(fields) = csv.get_record() {
        if fields.len() < 2 { break; }
        let siteid = fields[siteidloc].clone();
        let mut vals = vec![0.0f64; dim];
        for i in 0..dim {
            vals[i] = fields[firstvar + i].parse().unwrap_or(0.0);
        }
        for i in 0..nspecies {
            let v = fields[i + firstspecies].trim();
            if v == "1" {
                pres[i].push(vals.clone());
                pres_sites[i].push(siteid.trim().to_string());
            } else if v == "0" {
                abs[i].push(vals.clone());
                abs_sites[i].push(siteid.trim().to_string());
            } else {
                println!("Unexpected {} in {}", v, file);
            }
        }
    }
    let _ = region;
    let _ = experiment;
    for i in 0..nspecies {
        maps.pres_vals.insert(species_names[i].clone(), pres[i].clone());
        maps.pres_sites.insert(format!("{}{}", species_names[i], "_sites"), pres_sites[i].clone());
        maps.abs_vals.insert(species_names[i].clone(), abs[i].clone());
        maps.abs_sites.insert(format!("{}{}", species_names[i], "_sites"), abs_sites[i].clone());
    }
    Ok(())
}

/// 자바 tools.Utils.readEvalFiles: 위치 파일의 행마다 평가 파일을 읽는다.
pub fn read_eval_files(file: &str, maps: &mut EvalMaps) {
    let mut csv = match crate::csv::Csv::open(file) { Ok(c) => c, Err(_) => return };
    while let Some(f) = csv.get_record() {
        let f: Vec<String> = f.iter().map(|s| s.trim().to_string()).collect();
        if f.len() < 8 { continue; }
        // 자바는 열 1~5를 정수로 읽고 -1은 "끝까지"를 뜻한다.
        let nums: Vec<i64> = f[1..6].iter().filter_map(|s| s.parse().ok()).collect();
        if nums.len() < 5 { continue; }
        let _ = read_eval_file(&f[0], nums[0], nums[1], nums[2], nums[3], nums[4],
            &f[6], &f[7], maps);
    }
}

/// 자바 Stats.auc: AUC와 함께 최대 카파와 그 임계값을 구한다.
pub fn auc_with_kappa(presence: &[f64], absence: &[f64]) -> (f64, f64, f64) {
    let mut p: Vec<f64> = presence.to_vec();
    let mut a: Vec<f64> = absence.to_vec();
    p.sort_by(|x, y| x.total_cmp(y));
    a.sort_by(|x, y| x.total_cmp(y));
    let kappa = |np: i64, nn: i64, tp: i64, tn: i64| -> f64 {
        let observed = (nn + tp - np) as f64;
        let all = (tn + tp) as f64;
        let expected = (nn + np) as f64 * tn as f64 / all + (all - (nn + np) as f64) * tp as f64 / all;
        (observed - expected) / (all - expected)
    };
    let mut max_kappa = 0.0;
    let mut max_thresh = if a.is_empty() { -1.0 } else { a[0] - 1.0 };
    let mut auc: i64 = 0;
    let (np, na) = (p.len() as i64, a.len() as i64);
    let mut i = 0usize;
    let mut j = 0usize;
    while i < p.len() {
        while j < a.len() && a[j] < p[i] { j += 1; }
        let k = kappa(i as i64, j as i64, np, na);
        let less = j as i64;
        let mut icnt = 1i64;
        let mut jcnt = 0i64;
        while j < a.len() && a[j] == p[i] { jcnt += 1; j += 1; }
        while i + 1 < p.len() && p[i + 1] == p[i] { icnt += 1; i += 1; }
        auc += (2 * less + jcnt) * icnt;
        if k > max_kappa {
            max_kappa = k;
            max_thresh = p[i];
        }
        i += 1;
    }
    let v = auc as f64 / (2.0 * np as f64 * na as f64);
    (v, max_kappa, max_thresh)
}

/// 자바 Stats.correlation.
pub fn correlation(x: &[f64], y: &[f64]) -> f64 {
    let n = x.len();
    if n == 0 { return 0.0; }
    let sum: f64 = x.iter().zip(y).map(|(a, b)| a * b).sum();
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    let var = |v: &[f64]| { let m = mean(v); v.iter().map(|a| (a - m) * (a - m)).sum::<f64>() / v.len() as f64 };
    let sx = var(x).sqrt();
    let sy = var(y).sqrt();
    if sx == 0.0 || sy == 0.0 { return 0.0; }
    (sum / n as f64 - mean(x) * mean(y)) / (sx * sy)
}

/// 자바 tools.Eval.main: 결과 디렉터리의 예측 CSV를 평가 위치 파일과 대조해
/// 지표 행을 출력한다. 반환은 출력한 행 수.
pub fn eval_results(resultsdir: &str, eval_locations: &str, expt: Option<&str>)
    -> std::io::Result<usize> {
    let mut maps = EvalMaps::default();
    read_eval_files(eval_locations, &mut maps);
    let mut csv_files: Vec<String> = Vec::new();
    if let Ok(entries) = fs::read_dir(resultsdir) {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if !name.ends_with(".csv") { continue; }
            if let Some(ex) = expt {
                if !name.contains(ex) { continue; }
            }
            csv_files.push(e.path().to_string_lossy().to_string());
        }
    }
    csv_files.sort();
    println!("region, species, expr, AUC, Correlation, Square error, Prevalence, \
Max Kappa, Threshold for Max Kappa,Logloss,PresenceLoss,AbsenceLoss,Misclassification");
    let mut count = 0;
    for path in &csv_files {
        let name = Path::new(path).file_name().unwrap().to_string_lossy().to_string();
        let base = name[..name.len() - 4].to_string();
        let foo: Vec<&str> = base.split('_').collect();
        if foo.len() < 2 { continue; }
        let region = foo[0];
        let species = foo[foo.len() - 1].to_lowercase();
        let _expr1 = foo[1];
        let expr = if foo.len() == 3 { foo[1].to_string() } else { format!("{}_{}", foo[1], foo[2]) };
        // 예측 파일: 사이트 → 예측 값 문자열.
        let mut pred_map: std::collections::HashMap<String, String> = std::collections::HashMap::new();
        let mut csv = crate::csv::CsvOnePass::open(path);
        while let Some(fields) = csv.get_record() {
            if fields.len() >= 3 {
                pred_map.insert(fields[1].clone(), fields[2].clone());
            }
        }
        let sitename = if expt == Some("error") { "_error_sites" } else { "_sites" };
        let presence_sites: Vec<String> = maps.pres_sites
            .get(&format!("{}{}", species, sitename)).cloned().unwrap_or_default();
        let absence_sites: Vec<String> = maps.abs_sites
            .get(&format!("{}_sites", species)).cloned().unwrap_or_default();
        let get = |site: &str| -> f64 {
            pred_map.get(site)
                .or_else(|| pred_map.get(&site.to_lowercase()))
                .and_then(|s| s.parse().ok())
                .unwrap_or(f64::NAN)
        };
        let pres: Vec<f64> = presence_sites.iter().map(|s| get(s)).collect();
        let abs: Vec<f64> = absence_sites.iter().map(|s| get(s)).collect();
        let (auc, max_kappa, max_thresh) = auc_with_kappa(&pres, &abs);
        let mut truth: Vec<f64> = vec![1.0; pres.len()];
        truth.extend(vec![0.0; abs.len()]);
        let mut pred: Vec<f64> = pres.clone();
        pred.extend(abs.clone());
        let corr = correlation(&pred, &truth);
        let mut se = 0.0;
        for &p in &pres { se += (1.0 - p) * (1.0 - p); }
        for &a in &abs { se += a * a; }
        let total = (pres.len() + abs.len()) as f64;
        let se = if total > 0.0 { se / total } else { 0.0 };
        let prevalence = pres.len() as f64 / total;
        let logloss = |which: usize| -> f64 {
            let mut error = 0.0;
            let mut cnt = 0;
            if which == 0 || which == 2 {
                for &p in &pres {
                    let prob = p.max((-20.0f64).jexp());
                    error += prob.jlog();
                    cnt += 1;
                }
            }
            if which == 1 || which == 2 {
                for &a in &abs {
                    let prob = (1.0 - a).max((-20.0f64).jexp());
                    error += prob.jlog();
                    cnt += 1;
                }
            }
            if cnt == 0 { 0.0 } else { -error / cnt as f64 }
        };
        let mut mis = 0.0;
        for &p in &pres { if p < 0.5 { mis += 1.0; } }
        for &a in &abs { if a >= 0.5 { mis += 1.0; } }
        let mis = if total > 0.0 { mis / total } else { 0.0 };
        println!("{},{},{},{},{},{},{},{},{},{},{},{},{}",
            region, species, expr, auc, corr, se, prevalence,
            max_kappa, max_thresh, logloss(2), logloss(0), logloss(1), mis);
        count += 1;
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_brt_boundaries() {
        // 각 반올림 경계의 직전/정확히/직후. 자바 DecimalFormat과 동일.
        assert_eq!(format_brt(0.00049), "0");
        assert_eq!(format_brt(0.0005), "0");
        assert_eq!(format_brt(0.00051), "0.001");
        assert_eq!(format_brt(1.23449), "1.234");
        assert_eq!(format_brt(1.2345), "1.234");
        assert_eq!(format_brt(1.23451), "1.235");
        assert_eq!(format_brt(-0.00049), "-0");
        assert_eq!(format_brt(-0.0005), "-0");
        assert_eq!(format_brt(-0.00051), "-0.001");
    }

    #[test]
    fn format_brt_ties() {
        // 자바 jjs 실측 동률 케이스. 최단 자리열과 FloatingDecimal 플래그로
        // 정해지므로 정확 이진값 반올림과 달라지는 지점을 그대로 담는다.
        assert_eq!(format_brt(0.0005), "0");
        assert_eq!(format_brt(0.0015), "0.002");
        assert_eq!(format_brt(0.0025), "0.003");
        assert_eq!(format_brt(0.0035), "0.004");
        assert_eq!(format_brt(0.0045), "0.004");
        assert_eq!(format_brt(0.0085), "0.009");
        assert_eq!(format_brt(0.0125), "0.013");
        assert_eq!(format_brt(1.0005), "1");
        assert_eq!(format_brt(0.50005), "0.5");
        assert_eq!(format_brt(12.34565), "12.346");
        assert_eq!(format_brt(0.00015), "0");
        assert_eq!(format_brt(0.00025), "0");
        assert_eq!(format_brt(0.00095), "0.001");
        assert_eq!(format_brt(9.99995), "10");
        assert_eq!(format_brt(0.125), "0.125");
    }

    #[test]
    fn format_brt_negative_zero() {
        assert_eq!(format_brt(-0.0), "-0");
        assert_eq!(format_brt(0.0), "0");
        assert_eq!(format_brt(2.5e-7), "0");
        assert_eq!(format_brt(-2.5e-7), "-0");
    }

    #[test]
    fn java_double_string_표기() {
        // 자바 Double.toString 실측 표기.
        assert_eq!(java_double_string(0.0), "0.0");
        assert_eq!(java_double_string(-0.0), "-0.0");
        assert_eq!(java_double_string(100.0), "100.0");
        assert_eq!(java_double_string(10.0), "10.0");
        assert_eq!(java_double_string(1.0), "1.0");
        assert_eq!(java_double_string(49.5), "49.5");
        assert_eq!(java_double_string(0.5), "0.5");
        assert_eq!(java_double_string(0.0025), "0.0025");
        assert_eq!(java_double_string(0.0005), "5.0E-4");
        assert_eq!(java_double_string(0.0001), "1.0E-4");
        assert_eq!(java_double_string(12345678.0), "1.2345678E7");
        assert_eq!(java_double_string(-9999.0), "-9999.0");
    }
}