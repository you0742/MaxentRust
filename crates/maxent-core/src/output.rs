//! 원본 자바 버전과 같은 출력 파일 집합을 생성한다.

use crate::engine::Engine;
use crate::fdlibm::JavaFloat;
use crate::features::Kind;
use crate::grid::Grid;
use crate::random::JRandom;
use std::fs;
use std::path::Path;

pub fn write_outputs(eng: &Engine, out_dir: &str, species: &str, auc: f64,
    pres: &[(f64, f64)], bg: &[(f64, f64)], _classes: &str, _n_points: usize,
    jk: Option<&[f64]>) {
    fs::create_dir_all(out_dir).ok();
    let space0 = eng.space().unwrap();
    let mut bg_weights: Vec<f64> = space0.density.iter().map(|d| d / space0.density_norm).collect();
    bg_weights.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    write_model_files(eng, out_dir, species, pres, bg, &bg_weights, &[]);
    // 결과: 자바 maxentResults.csv 열 구성. 기여도는 자바 determineContributions식.
    let head = result_head(eng.layer_names(), jk, false);
    let row = result_line(eng, species, auc, pres, bg, &bg_weights, jk, None);
    // 자바 CsvWriter: 헤더는 println(CRLF), 데이터 행은 print 뒤 "\n"(LF만).
    let mut res = String::new();
    res.push_str(&head);
    res.push_str("\r\n");
    res.push_str(&row);
    res.push('\n');
    fs::write(Path::new(out_dir).join("maxentResults.csv"), res).ok();
}

/// 자바가 모델 하나마다 쓰는 파일: 격자, 계수, 표본 예측, 표본 평균, 결측 표.
pub fn write_model_files(eng: &Engine, out_dir: &str, species: &str,
    pres: &[(f64, f64)], _bg: &[(f64, f64)], bg_weights: &[f64], test: &[(f64, f64)]) {
    // 자바 Project.write는 예측 격자를 만들기 전에 이 줄을 찍는다.
    crate::log::report_doing("Projecting...");
    let suit = eng.suitability();
    let src = &eng.grids()[0];
    // 예측 격자: 자바 GridWriter의 ASC 경로와 같은 쓰기를 쓴다. 헤더는 공백
    // 정렬, 결측 셀은 정수 nodata, 값은 "0.#####E0" 과학표기(java_scientific).
    // 결측은 suit에 -9999.0으로 담기므로 write_asc가 결측으로 보게 NaN으로 바꾼다.
    let mut pred_grid = Grid::new(src.xmin, src.ymin, src.cell, src.cols, src.rows);
    pred_grid.grid_type = crate::grid::GridType::Float;
    pred_grid.name = species.to_string();
    for k in 0..suit.len() {
        // 자바 Project.outGrid.eval은 double 예측을 float로 잘라 돌려주고 GridWriter는
        // 그 float을 double로 넓혀 기록한다. ASC 표기 반올림 경계를 맞추려면 같은 캐스트를 한다.
        pred_grid.values[k] = if suit[k].is_nan() || suit[k] == -9999.0 {
            f64::NAN
        } else {
            (suit[k] as f32) as f64
        };
    }
    let asc_path = Path::new(out_dir).join(format!("{}.asc", species));
    // 자바 GridWriter는 파일을 쓰기 직전 전체 경로를 찍는다.
    crate::log::report_doing(&format!("Writing file {}", asc_path.to_string_lossy()));
    pred_grid.write_asc(&asc_path.to_string_lossy(), -9999.0).ok();
    // 계수
    // 계수: 자바 FeaturedSpace.writeWeights 형식.
    // 영 계수는 스킵하되 LINEAR와 첫 이진 범주는 항상 쓰고, 아무것도 안 쓰였으면
    // 마지막 특성을 쓴다. 생성자 특성은 내보낸 순서대로 features 끝에 있다.
    let space = eng.space().unwrap();
    let entropy = space.entropy_val();
    let nf = space.features.len();
    let mut lam = String::new();
    let mut written = false;
    for (i, f) in space.features.iter().enumerate() {
        let ek = f.effective_kind();
        let skip = f.lambda == 0.0
            && (written || i + 1 < nf)
            && ek != Kind::Linear
            && !(ek == Kind::Binary && f.first_category);
        if skip { continue; }
        written = true;
        // 자바는 더블을 문자열로 이어 붙이므로 Double.toString 표기(작은 값은
        // 지수)가 된다. 마지막 자리 부동소수 오차는 학습 누적으로 남는다.
        match f.kind {
            Kind::Scaled => lam.push_str(&format!("{}, {}, {}, {}\n", f.name,
                crate::brt::java_double_string(f.lambda),
                crate::brt::java_double_string(f.min),
                crate::brt::java_double_string(f.max))),
            Kind::Hinge => {
                if f.name.ends_with("__rev") {
                    let nm = f.name.replace('\'', "`").replace("__rev", "");
                    lam.push_str(&format!("{}, {}, {}, {}\n", nm,
                        crate::brt::java_double_string(f.lambda),
                        crate::brt::java_double_string(-f.max),
                        crate::brt::java_double_string(-f.min)));
                } else {
                    lam.push_str(&format!("{}, {}, {}, {}\n", f.name,
                        crate::brt::java_double_string(f.lambda),
                        crate::brt::java_double_string(f.min),
                        crate::brt::java_double_string(f.max)));
                }
            }
            _ => lam.push_str(&format!("{}, {}, 0.0, 1.0\n", f.name,
                crate::brt::java_double_string(f.lambda))),
        }
    }
    lam.push_str(&format!("linearPredictorNormalizer, {}\n", crate::brt::java_double_string(space.lp_norm)));
    lam.push_str(&format!("densityNormalizer, {}\n", crate::brt::java_double_string(space.density_norm)));
    lam.push_str(&format!("numBackgroundPoints, {}\n", space.num_points));
    lam.push_str(&format!("entropy, {}\n", crate::brt::java_double_string(entropy)));
    crate::textio::write_crlf(Path::new(out_dir).join(format!("{}.lambdas", species)), &lam).ok();
    // 자바 writeCumulativeIndex가 omission.csv에 쓰는 표를 다시 읽어(raw2cum)
    // 표본 누적 예측을 보간한다. 파일에는 원시값이 "0.#####E0", 누적값이 소수 9자리로
    // 반올림돼 저장되므로 보간 전에 같은 문자열 왕복을 거쳐야 자바와 같아진다.
    let (pts, _sweep_exp_e) = sweep_points(eng, pres, bg_weights, test);
    let rows = omission_rows_from_pts(&pts, _sweep_exp_e);
    let raw_tbl: Vec<f64> = rows.iter().map(|r| sci(r.0).parse().unwrap_or(r.0)).collect();
    let cum_tbl: Vec<f64> = rows.iter().map(|r| cum9(r.1).parse().unwrap_or(r.1)).collect();
    let interp_raw2cum = |t: f64| -> f64 {
        let index = java_binary_search(&raw_tbl, t);
        if index >= 0 {
            return cum_tbl[index as usize];
        }
        let idx = -index - 1;
        if idx == 0 {
            return (t / raw_tbl[0]) * cum_tbl[0];
        }
        if idx as usize == raw_tbl.len() {
            return cum_tbl[raw_tbl.len() - 1];
        }
        let i = idx as usize;
        let frac = (t - raw_tbl[i - 1]) / (raw_tbl[i] - raw_tbl[i - 1]);
        cum_tbl[i - 1] + frac * (cum_tbl[i] - cum_tbl[i - 1])
    };
    // 표본 예측: 원시는 정규화 밀도, 누적은 자바가 다시 읽은 raw2cum 보간 값.
    let exp_e = entropy.jexp();
    let mut sp = String::new();
    sp.push_str("X,Y,Test or train,Raw prediction,Cumulative prediction,Cloglog prediction\n");
    for (x, y) in pres {
        let raw = eng.density_at(*x, *y);
        let c = interp_raw2cum(raw);
        let cloglog = 1.0 - (-raw * exp_e).jexp();
        // 자바는 더블을 그대로 이어 붙이므로 전체 정밀도 Double.toString 표기다.
        sp.push_str(&format!("{},{},train,{},{},{}\n",
            crate::brt::java_double_string(*x), crate::brt::java_double_string(*y),
            crate::brt::java_double_string(raw),
            crate::brt::java_double_string(c),
            crate::brt::java_double_string(cloglog)));
    }
    for (x, y) in test {
        // 자바 testvals: 밀도를 정규화하고 >1 또는 비유한값은 1로 자른다.
        let mut raw = eng.density_at(*x, *y);
        if !raw.is_finite() || raw > 1.0 { raw = 1.0; }
        let c = interp_raw2cum(raw);
        let cloglog = 1.0 - (-raw * exp_e).jexp();
        sp.push_str(&format!("{},{},test,{},{},{}\n",
            crate::brt::java_double_string(*x), crate::brt::java_double_string(*y),
            crate::brt::java_double_string(raw),
            crate::brt::java_double_string(c),
            crate::brt::java_double_string(cloglog)));
    }
    crate::textio::write_crlf(Path::new(out_dir).join(format!("{}_samplePredictions.csv", species)), &sp).ok();
    let names = eng.layer_names();
    // 표본 평균: 자바 sampleAverages의 연속형 분기(표본 평균).
    let mut avg = String::new();
    avg.push_str("Predictor variable,Categorical,Sample average\n");
    for (v, n) in names.iter().enumerate() {
        let mut sum = 0.0;
        let mut cnt = 0;
        for s in space.samples.iter() {
            if let Some(x) = s.vals.get(n) { if !x.is_nan() { sum += x; cnt += 1; } }
        }
        let _ = v;
        avg.push_str(&format!("{},false,{}\n", n, if cnt == 0 { 0.0 } else { sum / cnt as f64 }));
    }
    crate::textio::write_crlf(Path::new(out_dir).join(format!("{}_sampleAverages.csv", species)), &avg).ok();

    // 임계값 스윕 표(omission.csv): 자바 writeCumulativeIndex의 행 선택과 동일 그리드.
    let mut om = String::from("Raw value,Corresponding cumulative value,Corresponding Cloglog value,Fractional area,Training omission,Test omission\n");
    for (raw, cumulative, occ, area, trim, tomit) in rows {
        om.push_str(&format!("{},{},{},{},{},{}\n", sci(raw), cum9(cumulative), cum9(occ), cum9(area), cum9(trim), cum9(tomit)));
    }
    crate::textio::write_crlf(Path::new(out_dir).join(format!("{}_omission.csv", species)), &om).ok();
    // 자바 makePicture는 예측 격자를 표본 점 겹침 PNG로 그린다(plots\종.png).
    let plots_dir = Path::new(out_dir).join("plots");
    fs::create_dir_all(&plots_dir).ok();
    let png_path = plots_dir.join(format!("{}.png", species));
    crate::log::report_doing(&format!("Writing {}", png_path.to_string_lossy()));
    grid_png_pts(&png_path, &pred_grid, 0.0, 1.0, pres, test);
    // 자바 initPlots/addPlotPoints/writePlots: 결측·ROC 플롯을 그린다.
    let has_test = !test.is_empty();
    let train_auc = eng.auc();
    let test_auc = if has_test {
        let space = eng.space().unwrap();
        let tv: Vec<f64> = test.iter().map(|(x, y)| eng.density_at(*x, *y)).collect();
        let bgs: Vec<f64> = space.density.iter().copied().collect();
        space.auc(&tv, &bgs)
    } else { 0.0 };
    write_standard_plots(out_dir, species, train_auc, test_auc, has_test, &pts);
}

/// 자바 writeCumulativeIndex의 스윕 행: (원시값, 누적, 클로로그, 면적, 결측률).
/// 누적값이 임계값 목록을 지나는 지점에서 한 행씩 남긴다.
/// 자바 writeCumulativeIndex의 스윕: 모든 서로 다른 임계값에 대해
/// (원시값, 누적, 면적, 훈련 결측, 테스트 결측)과 exp(엔트로피)를 돌려준다.
/// 결측 CSV 행과 표준 플롯 점이 같은 스윕을 쓰므로 한 곳에서 계산한다.
fn sweep_points(eng: &Engine, pres: &[(f64, f64)], bg_weights: &[f64], test: &[(f64, f64)])
    -> (Vec<(f64, f64, f64, f64, f64)>, f64) {
    let space = eng.space().unwrap();
    let exp_e = space.entropy_val().jexp();
    let mut bw = bg_weights.to_vec();
    bw.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let total: f64 = bw.iter().sum();
    let mut cum = Vec::with_capacity(bw.len());
    let mut acc = 0.0;
    for w in bw.iter() { acc += w; cum.push(100.0 * acc / total); }
    let interpolate = |t: f64| -> f64 {
        let n = bw.len();
        let idx = bw.partition_point(|w| *w < t);
        if idx < n && bw[idx] == t { return cum[idx]; }
        if idx == 0 { return (t / bw[0]) * cum[0]; }
        if idx == n { return cum[n - 1]; }
        let frac = (t - bw[idx - 1]) / (bw[idx] - bw[idx - 1]);
        cum[idx - 1] + frac * (cum[idx] - cum[idx - 1])
    };
    let n = bw.len();
    let mut trainvals: Vec<f64> = pres.iter().map(|(x, y)| eng.density_at(*x, *y)).collect();
    // 비유한값은 스윕 비교에서 무한 루프를 만든다(동률이 아니면 전진이 멈춘다). 실제 자료에는 없다.
    trainvals.retain(|v| v.is_finite());
    trainvals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let m = trainvals.len();
    let mut testvals: Vec<f64> = test.iter().map(|(x, y)| eng.density_at(*x, *y)).collect();
    testvals.retain(|v| v.is_finite());
    testvals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let mut all: Vec<(f64, usize)> = bw.iter().map(|w| (*w, 0usize))
        .chain(trainvals.iter().map(|w| (*w, 1usize))).collect();
    all.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let mut pts = Vec::with_capacity(all.len());
    let mut c0 = 0usize;
    let mut c1 = 0usize;
    let mut tpos = 0usize;
    let mut i = 0;
    let mut prev = f64::NEG_INFINITY;
    while i < all.len() {
        let v = all[i].0;
        if v != prev {
            prev = v;
            let area = 1.0 - c0 as f64 / n as f64;
            let trim = c1 as f64 / m as f64;
            // 테스트 결측률: 임계값보다 낮은 테스트 점의 비율.
            while tpos < testvals.len() && testvals[tpos] < v { tpos += 1; }
            let tomit = if testvals.is_empty() { 0.0 } else { tpos as f64 / testvals.len() as f64 };
            let cumulative = interpolate(v);
            pts.push((v, cumulative, area, trim, tomit));
        }
        while i < all.len() && all[i].0 == v { if all[i].1 == 0 { c0 += 1; } else { c1 += 1; } i += 1; }
    }
    (pts, exp_e)
}

/// 스윕 점에서 결측 CSV 행을 고른다: 누적값이 임계 그리드에 도달한 행만,
/// 클로로그 열은 exp(엔트로피)로 계산한다.
fn omission_rows_from_pts(pts: &[(f64, f64, f64, f64, f64)], exp_e: f64)
    -> Vec<(f64, f64, f64, f64, f64, f64)> {
    let mut thresh: Vec<f64> = vec![
        1e-9, 2.5e-9, 1e-8, 2.5e-8, 1e-7, 2.5e-7, 1e-6, 2.5e-6, 1e-5, 2.5e-5,
        5e-5, 1e-4, 2.5e-4, 5e-4, 1e-3, 2.5e-3, 5e-3, 1e-2, 2.5e-2, 5e-2,
        0.75, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 1.1, 1.2, 1.3, 1.4, 1.5, 1.75,
    ];
    for i in 8..=400 { thresh.push(i as f64 / 4.0); }
    thresh.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let mut rows = vec![];
    let mut current = 0usize;
    for (v, cumulative, area, trim, tomit) in pts {
        if current < thresh.len() && *cumulative >= thresh[current] {
            let occ = 1.0 - (-*v * exp_e).jexp();
            rows.push((*v, *cumulative, occ, *area, *trim, *tomit));
            while current < thresh.len() && *cumulative > thresh[current] { current += 1; }
        }
    }
    rows
}

