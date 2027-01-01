//! 원본 density.Explain·Explainold의 계산: 예측 격자와 예측변수 격자, 라임다스
//! 파일에서 클릭 한 점의 변수별 기여도와 logit을 구한다. GUI 위젯은 두지 않고
//! 순수 계산만 담는다.

use crate::brt::Lambdas;
use crate::fdlibm::JavaFloat;
use crate::csv::Csv;
use crate::grid::Grid;
use std::collections::HashMap;
use std::path::Path;

/// 자바 Explainold의 평균: 예측 격자와 예측변수 격자가 모두 데이터가 있는 셀에서
/// mean[i] = Σ pred·var / Σ pred.
pub fn means_from_pred(pred: &Grid, predictors: &[Grid]) -> Vec<f64> {
    let mut means = vec![0.0; predictors.len()];
    for i in 0..predictors.len() {
        let mut sum = 0.0;
        let mut denom = 0.0;
        for r in 0..pred.rows.min(predictors[i].rows) {
            for c in 0..pred.cols.min(predictors[i].cols) {
                if pred.has_data(r, c) && predictors[i].has_data(r, c) {
                    let p = pred.at(r, c);
                    sum += p * predictors[i].at(r, c);
                    denom += p;
                }
            }
        }
        means[i] = sum / denom;
    }
    means
}

/// 자바 Explain의 표본 평균 파일: 첫 열이 변수 이름이고 "Sample average" 열이
/// 평균, "Categorical" 열이 범주 여부이다.
pub fn sample_averages(path: &str) -> std::io::Result<HashMap<String, (f64, bool)>> {
    let mut csv = Csv::open(path)?;
    let avg_i = csv.field_index("Sample average");
    let cat_i = csv.field_index("Categorical");
    let mut out = HashMap::new();
    while let Some(rec) = csv.get_record() {
        let name = rec[0].clone();
        let avg = rec.get(avg_i).and_then(|s| s.parse().ok()).unwrap_or(f64::NAN);
        let cat = rec.get(cat_i).map(|s| s == "true").unwrap_or(false);
        out.insert(name, (avg, cat));
    }
    Ok(out)
}

/// 자바 Project의 exponent=true 평가: 특성 합에서 선형 예측 정규화 상수를 뺀다.
/// 자바 outGrid.eval은 결과를 float으로 돌려주므로 합도 f32로 반올림한다
/// (이 반올림이 자바 logit·기여도의 마지막 자리 차이를 만든다).
fn raw_lp(lambdas: &Lambdas, map: &HashMap<String, f64>) -> f64 {
    let mut sum = 0.0;
    for f in &lambdas.feats {
        if f.lambda == 0.0 { continue; }
        sum += f.lambda * lambdas.feval(f, map);
    }
    (sum - lambdas.lp_norm) as f32 as f64
}

/// 클릭 한 점의 logit: 모든 변수를 클릭 값으로 둔 상태의 exponent 평가에서
/// logit = (sum - lPN) - log(dN) + entropy.
pub fn logit_at(lambdas: &Lambdas, map: &HashMap<String, f64>) -> f64 {
    raw_lp(lambdas, map) - lambdas.density_norm.jlog() + lambdas.entropy
}

/// 자바 Explain·Explainold의 contribution: 평균을 기본값으로 둔 평가에서 변수
/// i의 값만 v로 바꿀 때의 변화에 상수 항을 변수 수로 나눈 것을 더한다.
/// 상수 항은 (before - log(dN) + entropy) / nvars로 나눈 로그it의 상수 부분이다.
pub fn contribution(lambdas: &Lambdas, names: &[String], means: &[f64], i: usize, v: f64) -> f64 {
    let nvars = names.len();
    let mut map: HashMap<String, f64> = HashMap::new();
    for (j, n) in names.iter().enumerate() {
        // 자바 mapGrid.eval은 모든 값을 float으로 캐스트한다. 셀 값은 이미 float이고
        // 표본 평균은 CSV의 double이므로 여기에서 f32로 반올림한다.
        map.insert(n.clone(), (means[j] as f32) as f64);
    }
    let before = raw_lp(lambdas, &map);
    map.insert(names[i].clone(), v);
    let after = raw_lp(lambdas, &map);
    let offset = (before - lambdas.density_norm.jlog() + lambdas.entropy) / nvars as f64;
    after - before + offset
}

/// 자바 Explain.showClicked의 계산: 클릭 한 점에서 변수별 기여도와 logit 합을
/// 구한다. 결측 변수는 기여도 0.
pub fn explain_cell(lambdas: &Lambdas, names: &[String], means: &[f64],
    vals: &[f64], has: &[bool]) -> (f64, Vec<f64>) {
    let mut map: HashMap<String, f64> = HashMap::new();
    for (i, n) in names.iter().enumerate() {
        map.insert(n.clone(), vals[i]);
    }
    let logit = logit_at(lambdas, &map);
    let mut contribs = vec![0.0; names.len()];
    for i in 0..names.len() {
        if has[i] {
            contribs[i] = contribution(lambdas, names, means, i, vals[i]);
        }
    }
    (logit, contribs)
}

/// 자바 Explain의 종 이름: 라임다스 파일 경로에서 ".lambdas"를 뗀 것.
pub fn lambdas_root(lambdafile: &str) -> String {
    if lambdafile.ends_with(".lambdas") {
        lambdafile[..lambdafile.len() - ".lambdas".len()].to_string()
    } else {
        lambdafile.to_string()
    }
}

