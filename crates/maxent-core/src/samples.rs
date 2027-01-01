//! 원본 density.Sample에 대응하는 표본 점.

use std::collections::HashMap;

#[derive(Clone)]
pub struct Sample {
    pub point: usize,
    pub lon: f64,
    pub lat: f64,
    pub vals: HashMap<String, f64>,
}

impl Sample {
    pub fn has(&self, name: &str) -> bool {
        self.vals.get(name).map(|v| !v.is_nan()).unwrap_or(false)
    }
}

/// CSV 헤더에서 종 이름 목록을 첫 등장 순서로 모은다(자바 FileSelect.getNames 대응).
/// 파싱은 자바 density.Csv 토크나이저를 쓴다.
pub fn species_names(path: &str) -> Vec<String> {
    let mut csv = match crate::csv::Csv::open(path) { Ok(c) => c, Err(_) => return vec![] };
    let head = csv.headers.clone();
    let si = head.iter().position(|h| h.eq_ignore_ascii_case("species")).unwrap_or(0);
    let mut out: Vec<String> = vec![];
    while let Some(f) = csv.get_record() {
        if f.len() <= si { continue; }
        let name = f[si].trim().trim_matches('"').to_string();
        if !out.contains(&name) { out.push(name); }
    }
    out
}

/// SWD CSV에서 환경 레이어 이름 목록을 구한다(자바 SampleSet2.featureNames 대응).
pub fn feature_names(path: &str) -> Vec<String> {
    let csv = match crate::csv::Csv::open(path) { Ok(c) => c, Err(_) => return vec![] };
    let head = csv.headers.clone();
    let mut out = vec![];
    for h in &head {
        if h.eq_ignore_ascii_case("species") || h.eq_ignore_ascii_case("LON") || h.eq_ignore_ascii_case("LAT") { continue; }
        out.push(h.clone());
    }
    out
}

/// 자바 SampleSet2의 위도 열 경고: 위도 열이 경도 열보다 앞에 있으면
/// "interpreting {열이름} column of sample file as latitude" 경고를 낸다.
pub fn lat_column_warning(path: &str) -> Option<String> {
    let csv = crate::csv::Csv::open(path).ok()?;
    let head = csv.headers.clone();
    let li = head.iter().position(|h| h.eq_ignore_ascii_case("LON")).unwrap_or(0);
    let la = head.iter().position(|h| h.eq_ignore_ascii_case("LAT")).unwrap_or(1);
    if la < li {
        let c2 = head.get(la)?.clone();
        Some(format!("interpreting {} column of sample file as latitude", c2))
    } else {
        None
    }
}

/// CSV에서 출현 점(LON/LAT 열)을 읽는다. 파싱은 자바 density.Csv 토크나이저.
pub fn read_points(path: &str) -> Vec<(f64, f64)> {
    let mut csv = match crate::csv::Csv::open(path) { Ok(c) => c, Err(_) => return vec![] };
    let head = csv.headers.clone();
    let li = head.iter().position(|h| h.eq_ignore_ascii_case("LON")).unwrap_or(0);
    let la = head.iter().position(|h| h.eq_ignore_ascii_case("LAT")).unwrap_or(1);
    let mut out = vec![];
    while let Some(f) = csv.get_record() {
        if f.len() <= li.max(la) { continue; }
        if let (Ok(x), Ok(y)) = (f[li].trim().parse(), f[la].trim().parse()) {
            out.push((x, y));
        }
    }
    out
}