pub fn omission_rows(eng: &Engine, pres: &[(f64, f64)], _bg: &[(f64, f64)], bg_weights: &[f64],
    test: &[(f64, f64)]) -> Vec<(f64, f64, f64, f64, f64, f64)> {
    let (pts, exp_e) = sweep_points(eng, pres, bg_weights, test);
    omission_rows_from_pts(&pts, exp_e)
}

/// 자바 initPlots/addPlotPoints/writePlots: 표준 실행의 결측·예상 면적 및 ROC 플롯을 그린다.
/// 점열은 스윕의 모든 서로 다른 임계값에서 만들고, 양 끝은 자바처럼 (0,0)과 (100,·)로 닫는다.
/// 계열 색은 자바 _colors 순서다: 적색 면적, 청색 훈련 결측, 청록 테스트 결측, 검정 예상 결측.
fn write_standard_plots(out_dir: &str, species: &str, train_auc: f64, test_auc: f64,
    has_test: bool, pts: &[(f64, f64, f64, f64, f64)]) {
    let plots = Path::new(out_dir).join("plots");
    fs::create_dir_all(&plots).ok();
    // 결측·예상 면적 플롯: x는 누적값(0~100), y는 분율(0~1).
    let mut area_pts: Vec<(f64, f64)> = vec![(0.0, 0.0)];
    let mut trim_pts: Vec<(f64, f64)> = vec![(0.0, 0.0)];
    let mut tomit_pts: Vec<(f64, f64)> = vec![(0.0, 0.0)];
    for (_, cum, area, trim, tomit) in pts {
        area_pts.push((*cum, *area));
        trim_pts.push((*cum, *trim));
        tomit_pts.push((*cum, *tomit));
    }
    area_pts.push((100.0, 0.0));
    trim_pts.push((100.0, 1.0));
    tomit_pts.push((100.0, 1.0));
    // 예상 결측은 (0,0)-(100,1) 대각선.
    let pred = vec![(0.0, 0.0), (100.0, 1.0)];
    // 자바는 역순으로 그려 첫 계열(적색 면적)이 맨 위다: 검정 대각선 뒤, 청록, 청색, 적색.
    let mut lines: Vec<(&[(f64, f64)], &str)> = vec![];
    if has_test { lines.push((&tomit_pts, "#00aaaa")); }
    lines.push((&trim_pts, "#0000ff"));
    lines.push((&area_pts, "#ff0000"));
    let back = vec![(pred.as_slice(), "#000000")];
    let mut legend: Vec<(String, &str)> = vec![
        ("Fraction of background predicted".to_string(), "#ff0000"),
        ("Omission on training samples".to_string(), "#0000ff"),
    ];
    if has_test {
        legend.insert(2, ("Omission on test samples".to_string(), "#00aaaa"));
    }
    legend.push(("Predicted omission".to_string(), "#000000"));
    crate::plot_png::plot_png(&plots.join(format!("{}_omission.png", species)),
        &format!("Omission and Predicted Area for {}", species), "",
        "Cumulative threshold", "Fractional value", (0.0, 100.0), (0.0, 1.0),
        &lines, &[], &legend, &back);
    // ROC 플롯: x는 예상 면적, y는 민감도(1-결측). 자바는 (1,1)에서 시작해 (0,0)으로 끝난다.
    let mut train_roc: Vec<(f64, f64)> = vec![(1.0, 1.0)];
    let mut test_roc: Vec<(f64, f64)> = vec![(1.0, 1.0)];
    for (_, _, area, trim, tomit) in pts {
        train_roc.push((*area, 1.0 - *trim));
        test_roc.push((*area, 1.0 - *tomit));
    }
    train_roc.push((0.0, 0.0));
    test_roc.push((0.0, 0.0));
    let rand = vec![(0.0, 0.0), (1.0, 1.0)];
    let mut lines2: Vec<(&[(f64, f64)], &str)> = vec![];
    if has_test { lines2.push((&test_roc, "#00aaaa")); }
    lines2.push((&train_roc, "#ff0000"));
    let back2 = vec![(rand.as_slice(), "#000000")];
    let mut legend2: Vec<(String, &str)> = vec![
        (format!("Training data (AUC = {})", crate::brt::format_java_nf(train_auc, 3)), "#ff0000"),
    ];
    if has_test {
        legend2.push((format!("Test data (AUC = {})", crate::brt::format_java_nf(test_auc, 3)), "#00aaaa"));
    }
    legend2.push(("Random Prediction (AUC = 0.5)".to_string(), "#000000"));
    crate::plot_png::plot_png(&plots.join(format!("{}_roc.png", species)),
        &format!("Sensitivity vs. 1 - Specificity for {}", species), "",
        "1 - Specificity  (Fractional Predicted Area)", "Sensitivity  (1 - Omission Rate)",
        (0.0, 1.0), (0.0, 1.0), &lines2, &[], &legend2, &back2);
}

/// 자바 startHtmlPage~writeHtmlDetails가 만드는 표준 실행 HTML.
/// CLI가 넘기는 바뀐 파라미터·명령행·정규화 값·특성 종류를 싣고,
/// 나머지 수치(이득·AUC·임계값·기여도)는 엔진에서 다시 계산한다.
pub struct HtmlMeta<'a> {
    pub changed: &'a [String],
    pub cmd_used: &'a str,
    pub cmd_repeat: &'a str,
    pub reg_values: &'a str,
    pub feature_types: &'a [String],
    pub max_iter: usize,
    pub time_secs: i64,
}

pub fn write_standard_html(eng: &Engine, out_dir: &str, species: &str, _auc: f64,
    pres: &[(f64, f64)], bg: &[(f64, f64)], bg_weights: &[f64], test: &[(f64, f64)],
    meta: &HtmlMeta) {
    let space = eng.space().unwrap();
    let names = eng.layer_names();
    let has_test = !test.is_empty();
    let xloss = space.loss();
    let ln_np = (space.num_points as f64).jlog();
    let reg_gain = ln_np - (xloss + space.l1reg());
    let unreg_gain = ln_np - xloss;
    let trainauc = eng.auc();
    let iters = eng.iterations();
    let termination = if iters < meta.max_iter { "converged" } else { "terminated" };
    let contrib = contributions_vec(eng);
    // 순열 중요도는 결과 행과 같은 입력으로 계산한다.
    let grids = eng.grids();
    let src = &grids[0];
    let mut allvals: Vec<Vec<f64>> = vec![];
    for s in space.samples.iter() {
        let mut row = vec![0.0; names.len()];
        for (v, nm) in names.iter().enumerate() { row[v] = *s.vals.get(nm).unwrap_or(&f64::NAN); }
        allvals.push(row);
    }
    let np = allvals.len();
    for (x, y) in bg.iter() {
        let c = ((x - src.xmin) / src.cell).floor() as usize;
        let r = src.rows - 1 - ((y - src.ymin) / src.cell).floor() as usize;
        let mut row = vec![0.0; names.len()];
        for v in 0..names.len() { row[v] = grids[v].at(r, c); }
        allvals.push(row);
    }
    let perm = permutation_importance(&allvals, np, names.len(),
        &|vals: &[f64]| {
            let mut lp = 0.0;
            for f in space.features.iter() { if f.lambda != 0.0 { lp += f.lambda * f.eval_vals(vals); } }
            lp
        },
        &|p: &[f64], b: &[f64]| space.auc(p, b));
    let best = rules_best(eng, pres, bg_weights);
    let aucmax = if has_test {
        let tv: Vec<f64> = test.iter().map(|(x, y)| eng.density_at(*x, *y)).collect();
        let bgs: Vec<f64> = space.density.iter().copied().collect();
        space.auc_max(&tv, &bgs)
    } else {
        let bgs: Vec<f64> = space.density.iter().copied().collect();
        space.auc_max(&bgs, &bgs)
    };
    let nf = |v: f64| crate::brt::format_java_nf(v, 3);
    // 자바 NumberFormat(setMaximumFractionDigits(1)): 소수 1자리 최대, 끝 0은 생략.
    let nf1 = |v: f64| {
        let s = format!("{:.1}", v);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    };
    let mut h: Vec<String> = vec![];
    h.push(format!("<title>Maxent model for {}</title>", species));
    h.push(format!("<CENTER><H1>Maxent model for {}</H1></CENTER>", species));
    h.push(format!("<br> This page contains some analysis of the Maxent model for {}, created {} using Maxent version 3.4.4.  If you would like to do further analyses, the raw data used here is linked to at the end of this page.<br>", species, crate::textio::date_string()));
    // 결측/면적 섹션.
    h.push("<br><HR><H2>Analysis of omission/commission</H2>".to_string());
    h.push("The following picture shows the omission rate and predicted area as a function of the cumulative threshold.  The omission rate is is calculated both on the training presence records, and (if test data are used) on the test records.  The omission rate should be close to the predicted omission, because of the definition of the cumulative threshold.<br>".to_string());
    h.push(format!("<br><img src=\"plots\\{}_omission.png\"><br>", species));
    h.push(format!("<br> The next picture is the receiver operating characteristic (ROC) curve for the same data.  Note that the specificity is defined using predicted area, rather than true commission (see the paper by Phillips, Anderson and Schapire cited on the help page for discussion of what this means).  This implies that the maximum achievable AUC is less than 1.  If test data is drawn from the Maxent distribution itself, then the maximum possible test AUC would be {} rather than 1; in practice the test AUC may exceed this bound.", nf(aucmax)));
    h.push(format!("<br><img src=\"plots\\{}_roc.png\"><br>", species));
    h.push("<br>".to_string());
    h.push("<br>".to_string());
    // 임계값 표.
    h.push("Some common thresholds and corresponding omission rates are as follows.  If test data are available, binomial probabilities are calculated exactly if the number of test samples is at most 25, otherwise using a normal approximation to the binomial.  These are 1-sided p-values for the null hypothesis that test points are predicted no better than by a random prediction with the same fractional predicted area.  The \"Balance\" threshold minimizes 6 * training omission rate + .04 * cumulative threshold + 1.6 * fractional predicted area.<br>".to_string());
    let mut tbl = format!("<br><table border cols={} cellpadding=3>", if has_test { 6 } else { 4 });
    tbl.push_str("<tr><th>Cumulative threshold</th><th>Cloglog threshold</th><th>Description</th><th>Fractional predicted area</th><th>Training omission rate</th>");
    if has_test { tbl.push_str("<th>Test omission rate</th><th>P-value</th>"); }
    for j in 0..RULES.len() {
        let (_, cumv, occ, area, trim) = best[j];
        let cum_show = if j < 3 { FIXED[j] } else { cumv };
        tbl.push_str(&format!("<tr align=center><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td>",
            nf(cum_show), nf(occ), RULES[j], nf(area), nf(trim)));
    }
    tbl.push_str("</table>");
    h.push(tbl);
    h.push("<br>".to_string());
    // 그림 섹션.
    h.push("<br><HR><H2>Pictures of the model</H2>".to_string());
    h.push(format!("This is a representation of the Maxent model for {}.  Warmer colors show areas with better predicted conditions.  White dots show the presence locations used for training, while violet dots show test locations.  Click on the image for a full-size version.<br>", species));
    let restrict = if src.cols > 600 { " width=600" } else { "" };
    h.push(format!("<br><a href = \"plots/{}.png\"> <img src=\"plots/{}.png\"{}></a><br>", species, species, restrict));
    h.push("<br>(A link to the Explain tool was not made for this model.  The model uses product features, while the Explain tool can only be used for additive models.)<br><br>".to_string());
    // 기여도 표.
    h.push("<br><HR><H2>Analysis of variable contributions</H2><br>".to_string());
    h.push("The following table gives estimates of relative contributions of the environmental variables to the Maxent model.  To determine the first estimate, in each iteration of the training algorithm, the increase in regularized gain is added to the contribution of the corresponding variable, or subtracted from it if the change to the absolute value of lambda is negative.  For the second estimate, for each environmental variable in turn, the values of that variable on training presence and background data are randomly permuted.  The model is reevaluated on the permuted data, and the resulting drop in training AUC is shown in the table, normalized to percentages.  As with the variable jackknife, variable contributions should be interpreted with caution when the predictor variables are correlated.<br>".to_string());
    // 기여도는 내림차순 정렬(자바 DoubleIndexSort 후 역순).
    let mut order: Vec<usize> = (0..names.len()).collect();
    order.sort_by(|&a, &b| contrib[b].partial_cmp(&contrib[a]).unwrap_or(std::cmp::Ordering::Equal));
    let mut ct = String::from("<br><table border cols=3><tr><th>Variable</th><th>Percent contribution</th><th>Permutation importance</th>");
    for i in order {
        ct.push_str(&format!("<tr align=right><td>{}</td><td>{}</td><td>{}</td></tr>", names[i], nf1(contrib[i]), nf1(perm[i])));
    }
    ct.push_str("</table>");
    h.push(ct);
    h.push("<br><br>".to_string());
    // 원자 데이터·파라미터 섹션.
    h.push("<br><HR><H2>Raw data outputs and control parameters</H2><br>".to_string());
    h.push("The data used in the above analysis is contained in the next links.  Please see the Help button for more information on these.<br>".to_string());
    h.push(format!("<a href = \"{}.asc\">The model applied to the training environmental layers</a><br>", species));
    h.push(format!("<a href = \"{}.lambdas\">The coefficients of the model</a><br>", species));
    h.push(format!("<a href = \"{}_omission.csv\">The omission and predicted area for varying cumulative and raw thresholds</a><br>", species));
    h.push(format!("<a href = \"{}_samplePredictions.csv\">The prediction strength at the training and (optionally) test presence sites</a><br>", species));
    h.push("<a href = \"maxentResults.csv\">Results for all species modeled in the same Maxent run, with summary statistics and (optionally) jackknife results</a><br>".to_string());
    h.push("<br><br>".to_string());
    h.push(format!("Regularized training gain is {}, training AUC is {}, unregularized training gain is {}.<br>", nf(reg_gain), nf(trainauc), nf(unreg_gain)));
    h.push(format!("Algorithm {} after {} iterations ({} seconds).<br>", termination, iters, meta.time_secs));
    h.push("<br>".to_string());
    h.push("The follow settings were used during the run:<br>".to_string());
    h.push(format!("{} presence records used for training.<br>", space.num_samples));
    h.push(format!("{} points used to determine the Maxent distribution (background points and presence points).<br>", space.num_points));
    let mut lts = String::from("Environmental layers used (all continuous):");
    for (i, n) in names.iter().enumerate() {
        let cat = eng.layer_types().get(i).map(|t| t == "Categorical").unwrap_or(false);
        lts.push_str(&format!(" {}{}", n, if cat { "(categorical)" } else { "" }));
    }
    h.push(format!("{}<br>", lts));
    h.push(format!("Regularization values: {}<br>", meta.reg_values));
    h.push(format!("Feature types used: {}<br>", meta.feature_types.join(" ")));
    for c in meta.changed { h.push(format!("{}<br>", c)); }
    h.push(format!("Command line used: {}<br>", meta.cmd_used));
    h.push("<br>".to_string());
    h.push(format!("Command line to repeat this species model: {}<br>", meta.cmd_repeat));
    let body = h.join("\n");
    crate::textio::write_crlf(Path::new(out_dir).join(format!("{}.html", species)), &body).ok();
}