/// 예측 파일 경로에서 기본 라임다스 경로를 만든다: 마지막 4글자(확장자)를 뗀
/// 뒤 ".lambdas"를 붙인다. 자바는 확장자 길이를 4로 고정한다.
pub fn default_lambdafile(predfile: &str) -> String {
    let root = if predfile.len() > 4 { &predfile[..predfile.len() - 4] } else { predfile };
    format!("{}.lambdas", root)
}

/// 예측변수 디렉터리에서 모델이 쓰는 레이어의 파일만 골라 경로로 돌려준다.
/// 자바 Utils.gridFileNames(dir, keep): 접미사 일치 파일을 이름 순으로 정렬하고,
/// 빠진 레이어가 있으면 예외.
pub fn predictor_files(griddir: &str, keep: &[String]) -> std::io::Result<Vec<String>> {
    let all = crate::params::utils::grid_file_names(griddir);
    let mut out: Vec<String> = Vec::new();
    let mut used: Vec<String> = Vec::new();
    for f in &all {
        let name = Path::new(f).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        let layer = crate::params::utils::file_to_layer(&name);
        if keep.iter().any(|k| *k == layer) {
            out.push(f.clone());
            used.push(layer);
        }
    }
    for k in keep {
        if !used.iter().any(|u| u == k) {
            return Err(std::io::Error::new(std::io::ErrorKind::NotFound,
                format!("디렉터리 {}에 환경 레이어 {}가 없다", griddir, k)));
        }
    }
    out.sort();
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brt::parse_lambdas;

    /// 선형 두 변수의 단순 라임다스(실제 파일 형식: 이름, 계수, min, max):
    /// logit = 0.5·a + 0.25·b - lPN. 값은 [0,1] 스케일 안에 둔다.
    fn test_lambdas() -> Lambdas {
        let text = "a,0.5,0,1\nb,0.25,0,1\nlinearPredictorNormalizer,0.1\ndensityNormalizer,2.0\nentropy,0.3\n";
        parse_lambdas(text)
    }

    #[test]
    fn logit과_기여도() {
        let l = test_lambdas();
        let names = vec!["a".to_string(), "b".to_string()];
        let means = vec![0.1, 0.2];
        // 클릭 값 a=0.3, b=0.4.
        let vals = vec![0.3, 0.4];
        let has = vec![true, true];
        let (logit, contribs) = explain_cell(&l, &names, &means, &vals, &has);
        // sum = 0.5*0.3 + 0.25*0.4 = 0.25, raw = 0.25 - 0.1 = 0.15.
        // 자바 outGrid.eval이 float으로 반올림하므로 합은 f32 정밀도다.
        // logit = 0.15 - ln(2) + 0.3 (f32 반올림 오차 내).
        let expect_logit = 0.15 - 2.0f64.jlog() + 0.3;
        assert!((logit - expect_logit).abs() < 1e-6);
        // 기여도: 평균 지도의 raw = 0.5*0.1 + 0.25*0.2 - 0.1 = 0.0.
        // 상수 항 = (0.0 - ln2 + 0.3)/2. a는 0.5*(0.3-0.1)=0.1, b는 0.25*(0.4-0.2)=0.05.
        let offset = (0.0 - 2.0f64.jlog() + 0.3) / 2.0;
        assert!((contribs[0] - (0.1 + offset)).abs() < 1e-6);
        assert!((contribs[1] - (0.05 + offset)).abs() < 1e-6);
    }

    #[test]
    fn 합은_f32로_반올림된다() {
        // 자바 outGrid.eval이 float을 반환하므로 합은 f32로 반올림된다.
        // sum = 0.5*0.3 + 0.25*0.4 = 0.25, raw = 0.15. 0.15는 f32에서
        // 0.15000000596046448이 되므로 logit도 그 값으로 시작한다.
        let l = test_lambdas();
        let mut map = std::collections::HashMap::new();
        map.insert("a".to_string(), 0.3);
        map.insert("b".to_string(), 0.4);
        let logit = logit_at(&l, &map);
        let expect = (0.15f64 as f32) as f64 - 2.0f64.jlog() + 0.3;
        assert!((logit - expect).abs() < 1e-12);
    }

    #[test]
    fn 결측_변수는_기여도_0() {
        let l = test_lambdas();
        let names = vec!["a".to_string(), "b".to_string()];
        let means = vec![0.1, 0.2];
        let vals = vec![0.3, 0.4];
        let has = vec![true, false];
        let (_, contribs) = explain_cell(&l, &names, &means, &vals, &has);
        assert_eq!(contribs[1], 0.0);
    }

    #[test]
    fn 평균_계산() {
        // pred 1·var 2, 3·var 4 → mean = (1*2+3*4)/(1+3) = 3.5.
        let mut pred = Grid::new(0.0, 0.0, 1.0, 2, 1);
        pred.values[0] = 1.0; pred.values[1] = 3.0;
        let mut var = Grid::new(0.0, 0.0, 1.0, 2, 1);
        var.values[0] = 2.0; var.values[1] = 4.0;
        let m = means_from_pred(&pred, &[var]);
        assert!((m[0] - 3.5).abs() < 1e-12);
    }

    #[test]
    fn 경로_규칙() {
        assert_eq!(default_lambdafile("out\\sp.asc"), "out\\sp.lambdas");
        assert_eq!(lambdas_root("out\\sp.lambdas"), "out\\sp");
    }
}