/// 자바 responsecurves: 변수별 공변·변수 하나만 쓴(_only) 곡선을 plots에 PNG·썸네일로 그리고
/// 선택적으로 .dat 데이터와 CSV를 남긴다. 접두사는 종 이름 또는 반복 이름(species_i).
/// of는 y축 라벨에 쓰는 출력 형식(자바는 outputformat + " output").
pub fn write_response_curves(eng: &crate::engine::Engine, out_dir: &str, prefix: &str,
    write_dat: bool, write_csv: bool, of: &str) {
    let names = eng.layer_names();
    let plots = Path::new(out_dir).join("plots");
    fs::create_dir_all(&plots).ok();
    let mut csv = String::from("Variable,X,Response\n");
    for (vi, n) in names.iter().enumerate() {
        let pts = eng.response(n, 100);
        let only = eng.response_only(vi, 100);
        if write_csv { for (x, y) in &pts { csv.push_str(&format!("{},{:.6},{:.6}\n", n, x, y)); } }
        write_curve(&plots, prefix, n, &pts, write_dat, false, of);
        write_curve(&plots, prefix, n, &only, write_dat, true, of);
    }
    if write_csv { crate::textio::write_crlf(Path::new(out_dir).join(format!("{}_responseCurves.csv", prefix)), &csv).ok(); }
}

/// 반응곡선 하나를 PNG·썸네일(및 .dat)로 쓴다. only면 변수 하나만 학습한 곡선.
fn write_curve(plots: &Path, prefix: &str, var: &str, pts: &[(f64, f64)], write_dat: bool, only: bool, of: &str) {
    if pts.is_empty() { return; }
    let suffix = if only { "_only" } else { "" };
    let (xmin, xmax) = (pts[0].0, pts[pts.len() - 1].0);
    let lines: Vec<(&[(f64, f64)], &str)> = vec![(pts, "#ff0000")];
    let ylab = format!("{} output", of);
    crate::plot_png::plot_png(&plots.join(format!("{}_{}{}.png", prefix, var, suffix)),
        &format!("Response of {} to {}", prefix, var), "", var, &ylab,
        (xmin, xmax), (0.0, 1.0), &lines, &[], &[], &[]);
    crate::plot_png::plot_thumb(&plots.join(format!("{}_{}{}_thumb.png", prefix, var, suffix)),
        var, "", "", (xmin, xmax), (0.0, 1.0), &lines, &[], &[], &[]);
    if write_dat {
        // 자바 writePlotData 형식: variable,x,y 헤더와 세 열 데이터.
        let mut dat = String::from("variable,x,y\n");
        for (x, y) in pts { dat.push_str(&format!("{},{},{}\n", var, x, y)); }
        crate::textio::write_crlf(plots.join(format!("{}_{}{}.dat", prefix, var, suffix)), &dat).ok();
    }
}

/// 자바 replicatedProfiles: 반복별 .dat를 읽어 보간한 평균 곡선(평균±표준오차)을 그린다.
pub fn write_average_response_curves(out_dir: &str, species: &str, names: &[String], nr: usize, of: &str) {
    let plots = Path::new(out_dir).join("plots");
    let ylab = format!("{} output", of);
    for only in [false, true] {
        let suffix = if only { "_only" } else { "" };
        for n in names {
            let mut curves: Vec<Vec<(f64, f64)>> = vec![];
            for r in 0..nr {
                let p = plots.join(format!("{}_{}_{}{}.dat", species, r, n, suffix));
                if let Ok(txt) = fs::read_to_string(p) {
                    let pts: Vec<(f64, f64)> = txt.lines().skip(1).filter_map(|l| {
                        let mut it = l.split(',');
                        it.next()?;
                        let x = it.next()?.parse().ok()?;
                        let y = it.next()?.parse().ok()?;
                        Some((x, y))
                    }).collect();
                    if !pts.is_empty() { curves.push(pts); }
                }
            }
            if curves.is_empty() { continue; }
            let mut min = f64::MAX; let mut max = f64::MIN;
            for c in &curves { min = min.min(c[0].0); max = max.max(c[c.len() - 1].0); }
            let ni = 1001usize;
            let xx: Vec<f64> = (0..ni).map(|i| min + i as f64 * (max - min) / (ni - 1) as f64).collect();
            // 반복별 곡선을 xx에 선형 보간한다.
            let mut vals: Vec<Vec<f64>> = vec![];
            for c in &curves {
                let mut v = vec![0.0; ni];
                let mut j = 0usize;
                for (i, &x) in xx.iter().enumerate() {
                    while j + 1 < c.len() && c[j + 1].0 < x { j += 1; }
                    let (x0, y0) = c[j];
                    let (x1, y1) = c[(j + 1).min(c.len() - 1)];
                    v[i] = if x1 > x0 { y0 + (y1 - y0) * (x - x0) / (x1 - x0) } else { y0 };
                }
                vals.push(v);
            }
            let (mut mean_pts, mut up, mut lo) = (vec![], vec![], vec![]);
            for i in 0..ni {
                let col: Vec<f64> = vals.iter().map(|v| v[i]).collect();
                let m = mean_of(&col);
                let se = stderr_of(&col);
                mean_pts.push((xx[i], m));
                up.push((xx[i], (m + se).min(1.0)));
                lo.push((xx[i], (m - se).max(0.0)));
            }
            // 자바는 ±표준오차 밴드를 파란 영역으로 채우고 붉은 평균 선을 그 위에 둔다.
            let lines: Vec<(&[(f64, f64)], &str)> = vec![(mean_pts.as_slice(), "#ff0000")];
            let bands: Vec<(&[(f64, f64)], &[(f64, f64)], &str)> =
                vec![(up.as_slice(), lo.as_slice(), "#0000ff")];
            let title = format!("Response of {} to {}", species, n);
            crate::plot_png::plot_png(&plots.join(format!("{}_{}{}.png", species, n, suffix)),
                &title, "", n, &ylab, (min, max), (0.0, 1.0), &lines, &bands, &[], &[]);
            crate::plot_png::plot_thumb(&plots.join(format!("{}_{}{}_thumb.png", species, n, suffix)),
                n, "", "", (min, max), (0.0, 1.0), &lines, &bands, &[], &[]);
        }
    }
}

/// 자바 makeJackknifePlots: 반복별 잭나이프를 평균내어 세 장의 PNG와 문단을 쓴다.
pub fn write_jackknife_section(html: &mut String, out_dir: &str, species: &str, names: &[String],
    has_test: bool, per: &[Option<(Vec<f64>, Vec<f64>, Vec<f64>, f64, f64, f64)>]) {
    let n = names.len();
    let mut gain = vec![0.0; n * 2];
    let mut tg = vec![0.0; n * 2];
    let mut au = vec![0.0; n * 2];
    let (mut ag, mut at, mut aa) = (0.0, 0.0, 0.0);
    let mut cnt = 0usize;
    for o in per {
        if let Some((g, t, a, g1, t1, a1)) = o {
            for i in 0..n * 2 { gain[i] += g[i]; tg[i] += t[i]; au[i] += a[i]; }
            ag += g1; at += t1; aa += a1; cnt += 1;
        }
    }
    if cnt == 0 { return; }
    let nr = cnt as f64;
    for v in gain.iter_mut() { *v /= nr; }
    for v in tg.iter_mut() { *v /= nr; }
    for v in au.iter_mut() { *v /= nr; }
    ag /= nr; at /= nr; aa /= nr;
    // 자바는 가장 큰 only 이득과 가장 작은 leave 이득 변수를 문단에 쓴다.
    let mut best_only = 0; let mut best_omit = 0;
    for i in 0..n {
        if i == 0 || gain[i] < gain[best_omit] { best_omit = i; }
        if i == 0 || gain[n + i] > gain[n + best_only] { best_only = i; }
    }
    let plots = Path::new(out_dir).join("plots");
    fs::create_dir_all(&plots).ok();
    let p1 = plots.join(format!("{}_jacknife.png", species));
    crate::plot_png::jackknife_png(&p1, &format!("Jackknife of regularized training gain for {}", species),
        names, &gain[..n], &gain[n..], ag, "regularized training gain");
    html.push_str(&format!("The following picture shows the results of the jackknife test of variable importance.  The environmental variable with highest gain when used in isolation is {}, which therefore appears to have the most useful information by itself.  The environmental variable that decreases the gain the most when it is omitted is {}, which therefore appears to have the most information that isn't present in the other variables.  Values shown are averages over replicate runs.<br>",
        names[best_only], names[best_omit]));
    html.push_str(&format!("\n<br><img src=\"plots/{}_jacknife.png\"><br>\n", species));
    if has_test {
        let p2 = plots.join(format!("{}_jacknife_test.png", species));
        crate::plot_png::jackknife_png(&p2, &format!("Jackknife of test gain for {}", species),
            names, &tg[..n], &tg[n..], at, "test gain");
        html.push_str("<br>The next picture shows the same jackknife test, using test gain instead of training gain.  Note that conclusions about which variables are most important can change, now that we're looking at test data.");
        html.push_str(&format!("\n<br><img src=\"plots/{}_jacknife_test.png\"><br>\n", species));
        let p3 = plots.join(format!("{}_jacknife_auc.png", species));
        crate::plot_png::jackknife_png(&p3, &format!("Jackknife of AUC for {}", species),
            names, &au[..n], &au[n..], aa, "AUC");
        html.push_str("<br>Lastly, we have the same jackknife test, using AUC on test data.");
        html.push_str(&format!("\n<br><img src=\"plots/{}_jacknife_auc.png\"><br>\n", species));
    }
}

/// AvgStderr.mean과 같다.
fn mean_of(x: &[f64]) -> f64 { x.iter().sum::<f64>() / x.len() as f64 }

/// AvgStderr.stderr와 같다: 분산에 n/(n-1)을 곱한 뒤 제곱근.
fn stderr_of(x: &[f64]) -> f64 {
    let m = mean_of(x);
    let var = x.iter().map(|v| v * v).sum::<f64>() / x.len() as f64 - m * m;
    (var.max(0.0) * x.len() as f64 / (x.len() - 1) as f64).sqrt()
}

/// 자바 반복 출력: 반복별 격자(species_i.asc), 요약 격자(avg·stddev·min·max·median),
/// 반복별 행이 담긴 maxentResults.csv, HTML 요약.
pub fn write_replicate_outputs(out_dir: &str, species: &str, src: &Grid,
    acc: &[(String, Vec<(f64, f64, f64, f64, f64, f64)>, f64)], kind: &str, names: &[String], has_test: bool,
    cmd: &str, jk: &[Option<(Vec<f64>, Vec<f64>, Vec<f64>, f64, f64, f64)>]) {
    fs::create_dir_all(out_dir).ok();
    // 반복별 플롯은 아래 루프에서 바로 쓰므로 plots 폴더를 먼저 만든다.
    fs::create_dir_all(Path::new(out_dir).join("plots")).ok();
    let ncell = src.cols * src.rows;
    // 자바: 반복별 모델마다 행을 더하고 마지막에 평균 행을 쓴다(replicateHtmlPage).
    // 자바 CsvWriter: 헤더는 CRLF, 데이터 행은 LF만.
    let mut res = result_head(names, None, has_test);
    res.push_str("\r\n");
    for (line, _, _) in acc.iter() {
        res.push_str(line);
        res.push('\n');
    }
    res.push_str(&average_row(species, acc));
    fs::write(Path::new(out_dir).join("maxentResults.csv"), res).ok();
    // 자바는 실행 로그를 maxent.log에 남긴다.
    let mut log = String::from(&format!("{}\nMaxent version 3.4.4\n", crate::textio::date_string()));
    for (line, _, _) in acc.iter() { log.push_str(line); log.push('\n'); }
    crate::textio::write_crlf(Path::new(out_dir).join("maxent.log"), &log).ok();
    // 자바: 반복별 모델 파일은 run_replicates가 쓰고, 여기서는 요약 HTML만 쓴다.
    for i in 0..acc.len() {
        // 자바 writeHtmlDetails의 이득·AUC 줄을 같은 서식으로 넣는다.
        let cols: Vec<&str> = acc[i].0.split(',').collect();
        let mut ph = String::from("<html><head><title>Maxent model for ");
        ph.push_str(&format!("{}_{}", species, i));
        ph.push_str("</title></head><body><h1>Maxent model for ");
        ph.push_str(&format!("{}_{}", species, i));
        ph.push_str("</h1><br>이 모델은 반복 요약 페이지 <a href=\"");
        ph.push_str(species);
        ph.push_str(".html\">");
        ph.push_str(species);
        ph.push_str(".html</a>의 일부입니다.<br>예측 격자: <a href=\"");
        ph.push_str(&format!("{}_{}.asc", species, i));
        ph.push_str("\">");
        ph.push_str(&format!("{}_{}.asc", species, i));
        ph.push_str("</a><br>");
        if cols.len() > 9 {
            ph.push_str(&format!("Regularized training gain is {:.3}, training AUC is {:.3}, unregularized training gain is {:.3}.<br>",
                cols[2].parse::<f64>().unwrap_or(0.0), cols[5].parse::<f64>().unwrap_or(0.0), cols[3].parse::<f64>().unwrap_or(0.0)));
            if has_test {
                ph.push_str(&format!("Unregularized test gain is {:.3}.<br>Test AUC is {:.3}, standard deviation is {:.3} (calculated as in DeLong, DeLong & Clarke-Pearson 1988, equation 2).<br>",
                    cols[7].parse::<f64>().unwrap_or(0.0), cols[8].parse::<f64>().unwrap_or(0.0), cols[9].parse::<f64>().unwrap_or(0.0)));
            }
        }
        // 자바는 반복별로 격자 PNG와 결측/면적·ROC 플롯 PNG를 남기고 HTML에 삽입한다.
        let rows_i = &acc[i].1;
        let cum_i: Vec<f64> = rows_i.iter().map(|r| r.1).collect();
        let area_i: Vec<f64> = rows_i.iter().map(|r| r.3).collect();
        let om_i: Vec<f64> = rows_i.iter().map(|r| r.4).collect();
        let (cmin, cmax) = (cum_i[0], cum_i[cum_i.len() - 1]);
        let tom_i: Vec<f64> = rows_i.iter().map(|r| r.5).collect();
        let area_pts = pts_of(&cum_i, &area_i);
        let om_pts = pts_of(&cum_i, &om_i);
        let tom_pts = pts_of(&cum_i, &tom_i);
        let pred_i = vec![(cmin, 0.0), (cmax, 1.0)];
        // 자바 계열: 배경 면적 적색, 학습 결측 청색, 테스트 결측 청록, 예측 결측 검정.
        let mut lines_i: Vec<(&[(f64, f64)], &str)> = vec![(&area_pts, "#ff0000"), (&om_pts, "#0000ff")];
        let mut legend_i = vec![
            ("Fraction of background predicted".to_string(), "#ff0000"),
            ("Omission on training samples".to_string(), "#0000ff"),
        ];
        if has_test {
            lines_i.push((&tom_pts, "#00aaaa"));
            legend_i.push(("Omission on test samples".to_string(), "#00aaaa"));
        }
        legend_i.push(("Predicted omission".to_string(), "#000000"));
        // 자바는 데이터셋을 역순으로 그려 마지막에 더한 검정선이 가장 뒤쪽에 온다.
        let back_i = vec![(pred_i.as_slice(), "#000000")];
        crate::plot_png::plot_png(&Path::new(out_dir).join("plots").join(format!("{}_{}_omission.png", species, i)),
            &format!("Omission and Predicted Area for {}", species), species,
            "Cumulative threshold", "Fractional value", (cmin, cmax), (0.0, 1.0), &lines_i, &[], &legend_i, &back_i);
        // 자바 반복 페이지 ROC: 학습 결측(적색)과 테스트 결측(청록), 무작위 대각선(검정).
        let sens_i: Vec<f64> = om_i.iter().map(|v| 1.0 - v).collect();
        let rand_i = vec![(0.0, 0.0), (1.0, 1.0)];
        let sens_pts = pts_of(&area_i, &sens_i);
        let mut lines_i2: Vec<(&[(f64, f64)], &str)> = vec![(&sens_pts, "#ff0000")];
        let mut legend_i2b = vec![("Training data".to_string(), "#ff0000")];
        let tom_sens: Vec<f64> = tom_i.iter().map(|v| 1.0 - v).collect();
        let tom_pts = pts_of(&area_i, &tom_sens);
        if has_test {
            lines_i2.push((&tom_pts, "#00aaaa"));
            legend_i2b.push(("Test data".to_string(), "#00aaaa"));
        }
        legend_i2b.push(("Random Prediction".to_string(), "#000000"));
        let back_i2 = vec![(rand_i.as_slice(), "#000000")];
        crate::plot_png::plot_png(&Path::new(out_dir).join("plots").join(format!("{}_{}_roc.png", species, i)),
            &format!("Receiver Operating Characteristic for {}", species), species,
            "1 - Specificity (Fractional Predicted Area)", "Sensitivity (1 - Omission Rate)", (0.0, 1.0), (0.0, 1.0), &lines_i2, &[], &legend_i2b, &back_i2);
        // 자바 반복 페이지: 결측/면적 섹션, ROC, 반응곡선 썸네일, 격자 순서.
        ph.push_str("<br><HR><H2>Analysis of omission/commission</H2>");
        ph.push_str("The following picture shows the omission rate and predicted area as a function of the cumulative threshold. The omission rate is calculated both on the training presence records, and (if test data are used) on the test records. The omission rate should be close to the predicted omission, because of the definition of the cumulative threshold.<br>");
        ph.push_str(&format!("<br><img src=\"plots/{}_{}_omission.png\"><br>", species, i));
        ph.push_str("<br> The next picture is the receiver operating characteristic (ROC) curve for the same data.<br>");
        ph.push_str(&format!("<img src=\"plots/{}_{}_roc.png\"><br>", species, i));
        ph.push_str("<br><HR><H2>Response curves</H2>");
        ph.push_str("<br>These curves show how each environmental variable affects the Maxent prediction.<br>");
        for n in names {
            ph.push_str(&format!("<a href = \"plots/{}_{}_{}.png\"> <img src=\"plots/{}_{}_{}_thumb.png\"></a> ", species, i, n, species, i, n));
            ph.push_str(&format!("<a href = \"plots/{}_{}_{}_only.png\"> <img src=\"plots/{}_{}_{}_only_thumb.png\"></a> ", species, i, n, species, i, n));
        }
        ph.push_str(&format!("<br><img src=\"plots/{}_{}.png\" width=600>", species, i));
        ph.push_str("</body></html>");
        crate::textio::write_crlf(Path::new(out_dir).join(format!("{}_{}.html", species, i)), &ph).ok();
    }
    let mut avg = vec![-9999.0; ncell];
    let mut stddev = vec![-9999.0; ncell];
    let mut min = vec![-9999.0; ncell];
    let mut max = vec![-9999.0; ncell];
    let mut median = vec![-9999.0; ncell];
    // 자바 AvgStderr처럼 반복별 격자를 디스크에서 읽어 요약 통계를 낸다.
    // 학습 중에는 적합도를 메모리에 두지 않으므로 이 모음만 임시이다.
    let mut all: Vec<Vec<f64>> = vec![];
    for i in 0..acc.len() {
        let p = Path::new(out_dir).join(format!("{}_{}.asc", species, i));
        if let Ok(g) = Grid::read_grid(&p.to_string_lossy(), -9999.0) { all.push(g.values); }
    }
    for idx in 0..ncell {
        // from_asc는 결측을 NaN으로 두므로 NaN을 걸러야 한다.
        let mut vals: Vec<f64> = all.iter().filter_map(|g| { let v = g[idx]; if v.is_nan() { None } else { Some(v) } }).collect();
        if vals.is_empty() { continue; }
        let mean: f64 = vals.iter().sum::<f64>() / vals.len() as f64;
        let var = vals.iter().map(|v| v * v).sum::<f64>() / vals.len() as f64 - mean * mean;
        avg[idx] = mean;
        stddev[idx] = if var > 0.0 { var.sqrt() } else { 0.0 };
        vals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        min[idx] = vals[0];
        max[idx] = vals[vals.len() - 1];
        median[idx] = if vals.len() % 2 == 0 { (vals[vals.len() / 2 - 1] + vals[vals.len() / 2]) / 2.0 } else { vals[vals.len() / 2] };
    }
    let mut g = Grid::new(src.xmin, src.ymin, src.cell, src.cols, src.rows);
    for (name, vals) in [("avg", &avg), ("stddev", &stddev), ("min", &min), ("max", &max), ("median", &median)] {
        g.values.copy_from_slice(vals);
        g.write_asc(&Path::new(out_dir).join(format!("{}_{}.asc", species, name)).to_string_lossy(), -9999.0).ok();
    }
    // 자바 Pictures of the model: avg·stddev 격자를 PNG로 그린다.
    // 자바는 요약 격자를 확률 범위 0~1로 그린다(셀 색 역산으로 확인). 결측 -9999는 검정으로 남는다.
    fs::create_dir_all(Path::new(out_dir).join("plots")).ok();
    let mut gavg = Grid::new(src.xmin, src.ymin, src.cell, src.cols, src.rows);
    gavg.values.copy_from_slice(&avg);
    grid_png(&Path::new(out_dir).join("plots").join(format!("{}_avg.png", species)), &gavg, 0.0, 1.0);
    let mut gsdev = Grid::new(src.xmin, src.ymin, src.cell, src.cols, src.rows);
    gsdev.values.copy_from_slice(&stddev);
    grid_png(&Path::new(out_dir).join("plots").join(format!("{}_stddev.png", species)), &gsdev, 0.0, 1.0);
    // 자바는 min·max·median도 PNG로 남긴다.
    for (name, vals) in [("min", &min), ("max", &max), ("median", &median)] {
        let mut gg = Grid::new(src.xmin, src.ymin, src.cell, src.cols, src.rows);
        gg.values.copy_from_slice(vals);
        grid_png(&Path::new(out_dir).join("plots").join(format!("{}_{}.png", species, name)), &gg, 0.0, 1.0);
    }
    // 자바 replicateHtmlPage 구조: 타이틀·가운더 H1·요약 문장·개별 모델 링크·요약 격자·명령행.
    let type_phrase = match kind {
        "crossvalidate" => "-fold cross-validation",
        "bootstrap" => " bootstrap models",
        _ => " split-sample models",
    };
    let mut html = String::from("<html><head><title>Replicated maxent model for ");
    html.push_str(species);
    html.push_str("</title></head><body>");
    html.push_str("<CENTER><H1>Replicated maxent model for ");
    html.push_str(species);
    html.push_str("</H1></CENTER>");
    html.push_str(&format!("<br> This page summarizes the results of {}{} for {}, created {} using Maxent version 3.4.4.  The individual models are here:",
        acc.len(), type_phrase, species, crate::textio::date_string()));
    for i in 0..acc.len() {
        html.push_str(&format!(" <a href = \"{}_{}.html\">[{}]</a>", species, i, i));
    }
    html.push_str("<br>");
    // 자바 replicatedROCplot: 결측/면적·ROC 플롯 섹션.
    html.push_str(&plot_section(out_dir, species, acc, kind, has_test));
    // 자바 Pictures of the model: 문장이 앞에 오고, 요약 격자는 PNG 링크, 이미지는 두 장.
    html.push_str("<br><HR><H2>Pictures of the model</H2>");
    html.push_str(&format!("The following two pictures show the point-wise mean and standard deviation of the {} output grids.  Other available summary grids are ", acc.len()));
    for (j, name) in ["min", "max", "median"].iter().enumerate() {
        if j == 2 { html.push_str(" and "); } else if j > 0 { html.push_str(", "); }
        html.push_str(&format!("<a href = \"plots/{}_{}.png\">{}</a>", species, name, name));
    }
    html.push_str(".<br><br>\n");
    html.push_str(&format!("<a href = \"plots/{}_avg.png\"> <img src=\"plots/{}_avg.png\" width=600></a>\n", species, species));
    html.push_str(&format!("<a href = \"plots/{}_stddev.png\"> <img src=\"plots/{}_stddev.png\" width=600></a>\n", species, species));
    html.push_str("<br>\n");
    // 자바 replicatedProfiles: 변인별 문단, 한계 곡선 목록, 대조 문단, 변수 하나만 쓴 곡선 목록.
    html.push_str("<br><HR><H2>Response curves</H2>");
    html.push_str("<br>These curves show how each environmental variable affects the Maxent prediction.\n");
    html.push_str(&format!("The curves show how the predicted probability of presence changes as each environmental variable is varied, keeping all other environmental variables at their average sample value. Click on a response curve to see a larger version.  Note that the curves can be hard to interpret if you have strongly correlated variables, as the model may depend on the correlations in ways that are not evident in the curves.  In other words, the curves show the marginal effect of changing exactly one variable, whereas the model may take advantage of sets of variables changing together.  The curves show the mean response of the {} replicate Maxent runs (red) and and the mean +/- one standard deviation (blue, two shades for categorical variables).<br><br>\n", acc.len()));
    for n in names {
        html.push_str(&format!("<a href = \"plots/{}_{}.png\"> <img src=\"plots/{}_{}_thumb.png\"></a>\n", species, n, species, n));
    }
    html.push_str("<br><br>In contrast to the above marginal response curves, each of the following curves represents a different model, namely, a Maxent model created using only the corresponding variable.  These plots reflect the dependence of predicted suitability both on the selected variable and on dependencies induced by correlations between the selected variable and other variables.  They may be easier to interpret if there are strong correlations between variables.<br><br>\n");
    for n in names {
        html.push_str(&format!("<a href = \"plots/{}_{}_only.png\"> <img src=\"plots/{}_{}_only_thumb.png\"></a>\n", species, n, species, n));
    }
    // 자바 writeContributions: 반복 평균 기여도·순열 중요도 표.
    let head = result_head(names, None, has_test);
    let cols: Vec<String> = head.split(',').map(|s| s.to_string()).collect();
    let mut contrib = vec![0.0; names.len()];
    let mut perm = vec![0.0; names.len()];
    for (line, _, _) in acc {
        let f: Vec<&str> = line.split(',').collect();
        for (j, n) in names.iter().enumerate() {
            let ci = cols.iter().position(|c| *c == format!("{} contribution", n)).unwrap_or(0);
            let pi = cols.iter().position(|c| *c == format!("{} permutation importance", n)).unwrap_or(0);
            contrib[j] += f.get(ci).and_then(|s| s.parse().ok()).unwrap_or(0.0);
            perm[j] += f.get(pi).and_then(|s| s.parse().ok()).unwrap_or(0.0);
        }
    }
    let nr = acc.len().max(1) as f64;
    for v in contrib.iter_mut() { *v /= nr; }
    for v in perm.iter_mut() { *v /= nr; }
    // 자바 writeContributions: 기여도를 DoubleIndexSort로 오름차순 정렬한 뒤 역순으로 쓴다.
    let mut order = crate::sorts::DoubleIndexSort::sort(&contrib);
    order.reverse();
    html.push_str("<br><HR><H2>Analysis of variable contributions</H2>");
    html.push_str("The following table gives estimates of relative contributions of the environmental variables to the Maxent model.  To determine the first estimate, in each iteration of the training algorithm, the increase in regularized gain is added to the contribution of the corresponding variable, or subtracted from it if the change to the absolute value of lambda is negative.  For the second estimate, for each environmental variable in turn, the values of that variable on training presence and background data are randomly permuted.  The model is reevaluated on the permuted data, and the resulting drop in training AUC is shown in the table, normalized to percentages.  As with the variable jackknife, variable contributions should be interpreted with caution when the predictor variables are correlated.  Values shown are averages over replicate runs.");
    html.push_str("<br><table border cols=3><tr><th>Variable</th><th>Percent contribution</th><th>Permutation importance</th></tr>");
    for i in order {
        html.push_str(&format!("<tr align=right><td>{}</td><td>{:.1}</td><td>{:.1}</td></tr>", names[i], contrib[i], perm[i]));
    }
    html.push_str("</table><br>");
    // 자바 makeJackknifePlots: 잭나이프가 켜져 있으면 평균 세 장과 문단을 붙인다.
    if jk.iter().any(|o| o.is_some()) {
        write_jackknife_section(&mut html, out_dir, species, names, has_test, jk);
    }
    // 자바 ParamsPre.commandLine처럼 바뀐 파라미터를 모두 실은 명령행 문구를 넣는다.
    html.push_str(&format!("<br><HR><br>Command line to repeat this species model: {}", cmd));
    html.push_str("</body></html>");
    crate::textio::write_crlf(Path::new(out_dir).join(format!("{}.html", species)), &html).ok();
}



/// 자바 maxentResults.csv 헤더 행. 테스트 분할이 있으면 자바처럼 네 열을 더한다.
pub fn result_head(names: &[String], jk: Option<&[f64]>, has_test: bool) -> String {
    let mut head = String::from("Species,#Training samples,Regularized training gain,Unregularized training gain,Iterations,Training AUC");
    if has_test { head.push_str(",#Test samples,Test gain,Test AUC,AUC Standard Deviation"); }
    head.push_str(",#Background points");
    for n in names { head.push_str(&format!(",{} contribution", n)); }
    for n in names { head.push_str(&format!(",{} permutation importance", n)); }
    if jk.is_some() {
        let n = names.len();
        for i in 0..n { head.push_str(&format!(",Training gain without {}", names[i])); }
        for i in 0..n { head.push_str(&format!(",Training gain with only {}", names[i])); }
    }
    head.push_str(",Entropy,Prevalence (average probability of presence over background sites)");
    let q = |s: &str| -> String { if s.contains(',') { format!("\"{}\"", s) } else { s.to_string() } };
    for r in RULES {
        // 자바는 "규칙명 + 열 이름" 전체를 한 필드로 보고 쉼표가 있으면 전체를 인용한다.
        head.push_str(&format!(",{}", q(&format!("{} cumulative threshold", r))));
        head.push_str(&format!(",{}", q(&format!("{} Cloglog threshold", r))));
        head.push_str(&format!(",{}", q(&format!("{} area", r))));
        head.push_str(&format!(",{}", q(&format!("{} training omission", r))));
    }
    head
}

/// 자바 maxentResults.csv 데이터 행(기여도·순열 중요도·임계값·엔트로피·출현율).
/// 테스트 분할이 있으면 자바처럼 테스트 네 열을 삽입한다.
pub fn result_line(eng: &Engine, species: &str, auc: f64, pres: &[(f64, f64)], bg: &[(f64, f64)],
    bg_weights: &[f64], jk: Option<&[f64]>, test: Option<&[(f64, f64)]>) -> String {
    let names = eng.layer_names();
    let space = eng.space().unwrap();
    let contrib = contributions_vec(eng);
    let xloss = space.loss();
    let regloss = xloss + space.l1reg();
    let ln_np = (space.num_points as f64).jlog();
    let reg_gain = ln_np - regloss;
    let unreg_gain = ln_np - xloss;
    let exp_e = space.entropy_val().jexp();
    let mut prev = 0.0;
    for i in 0..space.num_points {
        let d = space.density[i] / space.density_norm;
        prev += 1.0 - (-d * exp_e).jexp();
    }
    let prevalence = prev / space.num_points as f64;
    // 임계값 표(규칙별 최적점)는 스윕과 같은 데이터에서 계산한다.
    let best = rules_best(eng, pres, bg_weights);
    // 순열 중요도.
    let grids = eng.grids();
    let src = &grids[0];
    let mut allvals: Vec<Vec<f64>> = vec![];
    for s in space.samples.iter() {
        let mut row = vec![0.0; names.len()];
        for (v, nm) in names.iter().enumerate() { row[v] = *s.vals.get(nm).unwrap_or(&f64::NAN); }
        allvals.push(row);
    }
    let np = allvals.len();
    for (x, y) in bg.iter() {
        let c = ((x - src.xmin) / src.cell).floor() as usize;
        let r = src.rows - 1 - ((y - src.ymin) / src.cell).floor() as usize;
        let mut row = vec![0.0; names.len()];
        for v in 0..names.len() { row[v] = grids[v].at(r, c); }
        allvals.push(row);
    }
    // 자바 PermutationImportance.importance: 고정 시드 순열로 변수별 AUC.drop을 구한다.
    let perm = permutation_importance(&allvals, np, names.len(),
        &|vals: &[f64]| {
            let mut lp = 0.0;
            for f in space.features.iter() { if f.lambda != 0.0 { lp += f.lambda * f.eval_vals(vals); } }
            lp
        },
        &|p: &[f64], b: &[f64]| space.auc(p, b));
    let mut row = format!("{},{},{:.4},{:.4},{},{:.4}", species, space.num_samples, reg_gain, unreg_gain, eng.iterations(), auc);
    if let Some(t) = test {
        let tv: Vec<f64> = t.iter().map(|(x, y)| eng.density_at(*x, *y)).collect();
        // 자바 getTestLoss는 테스트 점의 -ln 밀도 평균이다.
        let test_loss: f64 = tv.iter().map(|v| -v.jlog()).sum::<f64>() / tv.len() as f64;
        let test_gain = (space.num_points as f64).jlog() - test_loss;
        let (test_auc, test_sd) = space.auc_sd(&tv, &{ let b: Vec<f64> = bg.iter().map(|(x, y)| eng.density_at(*x, *y)).collect(); b });
        row.push_str(&format!(",{},{:.4},{:.4},{:.4}", t.len(), test_gain, test_auc, test_sd));
    }
    row.push_str(&format!(",{}", space.num_points));
    for c in contrib.iter() { row.push_str(&format!(",{:.4}", c)); }
    for p in perm.iter() { row.push_str(&format!(",{:.4}", p)); }
    if let Some(jk) = jk {
        let n = names.len();
        for i in 0..n { row.push_str(&format!(",{:.4}", jk[i])); }
        for i in 0..n { row.push_str(&format!(",{:.4}", jk[n + i])); }
    }
    row.push_str(&format!(",{:.4},{:.4}", space.entropy_val(), prevalence));
    for j in 0..RULES.len() {
        let cumv = if j < 3 { FIXED[j] } else { best[j].1 };
        row.push_str(&format!(",{:.4},{:.4},{:.4},{:.4}", cumv, best[j].2, best[j].3, best[j].4));
    }
    row
}

/// 자바 PermutationImportance.importance. allvals는 [존재 np행; 배경 나머지] 행렬이고
/// 각 행은 변수 값 nv개다. eval_row는 행 하나를 평가하고 auc는 (존재, 배경) 예측으로
/// AUC를 낸다. 고정 시드(11111) 난수로 변수마다 한 번 순열을 만들어 해당 열을 섞고,
/// 원본 AUC과의 차이를 0 아래로 자른 뒤 합이 100이 되도록 정규화한다. 난수 생성기는
/// 변수 반복 내내 하나를 공유하므로 자바와 같은 순서로 난수를 소모한다.
pub fn permutation_importance(
    allvals: &[Vec<f64>],
    np: usize,
    nv: usize,
    eval_row: &dyn Fn(&[f64]) -> f64,
    auc: &dyn Fn(&[f64], &[f64]) -> f64,
) -> Vec<f64> {
    let nrow = allvals.len();
    let preds = |rows: &[Vec<f64>]| -> Vec<f64> { rows.iter().map(|r| eval_row(r)).collect() };
    let orig = auc(&preds(&allvals[..np]), &preds(&allvals[np..]));
    let mut rng = JRandom::new(11111);
    let mut out = vec![0.0; nv];
    for i in 0..nv {
        let xs: Vec<f64> = (0..nrow).map(|_| rng.next_double()).collect();
        let mut ord: Vec<usize> = (0..nrow).collect();
        ord.sort_by(|&a, &b| xs[a].partial_cmp(&xs[b]).unwrap_or(std::cmp::Ordering::Equal));
        let mut pvals: Vec<Vec<f64>> = allvals.to_vec();
        for r in 0..nrow { pvals[r][i] = allvals[ord[r]][i]; }
        let d = orig - auc(&preds(&pvals[..np]), &preds(&pvals[np..]));
        out[i] = if d < 0.0 { 0.0 } else { d };
    }
    let tot: f64 = out.iter().sum();
    for v in out.iter_mut() { *v *= if tot <= 0.0 { 0.0 } else { 100.0 / tot }; }
    out
}

const RULES: [&str; 9] = ["Fixed cumulative value 1","Fixed cumulative value 5","Fixed cumulative value 10","Minimum training presence","10 percentile training presence","Equal training sensitivity and specificity","Maximum training sensitivity plus specificity","Balance training omission, predicted area and threshold value","Equate entropy of thresholded and original distributions"];
const FIXED: [f64; 3] = [1.0, 5.0, 10.0];

/// 자바 determineContributions: 특성 기여도를 변수별로 합쳐 백분율로 만든다.
fn contributions_vec(eng: &Engine) -> Vec<f64> {
    let names = eng.layer_names();
    let space = eng.space().unwrap();
    let mut contrib = vec![0.0; names.len()];
    for f in space.features.iter() {
        let c = f.contribution;
        if c <= 0.0 { continue; }
        let mut fname = f.name.clone();
        fname = fname.trim_start_matches('(').to_string();
        if let Some(p) = fname.find("=)") { fname = fname[..p].to_string(); }
        fname = fname.replace("^2", "");
        fname = fname.trim_start_matches('\'').trim_start_matches('`').to_string();
        if let Some(p) = fname.find('<') { fname = fname[p + 1..].trim_start_matches(')').to_string(); }
        fname = fname.replace("__rev", "");
        let parts: Vec<&str> = fname.split('*').collect();
        for part in parts.iter() {
            if let Some(j) = names.iter().position(|n| n == part) { contrib[j] += c / parts.len() as f64; }
        }
    }
    let csum: f64 = contrib.iter().sum();
    for c in contrib.iter_mut() { *c = if csum == 0.0 { 0.0 } else { *c * 100.0 / csum }; }
    contrib
}

/// 자바 writeCumulativeIndex의 임계값 표: 9개 규칙별 (목표값, 누적, 클로로그, 면적, 결측).
/// 스윕의 서로 다른 임계값마다 목표값이 가장 작은 것을 남긴다.
fn rules_best(eng: &Engine, pres: &[(f64, f64)], bg_weights: &[f64])
    -> Vec<(f64, f64, f64, f64, f64)> {
    let space = eng.space().unwrap();
    let exp_e = space.entropy_val().jexp();
    let (pts, _) = sweep_points(eng, pres, bg_weights, &[]);
    let mut trainvals: Vec<f64> = pres.iter().map(|(x, y)| eng.density_at(*x, *y)).collect();
    trainvals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let m = trainvals.len();
    let (t0, tp) = (trainvals[0], trainvals[m / 10]);
    let n = bg_weights.len();
    let mut best = vec![(f64::INFINITY, 0.0, 0.0, 0.0, 0.0); RULES.len()];
    for (v, cumulative, area, trim, _tomit) in &pts {
        let occprob = 1.0 - (-*v * exp_e).jexp();
        let objs = [
            if *cumulative >= FIXED[0] { 0.0 } else { 1.0 },
            if *cumulative >= FIXED[1] { 0.0 } else { 1.0 },
            if *cumulative >= FIXED[2] { 0.0 } else { 1.0 },
            if *v == t0 { 0.0 } else { 1.0 },
            if *v == tp { 0.0 } else { 1.0 },
            (*trim - *area).abs(),
            *trim + *area,
            6.0 * *trim + *cumulative / 25.0 + *area * 1.6,
            if *area < exp_e / n as f64 { 0.0 } else { 1.0 },
        ];
        for j in 0..objs.len() {
            if objs[j] < best[j].0 { best[j] = (objs[j], *cumulative, occprob, *area, *trim); }
        }
    }
    best
}


/// 자바 Arrays.binarySearch(double[], t)의 탐색 과정을 그대로 따른다.
/// 같은 값이 여러 개일 때 자바가 돌려주는 위치가 러스트 이진 탐색과 다를 수 있다.
fn java_binary_search(a: &[f64], t: f64) -> i32 {
    let mut low: i32 = 0;
    let mut high: i32 = a.len() as i32 - 1;
    while low <= high {
        let mid = (low + high) >> 1;
        let mid_val = a[mid as usize];
        if mid_val < t {
            low = mid + 1;
        } else if mid_val > t {
            high = mid - 1;
        } else {
            return mid;
        }
    }
    -(low + 1)
}

/// 자바 writeCumulativeIndex의 지수 표기.
fn sci(v: f64) -> String {
    if v == 0.0 { return "0E0".to_string(); }
    let exp = v.abs().log10().floor() as i32;
    let mant = v / 10f64.powi(exp);
    let s = format!("{:.5}", mant);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    format!("{}E{}", s, exp)
}

/// 자바 writeCumulativeIndex의 9자리 소수 표기.
fn cum9(v: f64) -> String {
    let s = format!("{:.9}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s.is_empty() || s == "-" { "0".to_string() } else { s.to_string() }
}

/// 자바 replicateHtmlPage의 평균 행: 종이름 (average)와 각 수치 열의 반복 평균.
fn average_row(species: &str, acc: &[(String, Vec<(f64, f64, f64, f64, f64, f64)>, f64)]) -> String {
    let mut row = format!("{} (average)", species);
    let ncols = acc[0].0.split(',').count();
    for c in 1..ncols {
        let mut sum = 0.0;
        let mut cnt = 0;
        for (line, _, _) in acc {
            if let Some(v) = line.split(',').nth(c).and_then(|s| s.trim().parse::<f64>().ok()) { sum += v; cnt += 1; }
        }
        row.push_str(&format!(",{:.4}", if cnt == 0 { 0.0 } else { sum / cnt as f64 }));
    }
    row.push('\n');
    row
}

/// min부터 max까지 n개 균일 간격.
fn linspace(a: f64, b: f64, n: usize) -> Vec<f64> {
    (0..n).map(|i| a + (b - a) * i as f64 / (n - 1) as f64).collect()
}

/// 자바 interpolateValues: 각 반복의 열을 xs 위에 선형 보간한다.
/// 자바 interpolateValues와 같은 보간. 인덱스가 내림차순이어도 방향에 따라 전진한다.
fn interp_cols(src: &[Vec<f64>], vals: &[Vec<f64>], xs: &[f64]) -> Vec<Vec<f64>> {
    let asc = xs[0] <= xs[xs.len() - 1];
    xs.iter().enumerate().map(|(i, &x)| vals.iter().enumerate().map(|(r, v)| {
        let s = &src[r];
        let mut cur = 0;
        while cur + 1 < s.len() {
            if (asc && s[cur] < x) || (!asc && s[cur] > x) { cur += 1; } else { break; }
        }
        if cur == 0 { v[0] }
        else if i == xs.len() - 1 { v[s.len() - 1] }
        else if s[cur - 1] == x { v[cur - 1] }
        else {
            let f = (x - s[cur - 1]) / (s[cur] - s[cur - 1]);
            v[cur - 1] + f * (v[cur] - v[cur - 1])
        }
    }).collect::<Vec<f64>>()).collect()
}

/// 반복별 열의 평균과 표본 표준편차(자바 AvgStderr.stderr와 같은 정의).
fn mean_std_cols(cols: &[Vec<f64>]) -> (Vec<f64>, Vec<f64>) {
    let n = cols.len();
    let np = cols[0].len();
    let mut m = vec![0.0; np];
    for c in cols { for j in 0..np { m[j] += c[j]; } }
    for j in 0..np { m[j] /= n as f64; }
    let mut s = vec![0.0; np];
    for c in cols { for j in 0..np { let d = c[j] - m[j]; s[j] += d * d; } }
    if n > 1 { for j in 0..np { s[j] = (s[j] / (n - 1) as f64).sqrt(); } }
    (m, s)
}

/// 점×반복 행렬을 반복×점 행렬로 뒤집는다.
fn transpose(cols: &[Vec<f64>]) -> Vec<Vec<f64>> {
    if cols.is_empty() { return vec![]; }
    let nr = cols[0].len();
    (0..nr).map(|r| cols.iter().map(|row| row[r]).collect()).collect()
}

fn band_up(m: &[f64], s: &[f64]) -> Vec<f64> { m.iter().zip(s).map(|(a, b)| (a + b).min(1.0)).collect() }
fn band_lo(m: &[f64], s: &[f64]) -> Vec<f64> { m.iter().zip(s).map(|(a, b)| (a - b).max(0.0)).collect() }
/// x와 y 열을 점 목록으로 묶는다.
fn pts_of(xs: &[f64], ys: &[f64]) -> Vec<(f64, f64)> { xs.iter().zip(ys).map(|(a, b)| (*a, *b)).collect() }

// 자바 PlotBox._drawPlot의 레이아웃 상수(700×450, Helvetica 글꼴 치수 근사).
const PW: f64 = 700.0;
const PH: f64 = 450.0;
const LABELH: f64 = 14.0;
const HALFL: f64 = 7.0;
const TITLEH: f64 = 17.0;
const CHARW: f64 = 7.0;
const WIDW: f64 = 10.0;
const TOPPAD: f64 = 10.0;
const BOTPAD: f64 = 19.0;
const RIGHTPAD: f64 = 10.0;
const LEFTPAD: f64 = 10.0;
const PADDING: f64 = 0.05;

/// 라벨 폭 근사(자바 FontMetrics.stringWidth 대체).
fn tw(s: &str, size: f64) -> f64 { s.chars().count() as f64 * 0.55 * size }

/// 자바 _roundUp: 10의 거듭제곱 × 1, 2, 5로 올림.
pub(crate) fn round_up(val: f64) -> f64 {
    if val <= 0.0 { return val; }
    let exponent = (val.log10().floor()) as i32;
    let mut v = val / 10f64.powi(exponent);
    if v > 5.0 { v = 10.0; } else if v > 2.0 { v = 5.0; } else if v > 1.0 { v = 2.0; }
    v * 10f64.powi(exponent)
}

/// 자바 _numFracDigits.
pub(crate) fn num_frac(num: f64) -> u32 {
    let mut num = num;
    let mut d = 0;
    while d <= 15 && num != num.floor() { num *= 10.0; d += 1; }
    d
}

/// 자바 _numIntDigits.
pub(crate) fn num_int(num: f64) -> u32 {
    let mut num = num;
    let mut d = 0;
    while d <= 15 && (num as i64) != 0 { num /= 10.0; d += 1; }
    d
}

/// 자바 _formatNum: 소수 자릿수만큼 고정하고 반올림해 문자열로.
pub(crate) fn fmt_num(num: f64, d: u32) -> String {
    let f = 10f64.powi(d as i32);
    let r = (num * f + if num < 0.0 { -0.5 } else { 0.5 }).floor() / f;
    format!("{:.*}", d as usize, r)
}

/// 자바 PlotBox._drawPlot과 같은 양식의 SVG 플롯.
/// lines는 연결 선(자바 addPoint 연결), bands는 상·하 경계 다각형, legend는 우상단.
#[allow(dead_code, clippy::too_many_arguments)]
fn svg_plot(title: &str, xlab: &str, ylab: &str, xr: (f64, f64), yr: (f64, f64),
    lines: &[(&[(f64, f64)], &'static str)],
    bands: &[(&[(f64, f64)], &[(f64, f64)], &'static str)],
    legend: &[(String, &'static str)]) -> String {
    // 데이터 범위에서 5% 여백으로 축 범위(자바 _setXRange/_setYRange).
    let (mut x0, mut x1) = xr;
    let (mut y0, mut y1) = yr;
    if x0 > x1 { x0 = -1.0; x1 = 1.0; }
    if x0 == x1 { x0 -= 1.0; x1 += 1.0; }
    let span = x1 - x0;
    let xmn = x0 - span * PADDING;
    let xmx = x1 + span * PADDING;
    if y0 > y1 { y0 = -1.0; y1 = 1.0; }
    if y0 == y1 { y0 -= 1.0; y1 += 1.0; }
    let yspan = y1 - y0;
    let ymn = y0 - yspan * PADDING;
    let ymx = y1 + yspan * PADDING;

    let titley = TITLEH + TOPPAD;
    let uly = titley + 5.0;
    let lry = PH - LABELH - BOTPAD - 3.0;
    let height = lry - uly;

    // y 눈금(자바 자동 눈금).
    let ny = 2 + (height / (LABELH + 10.0)) as usize;
    let ystep = round_up((ymx - ymn) / ny as f64);
    let ystart = ystep * (ymn / ystep).ceil();
    let ynd = num_frac(ystep);
    let mut ylabels: Vec<String> = vec![];
    let mut ypos = ystart;
    while ypos <= ymx && ylabels.len() < ny { ylabels.push(fmt_num(ypos, ynd)); ypos += ystep; }
    let mut widesty: f64 = 0.0;
    for l in &ylabels { widesty = widesty.max(tw(l, 12.0)); }

    // 범례 폭(자바 _drawLegend).
    let mut maxlw: f64 = 0.0;
    for (name, _) in legend { maxlw = maxlw.max(tw(name, 12.0)); }
    let legendwidth = 22.0 + maxlw;

    let ulx = widesty + WIDW + LEFTPAD;
    let lrx = PW - legendwidth - RIGHTPAD;
    let width = lrx - ulx;
    let xscale = width / (xmx - xmn);
    let yscale = height / (ymx - ymn);
    let px = |x: f64| ulx + (x - xmn) * xscale;
    let py = |y: f64| lry - (y - ymn) * yscale;

    let mut s = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"700\" height=\"450\"><rect width=\"700\" height=\"450\" fill=\"white\"/>");
    // 플롯 사각형: 흰 배경과 검은 테(자바 drawRect).
    s.push_str(&format!("<rect x=\"{:.0}\" y=\"{:.0}\" width=\"{:.0}\" height=\"{:.0}\" fill=\"white\" stroke=\"black\"/>", ulx, uly, width, height));

    // y 눈금선·격자·라벨.
    let mut yi = 0;
    ypos = ystart;
    while ypos <= ymx && yi < ylabels.len() {
        let yc = lry - (ypos - ymn) * yscale;
        s.push_str(&format!("<line x1=\"{:.0}\" y1=\"{:.1}\" x2=\"{:.0}\" y2=\"{:.1}\" stroke=\"black\"/>", ulx, yc, ulx + 5.0, yc));
        s.push_str(&format!("<line x1=\"{:.0}\" y1=\"{:.1}\" x2=\"{:.0}\" y2=\"{:.1}\" stroke=\"black\"/>", lrx - 5.0, yc, lrx, yc));
        if yc != uly && yc != lry {
            s.push_str(&format!("<line x1=\"{:.0}\" y1=\"{:.1}\" x2=\"{:.0}\" y2=\"{:.1}\" stroke=\"lightGray\"/>", ulx + 5.0, yc, lrx - 5.0, yc));
        }
        // 자바처럼 라벨의 오른쪽 끝을 축에서 4픽셀 왼쪽에 맞춘다.
        s.push_str(&format!("<text x=\"{:.0}\" y=\"{:.1}\" text-anchor=\"end\" font-family=\"sans-serif\" font-size=\"12\">{}</text>", ulx - 4.0, yc + HALFL - 2.0, ylabels[yi]));
        ypos += ystep; yi += 1;
    }

    // x 눈금(자바 수렴 반복).
    // 자바와 같이 루프가 끝난 뒤 최종 nx로 간격을 다시 정한다.
    let mut nx = 10usize;
    let mut count = 0;
    while count <= 10 {
        count += 1;
        let xstep = round_up((xmx - xmn) / nx as f64);
        let xnd = num_frac(xstep);
        let intdigits = num_int(xmx).max(num_int(xmn));
        let maxlw = CHARW * (xnd + 2 + intdigits) as f64;
        let savenx = nx;
        nx = 2 + (width / (maxlw + 10.0)) as usize;
        if nx as i64 - savenx as i64 <= 1 || savenx as i64 - nx as i64 <= 1 { break; }
    }
    let xstep = round_up((xmx - xmn) / nx as f64);
    let xnd = num_frac(xstep);
    let xstart = xstep * (xmn / xstep).ceil();
    let mut xpos = xstart;
    while xpos <= xmx {
        let xc = ulx + (xpos - xmn) * xscale;
        s.push_str(&format!("<line x1=\"{:.1}\" y1=\"{:.0}\" x2=\"{:.1}\" y2=\"{:.0}\" stroke=\"black\"/>", xc, uly, xc, uly + 5.0));
        s.push_str(&format!("<line x1=\"{:.1}\" y1=\"{:.0}\" x2=\"{:.1}\" y2=\"{:.0}\" stroke=\"black\"/>", xc, lry - 5.0, xc, lry));
        if xc != ulx && xc != lrx {
            s.push_str(&format!("<line x1=\"{:.1}\" y1=\"{:.0}\" x2=\"{:.1}\" y2=\"{:.0}\" stroke=\"lightGray\"/>", xc, uly + 5.0, xc, lry - 5.0));
        }
        let lab = fmt_num(xpos, xnd);
        s.push_str(&format!("<text x=\"{:.1}\" y=\"{:.0}\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"12\">{}</text>", xc, lry + 3.0 + LABELH, lab));
        xpos += xstep;
    }

    // 제목·축 라벨.
    s.push_str(&format!("<text x=\"{:.0}\" y=\"{:.0}\" text-anchor=\"middle\" font-family=\"sans-serif\" font-weight=\"bold\" font-size=\"14\">{}</text>", PW / 2.0, titley, title));
    s.push_str(&format!("<text x=\"{:.0}\" y=\"{:.0}\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"12\">{}</text>", ulx + (width - tw(xlab, 12.0)) / 2.0, PH - 5.0, xlab));
    let sy = uly + height / 2.0 + tw(ylab, 12.0) / 2.0 - CHARW;
    s.push_str(&format!("<text x=\"12\" y=\"{:.0}\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"12\" transform=\"rotate(-90 12 {:.0})\">{}</text>", sy, sy, ylab));

    // 데이터: 다각형(범위)과 연결 선(2px).
    for (up, lo, col) in bands {
        let mut pts = String::new();
        for (x, y) in up.iter() { pts.push_str(&format!("{:.1},{:.1} ", px(*x), py(*y))); }
        for (x, y) in lo.iter().rev() { pts.push_str(&format!("{:.1},{:.1} ", px(*x), py(*y))); }
        s.push_str(&format!("<polygon points=\"{}\" fill=\"{}\"/>", pts, col));
    }
    for (pts, col) in lines {
        let mut p = String::new();
        for (x, y) in pts.iter() { p.push_str(&format!("{:.1},{:.1} ", px(*x), py(*y))); }
        s.push_str(&format!("<polyline points=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"2\"/>", p, col));
    }

    // 범례: 우상단 6×6 정사각형과 우정렬 라벨.
    let mut ly = uly + LABELH;
    for (name, col) in legend {
        s.push_str(&format!("<rect x=\"687\" y=\"{:.0}\" width=\"6\" height=\"6\" fill=\"{}\"/>", ly - 3.0, col));
        s.push_str(&format!("<text x=\"{:.0}\" y=\"{:.0}\" text-anchor=\"end\" font-family=\"sans-serif\" font-size=\"12\">{}</text>", 675.0, ly, name));
        ly += LABELH;
    }
    s.push_str("</svg>");
    s
}

/// 자바 replicatedROCplot: 반복 평균 결측/면적·ROC 플롯을 그리고 HTML 섹션을 돌려준다.
fn plot_section(out_dir: &str, species: &str, acc: &[(String, Vec<(f64, f64, f64, f64, f64, f64)>, f64)], _kind: &str, has_test: bool) -> String {
    let nr = acc.len();
    if nr == 0 { return String::new(); }
    let mut cum: Vec<Vec<f64>> = vec![];
    let mut area: Vec<Vec<f64>> = vec![];
    let mut om: Vec<Vec<f64>> = vec![];
    // 자바는 테스트 분할이 있으면 테스트 결측 열을 평균 계열로 쓴다.
    for (_, rows, _) in acc {
        cum.push(rows.iter().map(|r| r.1).collect());
        area.push(rows.iter().map(|r| r.3).collect());
        om.push(rows.iter().map(|r| if has_test { r.5 } else { r.4 }).collect());
    }
    let aucs: Vec<f64> = acc.iter().map(|a| a.2).collect();
    let mean_auc = aucs.iter().sum::<f64>() / nr as f64;
    let sd_auc = if nr > 1 {
        (aucs.iter().map(|v| (v - mean_auc) * (v - mean_auc)).sum::<f64>() / (nr - 1) as f64).sqrt()
    } else { 0.0 };
    // 자바: 부트스트랩이거나 테스트 분할이 없으면 Training, 그 외에는 Test.
    let omission_type = if has_test { "Test" } else { "Training" };
    let lower = omission_type.to_lowercase();
    // 결측/면적 플롯: x는 누적값, 계열은 면적과 결측률.
    let (min, max) = (cum[0][0], cum[0][cum[0].len() - 1]);
    let xs = linspace(min, max, 1001);
    let area_i = transpose(&interp_cols(&cum, &area, &xs));
    let om_i = transpose(&interp_cols(&cum, &om, &xs));
    let (ma, sa) = mean_std_cols(&area_i);
    let (mo, so) = mean_std_cols(&om_i);
    // 자바는 예측 결측 선을 (0,0)-(100,1) 대각선으로 둔다.
    // 자바 데이터셋 순서: 적색 평균 면적, 청색 면적 범위, 청록 평균 결측, 주황 결측 범위, 검정 예측 결측.
    let pred = vec![(min, 0.0), (max, 1.0)];
    let legend = vec![
        ("Mean area".to_string(), "#ff0000"),
        ("Mean area +/- one stddev".to_string(), "#0000ff"),
        (format!("Mean omission on {} data", lower), "#00aaaa"),
        ("Mean omission +- one stddev".to_string(), "#ffa500"),
        ("Predicted omission".to_string(), "#000000"),
    ];
    let amean = pts_of(&xs, &ma);
    let ommean = pts_of(&xs, &mo);
    let aup = pts_of(&xs, &band_up(&ma, &sa));
    let alo = pts_of(&xs, &band_lo(&ma, &sa));
    let mup = pts_of(&xs, &band_up(&mo, &so));
    let mlo = pts_of(&xs, &band_lo(&mo, &so));
    let bands: Vec<(&[(f64, f64)], &[(f64, f64)], &str)> = vec![
        (&aup, &alo, "#0000ff"),
        (&mup, &mlo, "#ffa500"),
    ];
    let lines = vec![
        (amean.as_slice(), "#ff0000"),
        (ommean.as_slice(), "#00aaaa"),
    ];
    // 자바처럼 예측 결측 검정선은 밴드 뒤쪽에 둔다.
    let back = vec![(pred.as_slice(), "#000000")];
    fs::create_dir_all(Path::new(out_dir).join("plots")).ok();
    crate::plot_png::plot_png(&Path::new(out_dir).join("plots").join(format!("{}_omission.png", species)),
        &format!("Average Omission and Predicted Area for {}", species), species,
        "Cumulative threshold", "Fractional value", (min, max), (0.0, 1.0), &lines, &bands, &legend, &back);
    // ROC 플롯: x는 면적, y는 민감도.
    let sens: Vec<Vec<f64>> = om.iter().map(|o| o.iter().map(|v| 1.0 - v).collect()).collect();
    let (min2, max2) = (area[0][0], area[0][area[0].len() - 1]);
    let xs2 = linspace(min2, max2, 1001);
    let sens_i = transpose(&interp_cols(&area, &sens, &xs2));
    let (ms, ss) = mean_std_cols(&sens_i);
    // 자바 데이터셋 순서: 적색 평균 민감도, 청색 범위, 검정 무작위 대각선.
    let rand = vec![(min2, sens[0][0]), (max2, sens[0][sens[0].len() - 1])];
    let legend2 = vec![
        (format!("Mean (AUC = {:.3})", mean_auc), "#ff0000"),
        ("Mean +/- one stddev".to_string(), "#0000ff"),
        ("Random Prediction".to_string(), "#000000"),
    ];
    let smean = pts_of(&xs2, &ms);
    let sup = pts_of(&xs2, &band_up(&ms, &ss));
    let slo = pts_of(&xs2, &band_lo(&ms, &ss));
    let bands2: Vec<(&[(f64, f64)], &[(f64, f64)], &str)> = vec![(&sup, &slo, "#0000ff")];
    let lines2 = vec![(smean.as_slice(), "#ff0000")];
    // 자바처럼 무작위 대각선 검정선은 밴드 뒤쪽에 둔다.
    let back2 = vec![(rand.as_slice(), "#000000")];
    // 자바는 점의 실제 범위(면적·민감도 모두 0~1)로 축을 정한다.
    crate::plot_png::plot_png(&Path::new(out_dir).join("plots").join(format!("{}_roc.png", species)),
        &format!("Average Sensitivity vs. 1 - Specificity for {}", species), species,
        "1 - Specificity (Fractional Predicted Area)", "Sensitivity (1 - Omission Rate)", (0.0, 1.0), (0.0, 1.0), &lines2, &bands2, &legend2, &back2);
    let mut sec = String::from("<br><HR><H2>Analysis of omission/commission</H2>");
    sec.push_str(&format!("The following picture shows the {} omission rate and predicted area as a function of the cumulative threshold, averaged over the replicate runs.", lower));
    if omission_type == "Test" {
        sec.push_str("  The omission rate should be close to the predicted omission, because of the definition of the cumulative threshold.");
    }
    sec.push_str(&format!("<br><img src=\"plots/{}_omission.png\"><br>", species));
    sec.push_str(&format!("<br> The next picture is the receiver operating characteristic (ROC) curve for the same data, again averaged over the replicate runs.  Note that the specificity is defined using predicted area, rather than true commission (see the paper by Phillips, Anderson and Schapire cited on the help page for discussion of what this means).  The average {} AUC for the replicate runs is {:.3}, and the standard deviation is {:.3}.", lower, mean_auc, sd_auc));
    sec.push_str(&format!("<br><img src=\"plots/{}_roc.png\"><br>", species));
    sec
}

/// CRC32 표(자바 PNG 청크용).
fn crc_table() -> [u32; 256] {
    let mut t = [0u32; 256];
    for i in 0..256 {
        let mut c = i as u32;
        for _ in 0..8 { c = if c & 1 != 0 { 0xEDB88320 ^ (c >> 1) } else { c >> 1 }; }
        t[i] = c;
    }
    t
}

fn crc32(buf: &[u8]) -> u32 {
    let t = crc_table();
    let mut c = 0xFFFFFFFFu32;
    for &b in buf { c = t[((c ^ b as u32) & 0xff) as usize] ^ (c >> 8); }
    c ^ 0xFFFFFFFF
}

fn adler32(buf: &[u8]) -> u32 {
    let mut a = 1u32;
    let mut b = 0u32;
    for &x in buf { a = (a + x as u32) % 65521; b = (b + a) % 65521; }
    (b << 16) | a
}

/// 외부 의존성 없는 최소 PNG(무압축 스트림, 8비트 RGB).
pub(crate) fn png_write(path: &Path, w: usize, h: usize, rgb: &[u8]) {
    // 행마다 필터 바이트(0)를 앞에 붙인 원시 스트림을 만든다.
    let mut raw = Vec::with_capacity((1 + w * 3) * h);
    for r in 0..h {
        raw.push(0u8);
        raw.extend_from_slice(&rgb[r * w * 3..(r + 1) * w * 3]);
    }
    let mut data = Vec::new();
    data.push(0x78u8); data.push(0x01u8);
    let total = raw.len();
    let mut pos = 0;
    while pos < total {
        let take = (total - pos).min(65535);
        let last = pos + take >= total;
        data.push(if last { 1 } else { 0 });
        data.push((take & 0xff) as u8); data.push(((take >> 8) & 0xff) as u8);
        data.push((!take & 0xff) as u8); data.push(((!take >> 8) & 0xff) as u8);
        data.extend_from_slice(&raw[pos..pos + take]);
        pos += take;
    }
    let ad = adler32(&raw);
    data.push((ad >> 24) as u8); data.push((ad >> 16) as u8); data.push((ad >> 8) as u8); data.push(ad as u8);
    let mut file = Vec::new();
    file.extend_from_slice(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]);
    let chunk = |file: &mut Vec<u8>, kind: &[u8; 4], body: &[u8]| {
        file.extend_from_slice(&(body.len() as u32).to_be_bytes());
        file.extend_from_slice(kind);
        file.extend_from_slice(body);
        let mut crcin = Vec::with_capacity(kind.len() + body.len());
        crcin.extend_from_slice(kind);
        crcin.extend_from_slice(body);
        file.extend_from_slice(&crc32(&crcin).to_be_bytes());
    };
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&(w as u32).to_be_bytes());
    ihdr.extend_from_slice(&(h as u32).to_be_bytes());
    ihdr.push(8); ihdr.push(2); ihdr.push(0); ihdr.push(0); ihdr.push(0);
    chunk(&mut file, b"IHDR", &ihdr);
    chunk(&mut file, b"IDAT", &data);
    chunk(&mut file, b"IEND", &[]);
    fs::write(path, file).ok();
}

/// 자바 Runner의 투영 블록과 같다: 학습된 모델을 투영 폴더 레이어에 적용해
/// 예측·클램핑·신규성(MESS)·한계 변수 격자 asc와 점 겹침 그림, HTML 섹션을 쓴다.
/// 학습 데이터는 격자에 다시 넣지 않고 그림의 흰점으로만 겹친다.
pub fn write_projection(eng: &Engine, out_dir: &str, species: &str, projdir: &str,
    pres: &[(f64, f64)], test: &[(f64, f64)], html: bool) -> Result<(), String> {
    let names = eng.layer_names().to_vec();
    let mut pnames: Vec<String> = vec![];
    let mut pgrids: Vec<Grid> = vec![];
    if let Ok(entries) = std::fs::read_dir(projdir) {
        let mut paths: Vec<_> = entries.filter_map(|e| e.ok()).map(|e| e.path())
            .filter(|p| p.extension().map(|x| x == "asc").unwrap_or(false)).collect();
        paths.sort();
        for p in paths {
            pnames.push(p.file_stem().unwrap().to_string_lossy().to_string());
            if let Ok(g) = Grid::read_grid(&p.to_string_lossy(), -9999.0) { pgrids.push(g); }
        }
    }
    // 학습 레이어 이름 순서에 맞춰 투영 격자를 정렬한다.
    let mut aligned: Vec<Grid> = vec![];
    for n in &names {
        if let Some(k) = pnames.iter().position(|x| x == n) { aligned.push(pgrids[k].clone()); }
    }
    if aligned.len() != names.len() || aligned.is_empty() {
        return Err(format!("projection layers do not match the training layers ({} of {})", aligned.len(), names.len()));
    }
    let prefix = Path::new(projdir).file_name().unwrap().to_string_lossy().to_string();
    let src = &aligned[0];
    let header = format!("ncols {}\nnrows {}\nxllcorner {}\nyllcorner {}\ncellsize {}\nNODATA_value -9999\n",
        src.cols, src.rows, src.xmin, src.ymin, src.cell);
    let species_prefix = format!("{}_{}", species, prefix);
    let write_asc = |suffix: &str, vals: &[f64], fmt: &dyn Fn(f64) -> String| {
        let mut s = header.clone();
        for r in 0..src.rows {
            let line: Vec<String> = (0..src.cols).map(|c| fmt(vals[r * src.cols + c])).collect();
            s.push_str(&line.join(" "));
            s.push('\n');
        }
        crate::textio::write_crlf(Path::new(out_dir).join(format!("{}{}", species_prefix, suffix)), &s).ok();
    };
    let pred = eng.project(&aligned);
    write_asc(".asc", &pred, &|v| format!("{:.6}", v));
    let cl = eng.project_clamping(&aligned);
    write_asc("_clamping.asc", &cl, &|v| format!("{:.6}", v));
    let (sim, lim) = eng.mess(&aligned);
    write_asc("_novel.asc", &sim, &|v| format!("{:.6}", v));
    let limf: Vec<f64> = lim.iter().map(|&v| v as f64).collect();
    write_asc("_novel_limiting.asc", &limf, &|v| format!("{}", v));
    // 자바 makePicture: 투영 격자를 점 겹침 PNG로 그리고 종 페이지에 섹션을 붙인다.
    let plots = Path::new(out_dir).join("plots");
    fs::create_dir_all(&plots).ok();
    let mut gpred = Grid::new(src.xmin, src.ymin, src.cell, src.cols, src.rows);
    gpred.values.copy_from_slice(&pred);
    grid_png_pts(&plots.join(format!("{}_{}.png", species, prefix)), &gpred, 0.0, 1.0, pres, test);
    let mut gcl = Grid::new(src.xmin, src.ymin, src.cell, src.cols, src.rows);
    gcl.values.copy_from_slice(&cl);
    grid_png(&plots.join(format!("{}_{}_clamping.png", species, prefix)), &gcl, 0.0, 1.0);
    let dir_abs = std::fs::canonicalize(projdir).unwrap_or_else(|_| Path::new(projdir).to_path_buf())
        .to_string_lossy().to_string();
    // Windows의 확장 경로 접두사(\\?\)는 자바 getAbsolutePath에 없으므로 벗긴다.
    let dir_abs = dir_abs.strip_prefix("\\\\?\\").unwrap_or(&dir_abs).to_string();
    let png_main = format!("plots/{}_{}.png", species, prefix);
    let png_clamp = format!("plots/{}_{}_clamping.png", species, prefix);
    let restrict = if src.cols > 600 { " width=600" } else { "" };
    let mut section = String::new();
    section.push_str(&format!("This is the projection of the Maxent model for {} onto the environmental variables in {}.  Warmer colors show areas with better predicted conditions.  White dots show the presence locations used for training, while violet dots show test locations.  Click on the image for a full-size version.<br>", species, dir_abs));
    section.push_str(&format!("<br><a href = \"{}\"> <img src=\"{}\"{}></a><br>", png_main, png_main, restrict));
    section.push_str(&format!("The following picture shows where the prediction is most affected by variables being outside their training range, while projecting the Maxent model onto the environmental variables in {}.  The values shown in the picture give the absolute difference in predictions when using vs not using clamping.  (Clamping means that environmental variables and features are restricted to the range of values encountered during training.)  Warmer colors show areas where the treatment of variable values outside their training ranges is likely to have a large effect on predicted suitability.", dir_abs));
    section.push_str(&format!("<br><a href = \"{}\"> <img src=\"{}\"{}></a><br>", png_clamp, png_clamp, restrict));
    // 반복별 투영처럼 HTML이 필요 없는 호출은 페이지 쓰기를 건너뛴다.
    if html {
        let html_path = Path::new(out_dir).join(format!("{}.html", species));
        let mut html = fs::read_to_string(&html_path).unwrap_or_else(|_| {
            format!("<title>Maxent model for {}</title>\n<CENTER><H1>Maxent model for {}</H1></CENTER>\n", species, species)
        });
        // 자바는 "Pictures of the model" 섹션 뒤에 투영 그림을 붙이므로 반응곡선 앞에 삽입한다.
        let marker = "<br><HR><H2>Response curves</H2>";
        match html.find(marker) {
            Some(pos) => html.insert_str(pos, &section),
            None => html.push_str(&section),
        }
        crate::textio::write_crlf(&html_path, &html).ok();
    }
    Ok(())
}

/// 투영 반복 요약: 반복별 투영 격자(<종>_i.asc)를 디스크에서 읽어 avg·stddev·min·max·median
/// 격자와 PNG를 쓴다. 계산과 파일 이름은 학습 반복 요약과 같다.
pub fn write_projection_summary(out_dir: &str, species: &str, prefix: &str) {
    // 투영 파일은 <종>_<반복>_<폴더이름>.asc 접미사가 붙을 수 있으므로 숫자 부분만
    // 반복 번호로 읽고 경로는 그대로 모아 둔다.
    let mut files: Vec<(usize, std::path::PathBuf)> = std::fs::read_dir(out_dir).ok()
        .into_iter().flatten().filter_map(|e| e.ok()).map(|e| e.path())
        .filter(|p| p.extension().map(|x| x == "asc").unwrap_or(false))
        .filter_map(|p| {
            let stem = p.file_stem()?.to_string_lossy().to_string();
            let rest = stem.strip_prefix(&format!("{species}_"))?;
            let n = rest.split('_').next()?.parse::<usize>().ok()?;
            Some((n, p))
        }).collect();
    files.sort_by_key(|(n, _)| *n);
    if files.is_empty() { return; }
    let src = match Grid::read_grid(&files[0].1.to_string_lossy(), -9999.0) { Ok(g) => g, Err(_) => return };
    let ncell = src.cols * src.rows;
    let mut all: Vec<Vec<f64>> = vec![];
    for (_, p) in &files {
        if let Ok(g) = Grid::read_grid(&p.to_string_lossy(), -9999.0) { all.push(g.values); }
    }
    if all.is_empty() { return; }
    let mut avg = vec![-9999.0; ncell];
    let mut stddev = vec![-9999.0; ncell];
    let mut min = vec![-9999.0; ncell];
    let mut max = vec![-9999.0; ncell];
    let mut median = vec![-9999.0; ncell];
    for idx in 0..ncell {
        // 결측은 NaN이므로 걸러내고, 값이 없으면 그대로 둔다.
        let mut vals: Vec<f64> = all.iter().filter_map(|g| { let v = g[idx]; if v.is_nan() { None } else { Some(v) } }).collect();
        if vals.is_empty() { continue; }
        let mean: f64 = vals.iter().sum::<f64>() / vals.len() as f64;
        let var = vals.iter().map(|v| v * v).sum::<f64>() / vals.len() as f64 - mean * mean;
        avg[idx] = mean;
        stddev[idx] = if var > 0.0 { var.sqrt() } else { 0.0 };
        vals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        min[idx] = vals[0];
        max[idx] = vals[vals.len() - 1];
        median[idx] = if vals.len() % 2 == 0 { (vals[vals.len() / 2 - 1] + vals[vals.len() / 2]) / 2.0 } else { vals[vals.len() / 2] };
    }
    // 다른 투영 파일과 같이 폴더 이름이 종 이름 뒤에 오게 붙인다.
    let mut g = Grid::new(src.xmin, src.ymin, src.cell, src.cols, src.rows);
    for (name, vals) in [("avg", &avg), ("stddev", &stddev), ("min", &min), ("max", &max), ("median", &median)] {
        g.values.copy_from_slice(vals);
        g.write_asc(&Path::new(out_dir).join(format!("{}_{}_{}.asc", species, prefix, name)).to_string_lossy(), -9999.0).ok();
    }
    fs::create_dir_all(Path::new(out_dir).join("plots")).ok();
    for (name, vals) in [("avg", &avg), ("stddev", &stddev), ("min", &min), ("max", &max), ("median", &median)] {
        let mut gg = Grid::new(src.xmin, src.ymin, src.cell, src.cols, src.rows);
        gg.values.copy_from_slice(vals);
        grid_png(&Path::new(out_dir).join("plots").join(format!("{}_{}_{}.png", species, prefix, name)), &gg, 0.0, 1.0);
    }
}

/// 자바 ParamsPre.commandLine처럼 기본값과 다른 파라미터만 붙인 명령행 문구를 만든다.
pub fn command_line(samples: &str, layers: &str, out: &str, opts: &[String]) -> String {
    let mut s = format!("maxent -s {} -e {} -o {}", samples, layers, out);
    for o in opts { s.push(' '); s.push_str(o); }
    s
}

/// 값 0~1을 자바 Display.showColor의 정수 램프로 환산한다.
/// 자바는 (max-val)*1020/(max-min) 인덱스로 적색→황색→녹색→청록→청색을 만든다.
fn ramp(t: f64) -> (u8, u8, u8) {
    let t = t.max(0.0).min(1.0);
    let i = ((1.0 - t) * 1020.0) as i32;
    let red = if i < 256 { 255 } else if i > 510 { 0 } else { 510 - i };
    let green = if i < 256 { i } else if i < 765 { 255 } else { 1020 - i };
    let blue = if i < 510 { 0 } else if i < 765 { i - 510 } else { 255 };
    (red as u8, green as u8, blue as u8)
}

/// 격자 하나를 PNG로 그린다. 자바 MyPlot과 같이 결측은 검정이고 오른쪽에 세로 색바를 둔다.
pub(crate) fn grid_png(path: &Path, g: &Grid, lo: f64, hi: f64) {
    grid_png_pts(path, g, lo, hi, &[], &[]);
}

/// 자바 Display와 같은 격자 PNG: 검정 배경, 색 램프, 세로 색바, 그리고 학습 점(흰색)과
/// 테스트 점(보라색)을 9x9 정사각형으로 겹쳐 그린다. 점 반지름은 자바 sr 규칙을 따른다.
pub(crate) fn grid_png_pts(path: &Path, g: &Grid, lo: f64, hi: f64,
    pres: &[(f64, f64)], test: &[(f64, f64)]) {
    let span = (hi - lo).max(1e-12);
    let w = g.cols; let h = g.rows;
    let mut rgb = vec![0u8; w * h * 3]; // 검정 배경.
    for r in 0..h {
        for c in 0..w {
            let v = g.values[r * w + c];
            if v == -9999.0 { continue; }
            let (rr, gg, bb) = ramp(((v - lo) / span).max(0.0).min(1.0));
            let i = (r * w + c) * 3;
            rgb[i] = rr; rgb[i + 1] = gg; rgb[i + 2] = bb;
        }
    }
    // 자바 Display의 점 반지름 규칙.
    let mut sr = 7i32;
    if (h as i32) < 900 && (w as i32) < 900 && sr >= 5 && sr > 2 { sr -= 2; }
    if (h as i32) < 600 && (w as i32) < 600 && sr >= 5 && sr > 2 { sr -= 2; }
    if (h as i32) < 300 && (w as i32) < 300 && sr >= 5 && sr > 2 { sr -= 2; }
    if (h as i32) > 2000 || (w as i32) > 2000 { sr += 1; }
    if (h as i32) > 4000 || (w as i32) > 4000 { sr += 1; }
    let draw_pts = |pts: &[(f64, f64)], rgb: &mut Vec<u8>, color: (u8, u8, u8)| {
        for (x, y) in pts {
            let col = ((x - g.xmin) / g.cell).floor() as i64;
            let row = (g.rows as f64 - 1.0 - (y - g.ymin) / g.cell).floor() as i64;
            if col < 0 || row < 0 || col >= w as i64 || row >= h as i64 { continue; }
            for j in (-(sr as i64) + 1)..sr as i64 {
                for k in (-(sr as i64) + 1)..sr as i64 {
                    let rr = row + j; let cc = col + k;
                    if rr < 0 || cc < 0 || rr >= h as i64 || cc >= w as i64 { continue; }
                    let i = (rr as usize * w + cc as usize) * 3;
                    rgb[i] = color.0; rgb[i + 1] = color.1; rgb[i + 2] = color.2;
                }
            }
        }
    };
    // 자바는 점을 색바보다 먼저 그린다.
    draw_pts(pres, &mut rgb, (255, 255, 255));
    draw_pts(test, &mut rgb, (138, 43, 226));
    // 자바형 세로 색바: 오른쪽 끝 얇은 띠와 14개 눈금 라벨.
    let sx0 = w.saturating_sub(40); let sx1 = w.saturating_sub(28);
    // 작은 격자에서 top이 bot보다 커지지 않게 자른다(언더플로 방지).
    let top = ((h as f64 * 0.58) as usize).min(h.saturating_sub(1));
    let bot = h.saturating_sub(11).max(top);
    let labels = ["1", "0.92", "0.85", "0.77", "0.69", "0.62", "0.54", "0.46", "0.38", "0.31", "0.23", "0.15", "0.08", "0"];
    let nrows = bot.saturating_sub(top).max(1);
    for y in top..=bot {
        let frac = 1.0 - (y - top) as f64 / nrows as f64;
        let (rr, gg, bb) = ramp(frac.max(0.0).min(1.0));
        for x in sx0..=sx1 { let i = (y * w + x) * 3; rgb[i] = rr; rgb[i + 1] = gg; rgb[i + 2] = bb; }
    }
    for (i, lab) in labels.iter().enumerate() {
        let y = top + (bot - top) * i / (labels.len() - 1);
        let tw = lab.chars().count() * 6;
        crate::plot_png::draw_text(&mut rgb, w, h, sx0.saturating_sub(tw as usize + 4), y.saturating_sub(3), lab, (255, 255, 255));
    }
    png_write(path, w, h, &rgb);
}

/// 자바 Show -o가 쓰는 Dialog 폰트 글자 폭 실측 표(크기별).
fn dialog_char_width(c: char, size: i32) -> usize {
    let (digit, dot, plus, minus, e) = match size {
        24 => (13, 7, 14, 8, 16),
        18 => (10, 5, 11, 6, 12),
        _ => (6, 3, 6, 4, 6),
    };
    if c.is_ascii_digit() { digit }
    else if c == '.' { dot }
    else if c == '+' { plus }
    else if c == '-' { minus }
    else if c == 'E' { e }
    else { digit }
}

fn dialog_text_width(s: &str, size: i32) -> usize {
    s.chars().map(|c| dialog_char_width(c, size)).sum()
}

/// 자바 Display.makeLegend의 라벨 하나를 만든다. max<0.5면 과학표기 "0.#E0",
/// 아니면 값 크기에 따른 소수 자리수로 HALF_EVEN 반올림하고 끝 0을 버린다.
/// 비과학 분기의 반올림은 자바 NumberFormat과 같은 최단 자리열 기준이다.
fn legend_label(v: f64, sci: bool) -> String {
    if v.is_nan() { return "NaN".to_string(); }
    let exact = crate::extractor::exact_decimal(v);
    let neg = exact.starts_with('-');
    let body = if neg { &exact[1..] } else { exact.as_str() };
    if sci {
        // "0.#E0": 유효수 1자리 반올림, 지수는 부호를 필요할 때만 붙인다.
        let (int_part, frac_part) = match body.find('.') {
            Some(i) => (&body[..i], &body[i + 1..]),
            None => (body, ""),
        };
        let digits: String = int_part.chars().chain(frac_part.chars()).filter(|c| *c != '.').collect();
        let point = int_part.len() as i64; // 소수점의 자리 위치.
        // 첫 0이 아닌 자리로 지수를 구한다.
        let first_nz = digits.chars().position(|c| c != '0').unwrap_or(digits.len());
        let mut exp10: i64 = if first_nz == digits.len() {
            0 // 값이 0이면 지수도 0이다(자바 "0E0").
        } else if first_nz < point as usize {
            point as i64 - 1 // 소수점 앞 자리에서 반올림.
        } else {
            -(first_nz as i64 - point as i64 + 1) // 소수점 뒤 0 개수만큼 음의 지수.
        };
        // 유효수는 첫 0이 아닌 자리 한 자리(일의 자리)와 그 다음 자리(십분의
        // 자리)까지 남기고, 그 다음 자리부터가 버림 부분이다.
        let db = digits.as_bytes();
        let whole = db.get(first_nz).copied().unwrap_or(b'0');
        let tenth = db.get(first_nz + 1).copied().unwrap_or(b'0');
        let rest: String = digits.chars().skip(first_nz + 2).collect();
        // HALF_EVEN: 버린 부분이 정확히 절반이면 짝수로 맞춘다.
        let mut mant: Vec<u8> = vec![whole, tenth];
        let up;
        if rest.is_empty() { up = false; }
        else if rest.as_bytes()[0] > b'5' { up = true; }
        else if rest.as_bytes()[0] < b'5' { up = false; }
        else if rest.bytes().skip(1).any(|d| d != b'0') { up = true; }
        else { up = (mant.last().unwrap() - b'0') % 2 == 1; }
        if up {
            let mut carry = true;
            let mut i = mant.len();
            while carry && i > 0 {
                i -= 1;
                if mant[i] == b'9' { mant[i] = b'0'; } else { mant[i] += 1; carry = false; }
            }
            if carry { mant.insert(0, b'1'); }
        }
        // 유효수가 10을 넘으면 지수를 올리고 1로 되돌린다.
        if mant.len() >= 2 && mant[0] == b'1' && mant[1] == b'0' && mant.iter().skip(2).all(|&d| d == b'0') {
            exp10 += 1;
            mant = vec![b'1'];
        }
        // 끝 0을 버린다(적어도 한 자리는 남긴다).
        while mant.len() > 1 && *mant.last().unwrap() == b'0' { mant.pop(); }
        let int_str = String::from_utf8(vec![mant[0]]).unwrap_or_default();
        let frac_str = if mant.len() > 1 { String::from_utf8(mant[1..].to_vec()).unwrap_or_default() } else { String::new() };
        let mut out = String::new();
        if neg { out.push('-'); }
        out.push_str(&int_str);
        if !frac_str.is_empty() { out.push('.'); out.push_str(&frac_str); }
        out.push('E');
        if exp10 < 0 { out.push('-'); }
        out.push_str(&exp10.abs().to_string());
        out
    } else {
        let places = if v >= 1.0 { 1 } else if v >= 0.01 { 2 } else if v >= 0.001 { 3 }
            else if v > 0.0001 { 4 } else if v < 0.0 { 1 } else { 5 };
        // 자바 NumberFormat의 반올림: 최단 자리열과 플래그 기준. 음의 영 보존.
        crate::brt::format_java_decimal(v, places)
    }
}

/// 자바 Show -o: 격자 하나를 Display 평면 모드로 PNG로 그린다. min/max는 결측을
/// 제외한 셀 값에서 구하고 자바의 보정 규칙을 적용한다. 범례는 네 모서리 중 격자와
/// 겹침이 가장 작은 곳에 그리고, 글자 폭은 Dialog 폰트 실측 표를 쓴다. 글자 자체는
/// 자바 Dialog 대신 비트맵 글자로 그린다.
pub fn show_png(path: &Path, g: &Grid) {
    let w = g.cols; let h = g.rows;
    let mut rgb = vec![0u8; w * h * 3]; // 결측·배경은 검정.
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    for r in 0..h {
        for c in 0..w {
            if !g.has_data(r, c) { continue; }
            let v = g.values[r * w + c];
            if v < min { min = v; }
            if v > max { max = v; }
        }
    }
    if min > max { min = 0.0; max = 0.0; }
    // 자바 Display.makeImage의 평면 모드 보정.
    let mut num_categories = 14usize;
    if max == 100.0 && min >= 0.0 && min < 0.00001 { min = 0.00001; }
    if min > 0.0 && max / min > 1e15 { min = max / 1e15; }
    if min >= 0.0 && min <= 0.1 && max >= 0.7 && max <= 1.0 {
        min = 0.0; max = 1.0; num_categories = 11;
    }
    let span = max - min;
    for r in 0..h {
        for c in 0..w {
            if !g.has_data(r, c) { continue; }
            let v = g.values[r * w + c];
            let t = ((v - min) / span).max(0.0).min(1.0);
            let (rr, gg, bb) = ramp(t);
            let i = (r * w + c) * 3;
            rgb[i] = rr; rgb[i + 1] = gg; rgb[i + 2] = bb;
        }
    }
    // 범례 값과 라벨.
    let mut num = num_categories;
    let mut vals: Vec<f64> = (0..num).map(|i| max - i as f64 * span / (num - 1) as f64).collect();
    if num >= 2 && vals[num - 1] < 0.01 && vals[num - 2] > 1.0 { vals[num - 1] = 0.0; }
    if min == max { num = 1; vals = vec![min]; }
    let font_size = if h > 2000 || w > 2000 { 24 } else if h > 1000 || w > 1000 { 18 } else { 11 };
    // 자바 height = fm.getHeight()+2: Dialog 11/18/24의 높이는 16/26/34다.
    let height = match font_size { 24 => 36, 18 => 28, _ => 18 };
    let sci = max < 0.5;
    let labels: Vec<String> = vals.iter().map(|&v| legend_label(v, sci)).collect();
    let legend_width = labels.iter().map(|l| dialog_text_width(l, font_size)).max().unwrap_or(0);
    let bw = (legend_width + 6 + 2 * height) as i64;
    let bh = ((num + 2) * height) as i64;
    // 네 모서리(아래왼쪽·아래오른쪽·위오른쪽·위왼쪽) 겹침을 세어 가장 작은 곳에 둔다.
    // 동률이면 먼저 찾은 모서리를 쓴다(자바는 작은 쪽만 교체한다).
    let corners = [
        (0i64, 0i64),
        (w as i64 - bw, 0),
        (w as i64 - bw, h as i64 - bh),
        (0, h as i64 - bh),
    ];
    let mut best = (i64::MAX, corners[0].0, corners[0].1);
    for &(llx, lly) in corners.iter() {
        let mut cnt = 0i64;
        for y in lly..lly + bh {
            for x in llx..llx + bw {
                let row = h as i64 - y;
                let i = row * w as i64 + x;
                if i >= 0 && i < (w * h) as i64 && rgb[i as usize * 3] != 0 { cnt += 1; }
            }
        }
        if cnt < best.0 { best = (cnt, llx, lly); }
    }
    let (x_offset, y_offset) = (best.1, best.2);
    for i in 0..num {
        let y = h as i64 - (num - i + 1) as i64 * height as i64 - y_offset;
        let t = ((vals[i] - min) / span).max(0.0).min(1.0);
        let (rr, gg, bb) = ramp(t);
        // 스와치는 (xOffset+4, y)에서 height x height 정사각형.
        for dy in 0..height as i64 {
            for dx in 0..height as i64 {
                let px = x_offset + 4 + dx;
                let py = y + dy;
                if px < 0 || py < 0 || px >= w as i64 || py >= h as i64 { continue; }
                let j = (py as usize * w + px as usize) * 3;
                rgb[j] = rr; rgb[j + 1] = gg; rgb[j + 2] = bb;
            }
        }
        // 라벨은 자바처럼 흰색으로, 스와치 중앙에 놓는다.
        let tx = x_offset + 6 + height as i64;
        let ty = y + (height as i64 - 5) / 2;
        if tx >= 0 && ty >= 0 && (tx as usize) < w && (ty as usize) < h {
            crate::plot_png::draw_text(&mut rgb, w, h, tx as usize, ty as usize, &labels[i], (255, 255, 255));
        }
    }
    png_write(path, w, h, &rgb);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 실제 결과 폴더에 요약 격자가 없으면 지금 만들어 확인한다.
    #[test]
    fn 투영_요약_결과_폴더() {
        let dir = "D:\\Py_code\\TEST\\REA_ArcMAP\\03.Result\\GISS-E2-1-G\\SSP126\\2021-2040";
        if !std::path::Path::new(dir).exists() { return; }
        write_projection_summary(dir, "Kaloula_borealis", "2021-2040");
        assert!(std::path::Path::new(dir).join("Kaloula_borealis_2021-2040_avg.asc").exists());
    }

    #[test]
    fn 범례_라벨_자바_대조() {
        // 자바 실측: min=0 max=16.104169845581055, 14개 라벨.
        let max = 16.104169845581055;
        let expect = ["16.1", "14.9", "13.6", "12.4", "11.1", "9.9", "8.7", "7.4",
            "6.2", "5", "3.7", "2.5", "1.2", "0"];
        for (i, e) in expect.iter().enumerate() {
            let v = max - i as f64 * max / 13.0;
            assert_eq!(legend_label(v, false), *e, "라벨 {}", i);
        }
        // 과학표기 "0.#E0" 실측.
        assert_eq!(legend_label(0.0012, true), "1.2E-3");
        assert_eq!(legend_label(0.0005, true), "5E-4");
        assert_eq!(legend_label(0.3, true), "3E-1");
        assert_eq!(legend_label(0.0499, true), "5E-2");
        assert_eq!(legend_label(0.0, true), "0E0");
        assert_eq!(legend_label(-0.0012, true), "-1.2E-3");
        assert_eq!(legend_label(9.99, true), "1E1");
        // 반올림은 정확한 이진값 기준: 4.955는 1자리에서 5, 0.125는 정확히
        // 절반이라 짝수 0.12, 2.675는 1자리에서 2.7.
        assert_eq!(legend_label(4.955, false), "5");
        assert_eq!(legend_label(0.125, false), "0.12");
        assert_eq!(legend_label(2.675, false), "2.7");
    }

    #[test]
    fn 순열_중요도_정규화와_결정성() {
        // 존재 3행 + 배경 3행, 변수 2개. 첫 변수는 평가에 쓰이고 둘째는 상수라
        // 순열해도 모델이 무신호라 중요도가 0이어야 한다.
        let allvals = vec![
            vec![1.0, 5.0],
            vec![2.0, 5.0],
            vec![3.0, 5.0],
            vec![4.0, 5.0],
            vec![5.0, 5.0],
            vec![6.0, 5.0],
        ];
        let eval = |v: &[f64]| v[0];
        let auc = |p: &[f64], b: &[f64]| crate::tools::auc(p, b);
        let a = permutation_importance(&allvals, 3, 2, &eval, &auc);
        let b = permutation_importance(&allvals, 3, 2, &eval, &auc);
        assert_eq!(a.len(), 2);
        assert_eq!(a, b, "고정 시드라 같은 입력은 같은 결과");
        for v in &a { assert!(*v >= 0.0, "음수 중요도 {}", v); }
        let tot: f64 = a.iter().sum();
        assert!(tot == 100.0 || tot == 0.0, "합이 100 또는 0이어야 한다: {}", tot);
        assert!(a[1].abs() < 1e-9, "상수 변수 중요도 {}", a[1]);
    }
}
