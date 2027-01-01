//! 원본 MaxEnt 학습·예측 파이프라인을 대응하는 엔진.

use crate::features::{Feature, Kind};
use crate::fdlibm::JavaFloat;
use crate::grid::Grid;
use crate::random::JRandom;
use crate::samples::Sample;
use crate::sequential::Sequential;
use crate::space::{Gen, Space};
use std::collections::HashSet;

pub struct Engine {
    names: Vec<String>,
    // 반복 스레드가 함께 읽는 격자. 학습 중 바뀌지 않으므로 공유한다.
    grids: std::sync::Arc<Vec<Grid>>,
    cat: HashSet<String>,
    space: Option<Space>,
    lp_norm: f64,
    classes: String,
    // 자바 polyhedral 파라미터: 켜면 이차 특성 뒤에 다각형 특성을 더한다.
    polyhedral: bool,
    // 자바 allowpartialdata: 일부 변수가 결측인 표본을 학습에 남길지.
    allowpartialdata: bool,
    rng: JRandom,
    max_iterations: usize,
    convergence: f64,
    iterations: usize,
    // 잠키프가 재사용하는 준비된 표본과 점 행렬(레이어 × 점).
    prep_samples: Vec<Sample>,
    prep_pts: Vec<Vec<f64>>,
    // GUI 취소 플래그와 진행(반복) 카운터.
    cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
    progress_arc: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    // 코어별 진행 슬롯. 멀티코어에서 코어만큼 진행 줄을 그리는 데 쓴다.
    slots: Option<std::sync::Arc<Vec<std::sync::atomic::AtomicUsize>>>,
    slot: usize,
    // 진행 라벨에 싣는 상세 문구(변수·이득 등). 자바 진행 대화상자 문구 대용.
    msg: std::sync::Arc<std::sync::Mutex<String>>,
    // 진행 카운터에 싣는 반복 번호(기본 모델 0, 반복 모델은 1부터).
    rep_index: usize,
    // 진행 단계(0=준비·배경, 1=적합, 2=잭나이프). 슬롯 값의 가운데 자리에 실려 라벨 문구를 고른다.
    stage: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    // 출력 형식(cloglog/logistic/raw/cumulative)과 로지스틱 변환용 기본 출현율.
    output_format: String,
    default_prevalence: f64,
    // 누적 형식용 배경 점 밀도와 그 개수. 자바 raw2cum 인덱스의 기반이다.
    bg_densities: Vec<f64>,
    nb_bg: usize,
    // 누적 보간에 쓰는 정렬된 원시값과 누적 백분위(자바 raw2cum).
    cum_raw: Vec<f64>,
    cum_vals: Vec<f64>,
    // 반복 분석: 반복 수와 종류(crossvalidate/bootstrap/subsample).
    replicates: usize,
    replicatetype: String,
    // 자바 Params.verbose: 켜면 학습 진단을 maxent.log에 남긴다.
    verbose: bool,
    // 자바 theSpecies: 로그의 "{종}: " 줄에 쓴다.
    species: String,
    // 자바 autoSetBeta가 찍는 정규화 값 문구(소수 3자리). HTML 설정 줄에 쓴다.
    reg_values: std::sync::Mutex<String>,
}

/// 반복별 잭나이프 한 건: 이득·테스트 이득·테스트 AUC(각 2n)와 전체 모델의 세 값.
pub type JkOne = (Vec<f64>, Vec<f64>, Vec<f64>, f64, f64, f64);

/// build_and_train이 반환하는 학습 결과: 공간과 정규화 이득, 반복 수.
pub struct TrainedSpace {
    pub space: Space,
    pub lp_norm: f64,
    pub iterations: usize,
}

impl Engine {
    pub fn new(names: Vec<String>, grids: Vec<Grid>, cat: HashSet<String>) -> Engine {
        Engine::new_shared(names, std::sync::Arc::new(grids), cat)
    }

    /// 반복 스레드와 격자를 공유해 만든다. 격자는 읽기 전용이라 복사하지 않는다.
    pub fn new_shared(names: Vec<String>, grids: std::sync::Arc<Vec<Grid>>, cat: HashSet<String>) -> Engine {
        // 자바 Runner는 Utils.generator = new Random(0) (randomseed=false 기본값)로 시작한다.
        Engine {
            names, grids, cat, space: None, lp_norm: 0.0, classes: "lqph".into(),
            polyhedral: false,
            allowpartialdata: false,
            rng: JRandom::new(0), max_iterations: 500, convergence: 1e-5,
            iterations: 0, prep_samples: vec![], prep_pts: vec![],
            cancel: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            progress_arc: std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            slots: None, slot: 0,
            msg: std::sync::Arc::new(std::sync::Mutex::new(String::new())),
            rep_index: 0,
            stage: std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            output_format: "cloglog".into(), default_prevalence: 0.5,
            bg_densities: vec![], nb_bg: 0, cum_raw: vec![], cum_vals: vec![],
            replicates: 1, replicatetype: "crossvalidate".into(),
            verbose: false,
            species: String::new(),
            reg_values: std::sync::Mutex::new(String::new()),
        }
    }

    /// 이미 학습된 모델(lambdas 파일)을 복원한다. 학습 없이 투영만 할 때 쓴다.
    /// prep_pts는 학습 격자에서 표본 위치별로 뽑은 레이어 값(변수 × 점)으로 MESS가 쓴다.
    pub fn from_lambdas(names: Vec<String>, grids: std::sync::Arc<Vec<Grid>>, cat: HashSet<String>,
        lam: &crate::brt::Lambdas, prep_pts: Vec<Vec<f64>>) -> Engine {
        let mut eng = Engine::new_shared(names, grids.clone(), cat);
        let idx = |n: &str| eng.names.iter().position(|x| x == n).unwrap_or(0);
        let layer = |n: &str| Feature::layer_ref(n, idx(n));
        let clamped = |n: &str| {
            let (lo, hi) = lam.clamp_ranges.get(n).copied()
                .unwrap_or((f64::NEG_INFINITY, f64::INFINITY));
            Feature::clamped(layer(n), lo, hi)
        };
        // lambdas의 특성 행을 학습 때와 같은 특성 체인으로 되살린다.
        let mut feats: Vec<Feature> = vec![];
        for p in &lam.feats {
            // 학습된 특성들은 모두 클램프된 기저를 쓰므로 복원도 클램프 범위로 감싼다.
            let inner = match &p.kind {
                crate::brt::PKind::Linear(n) => clamped(n),
                crate::brt::PKind::Square(n) => Feature::square(clamped(n)),
                crate::brt::PKind::Polyhedral(n) => Feature::polyhedral(clamped(n)),
                crate::brt::PKind::Product(a, b) => Feature::product(clamped(a), clamped(b)),
                crate::brt::PKind::Binary(n, v) => Feature::binary(clamped(n), *v),
                crate::brt::PKind::Threshold(n, v) => Feature::threshold(clamped(n), *v),
                crate::brt::PKind::Hinge(n, mn, mx) => Feature::hinge(clamped(n), *mn, *mx),
                crate::brt::PKind::RevHinge(n, mn, mx) => Feature::hinge(Feature::rev(clamped(n)), *mn, *mx),
            };
            let mut f = if p.wrapped { Feature::scaled_manual(inner, p.min, p.max) } else { inner };
            f.lambda = p.lambda;
            feats.push(f);
        }
        // 학습 밀도를 같은 점 값에서 다시 계산해 엔트로피와 누적 형식이 같은 값을 쓰게 한다.
        let n_points = prep_pts.first().map(|v| v.len()).unwrap_or(0);
        let mut lp = vec![0.0; n_points];
        for i in 0..n_points {
            let vals: Vec<f64> = (0..eng.names.len()).map(|j| prep_pts[j][i]).collect();
            let mut s = 0.0;
            for f in feats.iter() { if f.lambda != 0.0 { s += f.lambda * f.eval_vals(&vals); } }
            lp[i] = s;
        }
        // 학습 밀도는 정규화 전 값(exp(lp-lp_norm))을 그대로 저장하고, 엔트로피는
        // 쓸 때 density_norm으로 나눈다. 복원도 같은 방식을 쓴다.
        let mut density = vec![0.0; n_points];
        for i in 0..n_points {
            density[i] = (lp[i] - lam.lp_norm).jexp();
        }
        eng.space = Some(Space {
            samples: vec![], num_samples: 0, num_points: n_points,
            features: feats, gens: vec![], density, lp,
            lp_norm: lam.lp_norm, density_norm: lam.density_norm,
            entropy: lam.entropy, grids, xmat: vec![], min_deviation: 0.001,
        });
        eng.lp_norm = lam.lp_norm;
        eng.prep_pts = prep_pts;
        eng
    }

    /// 자바 Params.verbose 설정. 켜면 학습 진단을 maxent.log에 남긴다.
    pub fn set_verbose(&mut self, v: bool) { self.verbose = v; }
    /// 자바 theSpecies 설정. 로그의 "{종}: " 줄에 쓴다.
    pub fn set_species(&mut self, s: &str) { self.species = s.to_string(); }

    /// 취소 플래그를 세우면 다음 반복에서 학습이 멈춘다.
    pub fn cancel(&self) { self.cancel.store(true, std::sync::atomic::Ordering::Relaxed); }
    /// 진행(완료 반복) 카운터.
    pub fn progress(&self) -> usize { self.progress_arc.load(std::sync::atomic::Ordering::Relaxed) }
    /// 자바 Utils.generator처럼 엔진 난수 하나를 뽑는다.
    pub fn draw_double(&mut self) -> f64 { self.rng.next_double() }

    /// 자바 Runner의 테스트 분할과 같다: 심드 11111로 표본의 randomtestpoints%를 뺀다.
    pub fn test_split(points: &[(f64, f64)], randomtestpoints: usize) -> Vec<(f64, f64)> {
        let mut split_eng = Engine::new(vec![], vec![], HashSet::new());
        split_eng.set_random_seed(11111);
        let mut pts: Vec<(f64, f64)> = points.to_vec();
        let mut test = vec![];
        if randomtestpoints > 0 {
            let to_remove = randomtestpoints * pts.len() / 100;
            for _ in 0..to_remove {
                if pts.is_empty() { break; }
                let sel = (split_eng.draw_double() * pts.len() as f64) as usize;
                test.push(pts.remove(sel));
            }
        }
        test
    }
    /// GUI가 공유하는 취소·진행 플래그를 엔진에 붙인다.
    pub fn attach_cancel(&mut self, c: std::sync::Arc<std::sync::atomic::AtomicBool>) { self.cancel = c; }
    pub fn attach_progress(&mut self, p: std::sync::Arc<std::sync::atomic::AtomicUsize>) { self.progress_arc = p; }
    /// 코어별 진행 슬롯과 이 스레드가 쓸 줄 번호를 붙인다.
    pub fn attach_slots(&mut self, slots: std::sync::Arc<Vec<std::sync::atomic::AtomicUsize>>, idx: usize) {
        self.slots = Some(slots); self.slot = idx;
    }
    /// GUI가 공유하는 진행 상세 문구를 엔진에 붙인다.
    pub fn attach_msg(&mut self, m: std::sync::Arc<std::sync::Mutex<String>>) { self.msg = m; }
    /// 진행 라벨에 싣을 상세 문구를 남긴다.
    fn note(&self, s: String) { if let Ok(mut g) = self.msg.lock() { *g = s; } }
    /// 진행 카운터에 싣을 반복 번호를 정한다(반복 분석에서 사용).
    pub fn set_rep_index(&mut self, r: usize) { self.rep_index = r; }
    /// 이 반복의 학습이 끝났음을 알린다(진행 바를 100%로).
    /// 슬롯 값은 반복 번호(10^9 자리)·단계(10^6 자리)·회차로 인코딩한다.
    pub fn mark_done(&self) {
        let st = self.stage.load(std::sync::atomic::Ordering::Relaxed);
        let v = self.rep_index * 1_000_000_000 + st * 1_000_000 + self.max_iterations;
        self.progress_arc.store(v, std::sync::atomic::Ordering::Relaxed);
        if let Some(sl) = &self.slots { if let Some(s) = sl.get(self.slot) { s.store(v, std::sync::atomic::Ordering::Relaxed); } }
    }
    /// 진행 단계를 바꾼다(0=준비·배경, 1=적합, 2=잭나이프). 라벨 문구를 고르는 데 쓰인다.
    pub fn set_stage(&self, s: usize) { self.stage.store(s, std::sync::atomic::Ordering::Relaxed); }

    pub fn iterations(&self) -> usize { self.iterations }
    pub fn layer_names(&self) -> &[String] { &self.names }

    /// 자바 autoSetBeta가 만든 정규화 값 문구.
    pub fn reg_values(&self) -> String { self.reg_values.lock().unwrap().clone() }

    /// 자바 Params.layerTypes: 범주형이면 "Categorical", 아니면 "Continuous".
    pub fn layer_types(&self) -> Vec<String> {
        self.names.iter().map(|n| {
            if self.cat.contains(n) { "Categorical".to_string() } else { "Continuous".to_string() }
        }).collect()
    }

    pub fn set_classes(&mut self, c: &str) { self.classes = c.to_string(); }
    pub fn set_polyhedral(&mut self, v: bool) { self.polyhedral = v; }
    pub fn set_allowpartialdata(&mut self, v: bool) { self.allowpartialdata = v; }
    pub fn set_max_iterations(&mut self, m: usize) { self.max_iterations = m; }
    pub fn set_convergence(&mut self, c: f64) { self.convergence = c; }
    /// 원본 randomseed와 같이 학습 난수 생성기의 초기 상태를 바꾼다.
    pub fn set_random_seed(&mut self, s: i64) { self.rng = JRandom::from_state(s); }
    /// 출력 형식(cloglog/logistic/raw/cumulative). 원본 parameters의 outputFormat과 같다.
    pub fn set_output_format(&mut self, f: &str) { self.output_format = f.to_lowercase(); }
    /// 로지스틱 변환에 쓰는 기본 출현율. 원본 defaultprevalence와 같다.
    pub fn set_default_prevalence(&mut self, p: f64) { self.default_prevalence = p; }
    /// 반복 수와 종류(crossvalidate/bootstrap/subsample). 원본 replicates·replicatetype과 같다.
    pub fn set_replicates(&mut self, n: usize, kind: &str) {
        self.replicates = n;
        self.replicatetype = kind.to_lowercase();
    }
    /// 현재 난수 상태. 반복 사이에 자바 Utils.generator처럼 상태를 넘긴다.
    pub fn rng_state(&self) -> i64 { self.rng.state() }
    /// 난수 상태를 복원한다.
    pub fn set_rng_state(&mut self, s: i64) { self.rng = JRandom::from_state(s); }

    /// fit의 난수 소비 부분만 돌린다: 배경 해시 난수와 결측 대체 난수.
    /// 반복 시작 상태를 순서대로 이어가는 데 쓰며, 학습 자체는 하지 않는다.
    pub fn walk_rng(&mut self, pres: &[(f64, f64)], bg: &[(f64, f64)]) {
        let n_layers = self.names.len();
        let mut samples: Vec<std::collections::HashMap<String, f64>> = vec![];
        for (x, y) in pres {
            let mut vals = std::collections::HashMap::new();
            let mut ok = true;
            for (vi, name) in self.names.iter().enumerate() {
                let v = self.grids[vi].sample(*x, *y);
                if v.is_nan() { ok = false; break; }
                vals.insert(name.clone(), v);
            }
            if ok { samples.push(vals); }
        }
        let nb = bg.len();
        let mut bg_vals: Vec<Vec<f64>> = vec![vec![0.0; nb]; n_layers];
        for (i, (x, y)) in bg.iter().enumerate() {
            for vi in 0..n_layers { bg_vals[vi][i] = self.grids[vi].sample(*x, *y); }
        }
        let rnd: Vec<f64> = (0..n_layers).map(|_| self.rng.next_double()).collect();
        let mut bg_hash: Vec<f64> = (0..nb)
            .map(|i| { let mut r = 0.0; for j in 0..n_layers { r += rnd[j] * bg_vals[j][i]; } r })
            .collect();
        bg_hash.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let mut add_idx: Vec<usize> = vec![];
        for (si, vals) in samples.iter().enumerate() {
            let mut r = 0.0;
            for j in 0..n_layers {
                if let Some(v) = vals.get(&self.names[j]) {
                    if !v.is_nan() { r += rnd[j] * *v; }
                }
            }
            if bg_hash.binary_search_by(|x| x.partial_cmp(&r).unwrap_or(std::cmp::Ordering::Equal)).is_err() {
                add_idx.push(si);
            }
        }
        for j in 0..n_layers {
            let name = self.names[j].clone();
            let avail: Vec<f64> = add_idx.iter()
                .filter_map(|&si| samples[si].get(&name).copied())
                .filter(|v| !v.is_nan())
                .collect();
            if avail.is_empty() && !add_idx.is_empty() { return; }
            for &si in add_idx.iter() {
                let v = samples[si].get(&name).copied().unwrap_or(f64::NAN);
                if v.is_nan() {
                    let _ = self.rng.next_int(avail.len() as i32);
                }
            }
        }
    }

    /// 자바 SampleSet.splitForCV·replicate와 동일한 분할을 만든다.
    /// 반환은 (학습 인덱스, 시험 인덱스)의 반복별 목록이다. 난수는 엔진 생성기를 쓴다.
    pub fn replicate_splits(&mut self, n_samples: usize) -> Vec<(Vec<usize>, Vec<usize>)> {
        let n = self.replicates.max(1);
        let all: Vec<usize> = (0..n_samples).collect();
        match self.replicatetype.as_str() {
            "bootstrap" => {
                // 자바 replicate(bootstrap=true): 반복마다 nextInt로 복원 추출.
                let mut out = Vec::with_capacity(n);
                for _ in 0..n {
                    let train: Vec<usize> = (0..n_samples)
                        .map(|_| self.rng.next_int(n_samples as i32) as usize)
                        .collect();
                    out.push((train, vec![]));
                }
                out
            }
            "subsample" => {
                // 자바 replicate(bootstrap=false)는 반복마다 원본 전체를 그대로 학습에 쓴다.
                (0..n).map(|_| (all.clone(), vec![])).collect()
            }
            _ => {
                // 자바 splitForCV: 난수 순열 후 order[k] % num 로 폴드를 나눈다.
                // 순열은 자바 SampleSet.randomPermutation처럼 DoubleIndexSort로 만든다.
                let rnd: Vec<f64> = (0..n_samples).map(|_| self.rng.next_double()).collect();
                let order = crate::sorts::DoubleIndexSort::sort(&rnd);
                let mut train = vec![Vec::new(); n];
                let mut test = vec![Vec::new(); n];
                // 자바: 각 표본 k에 대해 fold = order[k] % num, 표본 k를 그 폴드 시험으로.
                for k in 0..n_samples {
                    let fold = order[k] % n;
                    test[fold].push(k);
                    for j in 0..n { if j != fold { train[j].push(k); } }
                }
                (0..n).map(|j| (train[j].clone(), test[j].clone())).collect()
            }
        }
    }

    /// 자바 Project.interpolateCumulative: 원시값을 배경 밀도 누적 백분위로 보간한다.
    pub fn interp_cumulative(&self, t: f64) -> f64 {
        let raw = &self.cum_raw;
        let cum = &self.cum_vals;
        if raw.is_empty() { return t; }
        match raw.binary_search_by(|x| x.partial_cmp(&t).unwrap_or(std::cmp::Ordering::Equal)) {
            Ok(i) => cum[i],
            Err(i) => {
                if i == 0 { return (t / raw[0]) * cum[0]; }
                if i == raw.len() { return cum[raw.len() - 1]; }
                let frac = (t - raw[i - 1]) / (raw[i] - raw[i - 1]);
                cum[i - 1] + frac * (cum[i] - cum[i - 1])
            }
        }
    }

    /// 원본 Extractor.readSamples와 동일하게 격자 전체 유효 셀을 행 우선으로 훑어
    /// java.util.Random(0) 저수지 표본으로 maximumbackground 개의 배경점을 고른다.
    pub fn select_background(&mut self, n_bg: usize) -> Vec<(f64, f64)> {
        self.select_background_skip(n_bg, &[])
    }

    /// 자바는 저수위 표본이 학습 표본 셀과 겹치지 않도록 한다. skip은 배제할 점 목록이다.
    pub fn select_background_skip(&mut self, n_bg: usize, skip: &[(f64, f64)]) -> Vec<(f64, f64)> {
        self.set_stage(0);
        self.note("배경 점 선택 중".to_string());
        crate::log::report_doing("Extracting random background and sample data");
        let src = self.grids[0].clone();
        let skip_cells: Vec<(i64, i64)> = skip.iter().map(|(x, y)| {
            let c = ((x - src.xmin) / src.cell).floor() as i64;
            let r = src.rows as i64 - 1 - ((y - src.ymin) / src.cell).floor() as i64;
            (r, c)
        }).collect();
        let mut bg: Vec<(f64, f64)> = vec![];
        let mut seen: u64 = 0;
        for r in 0..src.rows {
            for c in 0..src.cols {
                let mut ok = true;
                for g in self.grids.iter() {
                    if g.at(r, c).is_nan() { ok = false; break; }
                }
                if !ok { continue; }
                if skip_cells.contains(&(r as i64, c as i64)) { continue; }
                seen += 1;
                let x = src.xmin + (c as f64 + 0.5) * src.cell;
                let y = src.ymin + (src.rows as f64 - r as f64 - 0.5) * src.cell;
                if bg.len() < n_bg {
                    bg.push((x, y));
                } else {
                    let rnd = if seen < i32::MAX as u64 {
                        self.rng.next_int(seen as i32)
                    } else {
                        (self.rng.next_long() % seen as i64) as i32
                    };
                    if rnd >= 0 && (rnd as usize) < n_bg {
                        bg[rnd as usize] = (x, y);
                    }
                }
            }
        }
        crate::log::echoln(&format!("{} points with values for all grids", seen));
        bg
    }

    /// 원본 Runner.featuresWithSamples + makeFeatures + autoSetBeta + autoSetActive +
    /// FeaturedSpace + Sequential을 순서대로 수행한다.
    /// `pres`는 표본 파일의 출현점, `bg`는 select_background가 고른 배경점이다.
    /// 출현 표본을 격자 값으로 뽑는다. 원본 Extractor.extractSample은
    /// allowpartialdata=false일 때 하나라도 결측인 표본을 제거한다.
    fn extract_samples(&self, pres: &[(f64, f64)]) -> Vec<Sample> {
        let n_layers = self.names.len();
        let mut samples: Vec<Sample> = vec![];
        for (i, (x, y)) in pres.iter().enumerate() {
            let mut vals = std::collections::HashMap::new();
            let mut cntmissing = 0;
            for (vi, name) in self.names.iter().enumerate() {
                let v = self.grids[vi].sample(*x, *y);
                if v.is_nan() { cntmissing += 1; }
                vals.insert(name.clone(), v);
            }
            if cntmissing < n_layers && (cntmissing == 0 || self.allowpartialdata) {
                samples.push(Sample { point: i, lon: *x, lat: *y, vals });
            }
        }
        samples
    }

    /// 배경점과 추가 표본으로 학습 점 집합을 만든다. 원본 Runner.featuresWithSamples는
    /// 난수 가중 해시로 배경에 없는 표본 조합을 찾아 배경점 뒤에 덧붙인다.
    fn build_pts(&mut self, samples: &[Sample], bg: &[(f64, f64)]) -> Vec<Vec<f64>> {
        let n_layers = self.names.len();
        // 2. 배경점 값(격자값)
        let nb = bg.len();
        let mut bg_vals: Vec<Vec<f64>> = vec![vec![0.0; nb]; n_layers];
        for (i, (x, y)) in bg.iter().enumerate() {
            for vi in 0..n_layers {
                bg_vals[vi][i] = self.grids[vi].sample(*x, *y);
            }
        }
        // 3. 난수 가중 해시로 배경에 없는 표본 조합을 찾아 덧붙인다.
        let rnd: Vec<f64> = (0..n_layers).map(|_| self.rng.next_double()).collect();
        let mut bg_hash: Vec<f64> = (0..nb)
            .map(|i| {
                let mut r = 0.0;
                for j in 0..n_layers { r += rnd[j] * bg_vals[j][i]; }
                r
            })
            .collect();
        bg_hash.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let mut add_idx: Vec<usize> = vec![];
        for (si, s) in samples.iter().enumerate() {
            let mut r = 0.0;
            for j in 0..n_layers {
                if let Some(v) = s.vals.get(&self.names[j]) {
                    if !v.is_nan() { r += rnd[j] * *v; }
                }
            }
            if bg_hash.binary_search_by(|x| x.partial_cmp(&r).unwrap_or(std::cmp::Ordering::Equal)).is_err() {
                add_idx.push(si);
            }
        }
        let n_points = nb + add_idx.len();
        let mut pts: Vec<Vec<f64>> = vec![vec![0.0; n_points]; n_layers];
        for j in 0..n_layers {
            for i in 0..nb { pts[j][i] = bg_vals[j][i]; }
            let name = self.names[j].clone();
            let avail: Vec<f64> = add_idx.iter()
                .filter_map(|&si| samples[si].vals.get(&name).copied())
                .filter(|v| !v.is_nan())
                .collect();
            if avail.is_empty() && !add_idx.is_empty() {
                // 원본 featuresWithSamples는 해당 변수에 값이 전혀 없으면 종을 건너뛴다.
                return vec![];
            }
            for (k, &si) in add_idx.iter().enumerate() {
                let v = samples[si].vals.get(&name).copied().unwrap_or(f64::NAN);
                pts[j][nb + k] = if !v.is_nan() {
                    v
                } else {
                    // 결측 대체: 원본은 generator.nextInt(a.size())로 기존 값을 고른다.
                    let rndi = self.rng.next_int(avail.len() as i32) as usize;
                    avail[rndi]
                };
            }
        }
        pts
    }

    /// fit이 쓰는 점 집합을 학습과 같은 순서로 돌려준다. 투영만 할 때 복원에 쓴다.
    pub fn collect_pts(&mut self, pres: &[(f64, f64)], bg: &[(f64, f64)]) -> Vec<Vec<f64>> {
        let samples = self.extract_samples(pres);
        self.build_pts(&samples, bg)
    }

    pub fn fit(&mut self, pres: &[(f64, f64)], bg: &[(f64, f64)], regmult: f64,
        on_step: Option<&dyn Fn(usize)>) {
        self.set_stage(1);
        let n_layers = self.names.len();

        // 1~3. 표본과 점 집합(배경+추가 표본).
        let samples = self.extract_samples(pres);
        let pts = self.build_pts(&samples, bg);
        if pts.is_empty() { return; }
        let n_points = pts[0].len();

        // 4~9. 특성 구성과 학습. 잠키프가 같은 준비 데이터를 재사용한다.
        let all: Vec<usize> = (0..n_layers).collect();
        let (space, gain) = self.build_and_train(&samples, &pts, &all, regmult, on_step);
        self.iterations = space.iterations;
        self.lp_norm = space.lp_norm;
        self.space = Some(space.space);
        self.prep_samples = samples;
        // 누적 형식용 점 밀도: 자바 backgroundIterator는 전체 점(배경+추가 표본)을 순회하므로
        // 모든 점에서 밀도를 계산해 보존한다.
        self.nb_bg = n_points;
        if let Some(sp) = self.space.as_ref() {
            let nz: Vec<&Feature> = sp.features.iter().filter(|f| f.lambda != 0.0).collect();
            let mut dens = vec![0.0; n_points];
            for i in 0..n_points {
                let vals: Vec<f64> = (0..n_layers).map(|j| pts[j][i]).collect();
                let mut lp = 0.0;
                for f in nz.iter() { lp += f.lambda * f.eval_vals(&vals); }
                let mut d = (lp - space.lp_norm).jexp() / sp.density_norm;
                if d > 1.0 { d = 1.0; }
                dens[i] = d;
            }
            // 자바 writeCumulativeIndex의 cweights: 정렬된 점 밀도의 누적 백분위(0~100).
            let mut sorted = dens.clone();
            sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let total: f64 = sorted.iter().sum();
            // 자바가 파일에 쓰는 임계 행: 누적 백분위가 thresh 값을 넘을 때 (원시값, 누적값)을 기록.
            let mut thresh: Vec<f64> = vec![
                1e-9, 2.5e-9, 1e-8, 2.5e-8, 1e-7, 2.5e-7, 1e-6, 2.5e-6, 1e-5, 2.5e-5,
                5e-5, 1e-4, 2.5e-4, 5e-4, 1e-3, 2.5e-3, 5e-3, 1e-2, 2.5e-2, 5e-2,
                0.75, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0,
                1.1, 1.2, 1.3, 1.4, 1.5, 1.75,
            ];
            for i in 8..=400 { thresh.push(i as f64 / 4.0); }
            thresh.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let mut raws = Vec::new();
            let mut cums = Vec::new();
            let mut tmp = 0.0;
            let mut current = 0usize;
            let mut prev = f64::NAN;
            for &w in sorted.iter() {
                if w == prev { continue; }
                prev = w;
                tmp += w;
                let cumulative = 100.0 * tmp / total;
                if current < thresh.len() && cumulative >= thresh[current] {
                    raws.push(w);
                    cums.push(cumulative);
                    while current < thresh.len() && cumulative > thresh[current] { current += 1; }
                }
            }
            self.cum_raw = raws;
            self.cum_vals = cums;
            self.bg_densities = dens;
        }
        self.prep_pts = pts;
        let _ = gain;
    }

    /// 준비된 표본·점 행렬 `pts`의 부분집합 `subset` 레이어로 특성을 구성하고 학습한다.
    /// 자바 Runner.makeFeatures + maxentRun에 대응하며 정규화 학습 이득을 반환한다.
    fn build_and_train(&self, samples: &[Sample], pts: &[Vec<f64>], subset: &[usize],
        regmult: f64, on_step: Option<&dyn Fn(usize)>) -> (TrainedSpace, f64) {
        // 자바 Runner.makeFeatures는 시작과 끝에 이 두 줄을 찍는다.
        crate::log::report_doing("Making features");
        // 4. 기저 특성(연속 Layer, 범주형은 BinaryFeature.makeAll)
        let mut base: Vec<Feature> = vec![];
        for &vi in subset {
            let layer = Feature::layer(&self.grids[vi], &self.names[vi], vi, pts[vi].clone());
            if self.cat.contains(&self.names[vi]) {
                let mut vals: Vec<f64> = layer.point_vals.iter().copied().filter(|v| !v.is_nan()).collect();
                vals.sort_by(|a, b| a.partial_cmp(b).unwrap());
                vals.dedup();
                for (k, v) in vals.into_iter().enumerate() {
                    let mut bf = Feature::binary(layer.clone(), v);
                    // 자바 BinaryFeature.makeAll: 첫 범주만 isFirstCategory.
                    if k == 0 { bf.first_category = true; }
                    base.push(bf);
                }
            } else {
                base.push(layer);
            }
        }

        // 5. Runner.makeFeatures: doClamp=true(기본)로 naturallyClamped 기저를 만든다.
        let do_clamp = true;
        let cont: Vec<Feature> = base.iter()
            .filter(|f| f.kind == Kind::Layer)
            .cloned()
            .map(|f| {
                if do_clamp { naturally_clamped(f, &self.grids) } else { f }
            })
            .collect();

        let cls = self.classes.clone();
        let mut raw_feats: Vec<Feature> = vec![];
        for f in base.iter() {
            if f.kind == Kind::Binary { raw_feats.push(f.clone()); }
        }
        // linear은 항상 만들어 두되 linear 옵션이 아니면 비활성화한다(투영 보정용).
        for c in &cont { raw_feats.push(Feature::linear(c.clone())); }
        if cls.contains('q') {
            for c in &cont {
                raw_feats.push(Feature::square(c.clone()));
                // 자바 makeFeatures: polyhedral이 켜져 있으면 제곱 뒤에 다각형을 붙인다.
                if self.polyhedral { raw_feats.push(Feature::polyhedral(c.clone())); }
            }
        }
        if cls.contains('p') {
            for i in 0..cont.len() {
                for j in i + 1..cont.len() {
                    if !is_mask(&cont[i]) && !is_mask(&cont[j]) {
                        raw_feats.push(Feature::product(cont[i].clone(), cont[j].clone()));
                    }
                }
            }
        }

        // 6. beta/활성 규칙(autoSetBeta, autoSetActive): 기본 autofeature=true
        let ns = samples.len() as f64;
        let (bx, by): (&[i32], &[f64]) = if cls.contains('p') && ns >= 80.0 {
            (&[0, 10, 17, 30, 100], &[2.6, 1.6, 0.9, 0.55, 0.05])
        } else if cls.contains('q') && ns >= 10.0 {
            (&[0, 10, 17, 30, 100], &[1.3, 0.8, 0.5, 0.25, 0.05])
        } else {
            (&[10, 30, 100], &[1.0, 0.2, 0.05])
        };
        let beta_lqp = interp(bx, by, ns);
        let beta_thr = interp(&[0, 100], &[2.0, 1.0], ns);
        let beta_hge = 0.5;
        let beta_cat = interp(&[0, 10, 17], &[0.65, 0.5, 0.25], ns);

        for f in raw_feats.iter_mut() {
            f.beta = match f.kind {
                Kind::Binary => beta_cat * regmult,
                Kind::Threshold => beta_thr * regmult,
                Kind::Hinge => beta_hge * regmult,
                _ => beta_lqp * regmult,
            };
            match f.kind {
                Kind::Linear => { if !cls.contains('l') { f.active = false; } }
                Kind::Square => { if !cls.contains('q') || ns < 10.0 { f.active = false; } }
                Kind::Product => { if !cls.contains('p') || ns < 80.0 { f.active = false; } }
                _ => {}
            }
        }

        // 7. 생성자 특성(Threshold/Hinge): makeFeatures 순서대로 만들고 활성 여부 반영
        let mut gens: Vec<Gen> = vec![];
        if cls.contains('t') && ns >= 80.0 {
            for c in &cont {
                let mut g = Gen::new(c.clone(), samples, &self.grids, beta_thr * regmult, false);
                g.beta = beta_thr * regmult;
                gens.push(g);
            }
        }
        if cls.contains('h') && ns >= 15.0 {
            for c in &cont {
                let mut g = Gen::new(c.clone(), samples, &self.grids, beta_hge * regmult, true);
                g.beta = beta_hge * regmult;
                gens.push(g);
                let mut g2 = Gen::new(Feature::rev(c.clone()), samples, &self.grids, beta_hge * regmult, true);
                g2.beta = beta_hge * regmult;
                gens.push(g2);
            }
        }

        // 8. FeaturedSpace 생성자는 비활성 특성 중 LINEAR만 남기고 나머지는 버린다.
        //    features[]에 들어가는 순서(기저→생성자)는 raw_feats 순서 그대로다.
        let mut wrapped: Vec<Feature> = vec![];
        for f in raw_feats {
            if !f.active && f.kind != Kind::Linear { continue; }
            if f.kind == Kind::Binary {
                wrapped.push(f);
            } else {
                let nc = naturally_clamped(f, &self.grids);
                wrapped.push(Feature::scaled(nc));
            }
        }

        // 자바 순서: makeFeatures 메모리, "{종}: ", autoSetBeta의 정규화 값(소수 3자리).
        crate::log::report_memory("makeFeatures");
        crate::log::report_doing(&format!("{}: ", self.species));
        let reg_values = format!(
            "linear/quadratic/product: {}, categorical: {}, threshold: {}, hinge: {}",
            crate::brt::format_java_nf(beta_lqp, 3),
            crate::brt::format_java_nf(beta_cat, 3),
            crate::brt::format_java_nf(beta_thr, 3),
            crate::brt::format_java_nf(beta_hge, 3));
        crate::log::echoln(&format!("Regularization values: {}", reg_values));
        *self.reg_values.lock().unwrap() = reg_values;

        // 9. FeaturedSpace(samples, features, params)
        // 자바 생성자 순서: 표본 수, Density·linearPredictor 메모리, 이진 비활성, FeaturedSpace 메모리.
        crate::log::echoln(&format!("{} samples", samples.len()));
        let mut space = Space::new(samples.to_vec(), wrapped, gens, self.grids.clone(), 0.001 * regmult);
        crate::log::report_memory("Density");
        crate::log::report_memory("linearPredictor");
        // maxentRun: 표본 기대치가 0인 이진 특성은 비활성화
        for f in space.features.iter_mut() {
            if f.is_binary && f.sample_expectation == 0.0 {
                crate::log::echoln(&format!("Deactivating {}", f.name));
                f.active = false;
            }
        }
        crate::log::report_memory("FeaturedSpace");
        let mut seq = Sequential::new(&mut space, self.max_iterations, self.convergence);
        seq.set_verbose(self.verbose);
        seq.set_cancel(&self.cancel);
        crate::log::report_memory("Sequential");
        let prog = self.progress_arc.clone();
        let slot_arc = self.slots.clone();
        let slot = self.slot;
        // 반복 번호를 높은 자리에, 현재 반복 수를 낮은 자리에 싣어 한 카운터로 전달한다.
        let rep = self.rep_index;
        let stage_arc = self.stage.clone();
        let step = |it: usize| {
            // 반복(10^9)·단계(10^6)·회차로 인코딩해 코어별 줄이 단계까지 보여 준다.
            let v = rep * 1_000_000_000 + stage_arc.load(std::sync::atomic::Ordering::Relaxed) * 1_000_000 + it;
            prog.store(v, std::sync::atomic::Ordering::Relaxed);
            if let Some(sl) = &slot_arc { if let Some(s) = sl.get(slot) { s.store(v, std::sync::atomic::Ordering::Relaxed); } }
            if let Some(cb) = on_step { cb(it); }
        };
        seq.run(Some(&step));
        let iterations = seq.iteration_count();
        let np = pts[0].len();
        let gain = (np as f64).jlog() - (space.loss() + space.l1reg());
        let lp_norm = space.lp_norm;
        (TrainedSpace { space, lp_norm, iterations }, gain)
    }

    /// 자바 Runner.jackknifeGain: 각 변수를 뺀 학습과 변수 하나만 쓴 학습의 정규화 이득.
    /// 앞쪽 num개가 "without", 뒤쪽 num개가 "with only"이다.
    pub fn jackknife_gains(&self, regmult: f64) -> Vec<f64> {
        self.set_stage(2);
        self.note("잭나이프 적합 중".to_string());
        let samples = &self.prep_samples;
        let pts = &self.prep_pts;
        let n = self.names.len();
        let all: Vec<usize> = (0..n).collect();
        let mut gain = vec![0.0; n * 2];
        // 단계 자리에 잭나이프 모델 순번(2부터 시작)을 싣어 라벨이 횟수를 보여 준다.
        for i in 0..n {
            self.set_stage(2 + i);
            let leave: Vec<usize> = all.iter().copied().filter(|&j| j != i).collect();
            gain[i] = self.build_and_train(samples, pts, &leave, regmult, None).1;
            self.note(format!("{}: Gain is {:.6}", self.names[i], gain[i]));
        }
        for i in 0..n {
            self.set_stage(2 + n + i);
            gain[n + i] = self.build_and_train(samples, pts, &[i], regmult, None).1;
            self.note(format!("{}: Gain is {:.6}", self.names[i], gain[n + i]));
        }
        let _ = &self.prep_pts;
        gain
    }

    /// 자바 Runner.jackknifeGain과 같은 잭나이프를 테스트 점과 배경까지 함께 모은다.
    /// 반환값은 (이득, 테스트 이득, 테스트 AUC) 각 2n과 전체 모델의 세 값.
    pub fn jackknife_metrics(&self, regmult: f64, test: &[(f64, f64)], bg: &[(f64, f64)])
        -> (Vec<f64>, Vec<f64>, Vec<f64>, f64, f64, f64) {
        self.set_stage(2);
        self.note("잭나이프 적합 중".to_string());
        let samples = &self.prep_samples;
        let pts = &self.prep_pts;
        let n = self.names.len();
        let eval = |ts: &TrainedSpace, x: f64, y: f64| -> f64 {
            let vals: Vec<f64> = self.names.iter().enumerate().map(|(i, _)| self.grids[i].sample(x, y)).collect();
            let lp: f64 = ts.space.features.iter().filter(|f| f.lambda != 0.0)
                .map(|f| f.lambda * f.eval_vals(&vals)).sum();
            (lp - ts.lp_norm).jexp() / ts.space.density_norm
        };
        let metrics = |ts: &TrainedSpace| -> (f64, f64) {
            let tv: Vec<f64> = test.iter().map(|(x, y)| eval(ts, *x, *y)).collect();
            let bgs: Vec<f64> = bg.iter().map(|(x, y)| eval(ts, *x, *y)).collect();
            let test_loss = if tv.is_empty() { 0.0 } else { tv.iter().map(|v| -v.jlog()).sum::<f64>() / tv.len() as f64 };
            let test_gain = (ts.space.num_points as f64).jlog() - test_loss;
            let test_auc = if tv.is_empty() { 0.0 } else { ts.space.auc(&tv, &bgs) };
            (test_gain, test_auc)
        };
        let mut gain = vec![0.0; n * 2]; let mut tg = vec![0.0; n * 2]; let mut au = vec![0.0; n * 2];
        let all: Vec<usize> = (0..n).collect();
        // 단계 자리에 잭나이프 모델 순번(2부터)을 싣어 라벨이 횟수를 보여 준다. 마지막 전체 모델까지 센다.
        for i in 0..n {
            self.set_stage(2 + 2 * i);
            let leave: Vec<usize> = all.iter().copied().filter(|&j| j != i).collect();
            let (ts, g) = self.build_and_train(samples, pts, &leave, regmult, None);
            gain[i] = g; let (a, b) = metrics(&ts); tg[i] = a; au[i] = b;
            self.set_stage(2 + 2 * i + 1);
            let (ts2, g2) = self.build_and_train(samples, pts, &[i], regmult, None);
            gain[n + i] = g2; let (a, b) = metrics(&ts2); tg[n + i] = a; au[n + i] = b;
        }
        self.set_stage(2 + 2 * n);
        let (tsf, gf) = self.build_and_train(samples, pts, &all, regmult, None);
        let (ag, af) = metrics(&tsf);
        (gain, tg, au, gf, ag, af)
    }

    pub fn link(&self, x: f64, y: f64) -> f64 {
        let vals: Vec<f64> = self.names.iter().enumerate()
            .map(|(i, _)| self.grids[i].sample(x, y)).collect();
        let space = self.space.as_ref().unwrap();
        let mut lp = 0.0;
        for f in space.features.iter() {
            if f.lambda != 0.0 { lp += f.lambda * f.eval_vals(&vals); }
        }
        lp
    }

    /// 원본 getDensity/densityNormalizer: 점 (x,y) 의 정규화 밀도(확률).
    pub fn density_at(&self, x: f64, y: f64) -> f64 {
        let space = self.space.as_ref().unwrap();
        let lp = self.link(x, y);
        (lp - space.lp_norm).jexp() / space.density_norm
    }

    /// 원본 Project.pred의 기본 출력형식(Cloglog): 결측 셀은 nodata(-9999),
    /// 그 외에는 min(exp(lp-lpN)/dN, 1)의 cloglog.
    pub fn suitability(&self) -> Vec<f64> {
        let src = &self.grids[0];
        let space = self.space.as_ref().unwrap();
        let exp_e = space.entropy_val().jexp();
        let nz: Vec<&Feature> = space.features.iter().filter(|f| f.lambda != 0.0).collect();
        let mut out = vec![0.0; src.cols * src.rows];
        for r in 0..src.rows {
            for c in 0..src.cols {
                let mut vals = vec![0.0; self.names.len()];
                let mut missing = false;
                for vi in 0..self.names.len() {
                    let v = self.grids[vi].at(r, c);
                    if v.is_nan() { missing = true; }
                    vals[vi] = v;
                }
                if missing { out[r * src.cols + c] = -9999.0; continue; }
                let mut lp = 0.0;
                for f in nz.iter() { lp += f.lambda * f.eval_vals(&vals); }
                let raw = lp - self.lp_norm;
                let mut p = raw.jexp() / space.density_norm;
                if p > 1.0 { p = 1.0; }
                let out_val = match self.output_format.as_str() {
                    "logistic" => {
                        let v = p * exp_e;
                        let dp = self.default_prevalence;
                        dp * v / ((1.0 - dp) + dp * v)
                    }
                    "raw" => p,
                    "cumulative" => self.interp_cumulative(p),
                    _ => 1.0 - (-p * exp_e).jexp(),
                };
                out[r * src.cols + c] = out_val;
            }
        }
        out
    }

    /// 원본 Project.doProject: 학습된 모델을 투영 격자 `proj`(이름 순서 동일)에 적용한다.
    /// 결측 셀은 -9999, 그 외에는 자바 기본 출력형식인 cloglog 밀도.
    pub fn project(&self, proj: &[Grid]) -> Vec<f64> {
        let src = &proj[0];
        let space = self.space.as_ref().unwrap();
        let exp_e = space.entropy_val().jexp();
        let nz: Vec<&Feature> = space.features.iter().filter(|f| f.lambda != 0.0).collect();
        let mut out = vec![0.0; src.cols * src.rows];
        for r in 0..src.rows {
            for c in 0..src.cols {
                let mut vals = vec![0.0; self.names.len()];
                let mut missing = false;
                for vi in 0..self.names.len() {
                    let v = proj[vi].at(r, c);
                    if v.is_nan() { missing = true; }
                    vals[vi] = v;
                }
                if missing { out[r * src.cols + c] = -9999.0; continue; }
                let mut lp = 0.0;
                for f in nz.iter() { lp += f.lambda * f.eval_vals(&vals); }
                let raw = lp - self.lp_norm;
                let mut p = raw.jexp() / space.density_norm;
                if p > 1.0 { p = 1.0; }
                let out_val = match self.output_format.as_str() {
                    "logistic" => {
                        let v = p * exp_e;
                        let dp = self.default_prevalence;
                        dp * v / ((1.0 - dp) + dp * v)
                    }
                    "raw" => p,
                    "cumulative" => self.interp_cumulative(p),
                    _ => 1.0 - (-p * exp_e).jexp(),
                };
                out[r * src.cols + c] = out_val;
            }
        }
        out
    }

    /// 원본 Project의 clampGrid: 클램핑 예측과 비클램핑 예측의 차분 절대값.
    pub fn project_clamping(&self, proj: &[Grid]) -> Vec<f64> {
        let src = &proj[0];
        let space = self.space.as_ref().unwrap();
        let exp_e = space.entropy_val().jexp();
        let nz: Vec<&Feature> = space.features.iter().filter(|f| f.lambda != 0.0).collect();
        let mut out = vec![0.0; src.cols * src.rows];
        for r in 0..src.rows {
            for c in 0..src.cols {
                let mut vals = vec![0.0; self.names.len()];
                let mut missing = false;
                for vi in 0..self.names.len() {
                    let v = proj[vi].at(r, c);
                    if v.is_nan() { missing = true; }
                    vals[vi] = v;
                }
                if missing { out[r * src.cols + c] = -9999.0; continue; }
                let mut lp_c = 0.0;
                let mut lp_u = 0.0;
                for f in nz.iter() {
                    lp_c += f.lambda * f.eval_vals(&vals);
                    lp_u += f.lambda * f.eval_vals_clamp(&vals, false);
                }
                let mut pc = (lp_c - self.lp_norm).jexp() / space.density_norm;
                let mut pu = (lp_u - self.lp_norm).jexp() / space.density_norm;
                if pc > 1.0 { pc = 1.0; }
                if pu > 1.0 { pu = 1.0; }
                let dc = 1.0 - (-pc * exp_e).jexp();
                let du = 1.0 - (-pu * exp_e).jexp();
                out[r * src.cols + c] = (dc - du).abs();
            }
        }
        out
    }

    /// 원본 tools.Novel: 각 셀의 학습 범위 밖 정도(최소 중심성)와 가장 범위 밖인 변수.
    /// 반환은 (신규성, 한계 변수 인덱스). whiteNonNovel이면 비신규 셀의 한계는 변수 수.
    pub fn mess(&self, proj: &[Grid]) -> (Vec<f64>, Vec<i32>) {
        let src = &proj[0];
        let nf = self.names.len();
        let nbins = 100000usize;
        // 학습 점 값으로 변수별 최소·최대와 중심성 히스토그램을 만든다.
        let mut minmax = vec![(0.0f64, 0.0f64); nf];
        let mut centrality: Vec<Vec<f64>> = vec![vec![0.0; nbins]; nf];
        for vi in 0..nf {
            let pts = &self.prep_pts[vi];
            let (mut mn, mut mx) = (f64::MAX, f64::MIN);
            for &v in pts { if v < mn { mn = v; } if v > mx { mx = v; } }
            minmax[vi] = (mn, mx);
            let span = (mx - mn).max(1e-12);
            let mut hist = vec![0.0f64; nbins];
            for &v in pts {
                let mut b = ((v - mn) / span * nbins as f64) as usize;
                if b >= nbins { b = nbins - 1; }
                hist[b] += 1.0;
            }
            // 자바 Grid.histogram은 정합화 빈도를 반환하므로 합으로 나눈다.
            let total: f64 = hist.iter().sum();
            if total > 0.0 { for h in hist.iter_mut() { *h /= total; } }
            let mut cum = vec![0.0; nbins];
            let mut sum = 0.0;
            for j in 0..nbins { sum += hist[j]; cum[j] = sum; }
            sum = 0.0;
            for j in (0..nbins).rev() { sum += hist[j]; if sum < cum[j] { cum[j] = sum; } }
            centrality[vi] = cum;
        }
        let n = src.cols * src.rows;
        let mut sim = vec![0.0; n];
        let mut lim = vec![0i32; n];
        for r in 0..src.rows {
            for c in 0..src.cols {
                let mut minc = 200.0f64;
                let mut mini = -1i32;
                let mut missing = false;
                for vi in 0..nf {
                    let val = proj[vi].at(r, c);
                    if val.is_nan() { missing = true; }
                    let (mn, mx) = minmax[vi];
                    let span = (mx - mn).max(1e-12);
                    let cent = if val < mn { 100.0 * (val - mn) / span }
                        else if val > mx { 100.0 * (mx - val) / span }
                        else {
                            let mut b = ((val - mn) / span * nbins as f64) as usize;
                            if b >= nbins { b = nbins - 1; }
                            centrality[vi][b] * 200.0
                        };
                    if cent < minc { minc = cent; mini = vi as i32; }
                }
                if missing {
                    sim[r * src.cols + c] = -9999.0;
                    lim[r * src.cols + c] = -9999;
                    continue;
                }
                if minc >= 0.0 { mini = nf as i32; } // whiteNonNovel
                sim[r * src.cols + c] = minc;
                lim[r * src.cols + c] = mini;
            }
        }
        (sim, lim)
    }

    /// 원본 FeaturedSpace.getAUC(null, samples): 표본 밀도(출현)와 전체 배경점 밀도를 비교한다.
    pub fn auc(&self) -> f64 {
        let space = self.space.as_ref().unwrap();
        let mut payload_d: Vec<f64> = space.samples.iter()
            .filter(|s| space.features.iter().all(|f| f.has_data(s)))
            .map(|s| {
                let lp = space.linear_predictor_at(s);
                if lp == -1.0 { -1.0 } else { (lp - space.lp_norm).jexp() }
            })
            .collect();
        let mut payload_y: Vec<f64> = space.density.iter().map(|v| *v).collect();
        space.auc(&mut payload_d, &mut payload_y)
    }

    pub fn response(&self, name: &str, steps: usize) -> Vec<(f64, f64)> {
        self.note(format!("Response of {}", name));
        let space = self.space.as_ref().unwrap();
        let vi = self.names.iter().position(|n| n == name).unwrap();
        let pres: Vec<&Sample> = space.samples.iter().collect();
        let vals_name: Vec<f64> = pres.iter().map(|s| s.vals[name]).filter(|v| !v.is_nan()).collect();
        let (mn, mx) = vals_name.iter().fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
        let mean: Vec<f64> = (0..self.names.len()).map(|i| {
            pres.iter().map(|s| s.vals[&self.names[i]]).filter(|v| !v.is_nan()).sum::<f64>()
                / pres.iter().map(|s| s.vals[&self.names[i]]).filter(|v| !v.is_nan()).count().max(1) as f64
        }).collect();
        let mut out = vec![];
        for k in 0..steps {
            let x = mn + (mx - mn) * k as f64 / (steps - 1) as f64;
            let mut vals = mean.clone();
            vals[vi] = x;
            let mut lp = 0.0;
            for f in space.features.iter() { if f.lambda != 0.0 { lp += f.lambda * f.eval_vals(&vals); } }
            out.push((x, (lp - self.lp_norm).jexp()));
        }
        out
    }

    /// 변수 하나만 학습한 모델의 반응곡선(자바 _only 곡선).
    pub fn response_only(&self, vi: usize, steps: usize) -> Vec<(f64, f64)> {
        let (ts, _) = self.build_and_train(&self.prep_samples, &self.prep_pts, &[vi], 1.0, None);
        let space = &ts.space;
        let pres: Vec<&Sample> = space.samples.iter().collect();
        let vals_name: Vec<f64> = pres.iter().map(|s| s.vals[&self.names[vi]]).filter(|v| !v.is_nan()).collect();
        let (mn, mx) = vals_name.iter().fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
        let mean: Vec<f64> = (0..self.names.len()).map(|i| {
            pres.iter().map(|s| s.vals[&self.names[i]]).filter(|v| !v.is_nan()).sum::<f64>()
                / pres.iter().map(|s| s.vals[&self.names[i]]).filter(|v| !v.is_nan()).count().max(1) as f64
        }).collect();
        let mut out = vec![];
        for k in 0..steps {
            let x = mn + (mx - mn) * k as f64 / (steps - 1) as f64;
            let mut vals = mean.clone();
            vals[vi] = x;
            let mut lp = 0.0;
            for f in space.features.iter() { if f.lambda != 0.0 { lp += f.lambda * f.eval_vals(&vals); } }
            out.push((x, (lp - ts.lp_norm).jexp()));
        }
        out
    }

    /// 학습 표본의 변수별 평균. 원본 LimitingFactor가 쓰는 표본 평균과 같다.
    pub fn sample_means(&self) -> Vec<f64> {
        let space = self.space.as_ref().unwrap();
        let pres: Vec<&Sample> = space.samples.iter().collect();
        (0..self.names.len()).map(|i| {
            pres.iter().map(|s| s.vals[&self.names[i]]).filter(|v| !v.is_nan()).sum::<f64>()
                / pres.iter().map(|s| s.vals[&self.names[i]]).filter(|v| !v.is_nan()).count().max(1) as f64
        }).collect()
    }

    /// 원본 tools.LimitingFactor: 각 셀에서 표본 평균으로 바꾸었을 때 예측을 가장 크게
    /// 올리는 변수(가장 제한적인 변수)의 인덱스를 돌려준다. 자바 projgrid는 출력 형식
    /// (기본 cloglog) 예측을 쓰므로 차분도 cloglog 스케일로 비교한다.
    /// 반환은 (예측, 한계 변수).
    pub fn limiting_factor(&self, proj: &[Grid]) -> (Vec<f64>, Vec<i32>) {
        let space = self.space.as_ref().unwrap();
        let src = &proj[0];
        let nf = self.names.len();
        let means = self.sample_means();
        let nz: Vec<&Feature> = space.features.iter().filter(|f| f.lambda != 0.0).collect();
        let exp_e = space.entropy_val().jexp();
        let cloglog = |d: f64| 1.0 - (-d * exp_e).jexp();
        let n = src.cols * src.rows;
        let mut pred = vec![0.0; n];
        let mut lim = vec![-1i32; n];
        for r in 0..src.rows {
            for c in 0..src.cols {
                let mut vals = vec![0.0; nf];
                let mut missing = false;
                for vi in 0..nf {
                    let v = proj[vi].at(r, c);
                    if v.is_nan() { missing = true; }
                    vals[vi] = v;
                }
                if missing { pred[r * src.cols + c] = -9999.0; continue; }
                let base_lp: f64 = nz.iter().map(|f| f.lambda * f.eval_vals(&vals)).sum();
                let base = (base_lp - self.lp_norm).jexp() / space.density_norm;
                pred[r * src.cols + c] = base;
                let base_c = cloglog(base);
                let mut best = f64::MIN;
                let mut bvi = -1i32;
                for vi in 0..nf {
                    let mut mv = vals.clone();
                    mv[vi] = means[vi];
                    let lp: f64 = nz.iter().map(|f| f.lambda * f.eval_vals(&mv)).sum();
                    let d = (lp - self.lp_norm).jexp() / space.density_norm;
                    let diff = cloglog(d) - base_c;
                    if diff > best { best = diff; bvi = vi as i32; }
                }
                lim[r * src.cols + c] = bvi;
            }
        }
        (pred, lim)
    }

    pub fn contribution(&self) -> Vec<(String, f64)> {
        let space = self.space.as_ref().unwrap();
        let mut c: Vec<(String, f64)> = self.names.iter().map(|n| (n.clone(), 0.0)).collect();
        for f in space.features.iter() {
            if f.contribution <= 0.0 { continue; }
            let fname = f.name.trim_start_matches('(')
                .split('=').next().unwrap_or(&f.name)
                .replace("^2", "")
                .trim_start_matches('\'').trim_start_matches('`')
                .split('<').last().unwrap_or(&f.name)
                .trim_end_matches(')')
                .replace("__rev", "");
            let parts: Vec<&str> = fname.split('*').collect();
            for p in &parts {
                if let Some(e) = c.iter_mut().find(|(n, _)| n == p) {
                    e.1 += f.contribution / parts.len() as f64;
                }
            }
        }
        let total: f64 = c.iter().map(|(_, v)| *v).sum();
        if total > 0.0 { for (_, v) in c.iter_mut() { *v = *v * 100.0 / total; } }
        c
    }

    pub fn active(&self) -> Vec<(String, f64)> {
        self.space.as_ref().unwrap().features.iter()
            .filter(|f| f.lambda != 0.0)
            .map(|f| (f.name.clone(), f.lambda))
            .collect()
    }

    pub fn names(&self) -> &[String] { &self.names }
    pub fn grids(&self) -> &[Grid] { &self.grids }
    pub fn space(&self) -> Option<&Space> { self.space.as_ref() }
    pub fn training_samples(&self) -> Vec<(f64, f64)> {
        match &self.space {
            Some(s) => s.samples.iter().map(|s| (s.lon, s.lat)).collect(),
            None => vec![],
        }
    }
}

/// 현재 가용 물리 메모리(바이트). Windows GlobalMemoryStatusEx.
pub fn avail_ram() -> u64 {
    #[repr(C)]
    struct MemStatus {
        dw_length: u32, dw_memory_load: u32,
        ll_total_phys: u64, ll_avail_phys: u64, ll_total_page: u64, ll_avail_page: u64,
        ll_total_virtual: u64, ll_avail_virtual: u64, ll_avail_extended_virtual: u64,
    }
    #[link(name = "kernel32")]
    extern "system" { fn GlobalMemoryStatusEx(lp: *mut MemStatus) -> i32; }
    let mut ms = MemStatus { dw_length: std::mem::size_of::<MemStatus>() as u32,
        dw_memory_load: 0, ll_total_phys: 0, ll_avail_phys: 0, ll_total_page: 0, ll_avail_page: 0,
        ll_total_virtual: 0, ll_avail_virtual: 0, ll_avail_extended_virtual: 0 };
    if unsafe { GlobalMemoryStatusEx(&mut ms) } != 0 { ms.ll_avail_phys } else { 4 << 30 }
}

/// 물리 코어 수. Windows GetLogicalProcessorInformation의 프로세서 코어 엔트리 수.
pub fn phys_cores() -> usize {
    #[repr(C)]
    #[derive(Clone)]
    struct Lpi { _addr: u64, _size: u64, relation: u32, _pad: u32 }
    #[link(name = "kernel32")]
    extern "system" { fn GetLogicalProcessorInformation(buf: *mut Lpi, ret: *mut u32) -> i32; }
    let mut len = 0u32;
    unsafe { GetLogicalProcessorInformation(std::ptr::null_mut(), &mut len) };
    if len == 0 { return std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1); }
    let n = (len as usize) / std::mem::size_of::<Lpi>();
    let mut v = vec![Lpi { _addr: 0, _size: 0, relation: 0, _pad: 0 }; n];
    if unsafe { GetLogicalProcessorInformation(v.as_mut_ptr(), &mut len) } != 0 {
        let c = v.iter().filter(|e| e.relation == 0).count();
        if c > 0 { return c; }
    }
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1)
}

/// 워커 수 상한: 물리 코어-2, 가용 메모리 4GB당 1개, 최대 6개.
pub fn worker_cap() -> usize {
    let cores = phys_cores().saturating_sub(2).max(1);
    let mem = ((avail_ram() / (4 << 30)) as usize).max(1);
    cores.min(mem).min(6)
}

/// 자바 반복 분석: 분할마다 모델을 돌려 반복별 파일을 쓴다.
/// kind는 crossvalidate·bootstrap·subsample. threads는 사용자 상한이며
/// 코어 수와 가용 메모리(4GB당 1스레드)로 더 줄인다.
pub fn run_replicates(names: Vec<String>, grids: Vec<Grid>, classes: &str,
    points: &[(f64, f64)], _bg: &[(f64, f64)], betamultiplier: f64,
    output_format: &str, default_prevalence: f64, replicates: usize, kind: &str,
    species: &str, out_dir: &str, max_background: usize, randomtestpoints: usize, max_iter: usize, respcurves: bool,
    jackknife: bool,
    threads: usize,
    cancel: Option<&std::sync::Arc<std::sync::atomic::AtomicBool>>,
    progress: Option<&std::sync::Arc<std::sync::atomic::AtomicUsize>>,
    slots: std::sync::Arc<Vec<std::sync::atomic::AtomicUsize>>) -> (Vec<(String, Vec<(f64, f64, f64, f64, f64, f64)>, f64)>,
        std::sync::Arc<Vec<std::sync::atomic::AtomicUsize>>,
        Vec<Option<(Vec<f64>, Vec<f64>, Vec<f64>, f64, f64, f64)>>) {
    let mut split_eng = Engine::new(names.clone(), grids.clone(), HashSet::new());
    split_eng.set_random_seed(11111);
    split_eng.set_replicates(replicates, kind);
    // 자바는 로딩 때(심드 0) 배경점을 원본에서 고르고, 그 뒤 11111로 다시 심어 테스트 분할을 그린다.
    let mut bgeng = Engine::new(names.clone(), grids.clone(), HashSet::new());
    let rbg = bgeng.select_background_skip(max_background, points);
    // 반복별 (학습 점, 시험 점). 서브샘플은 반복마다 원본에서 테스트를 뽑고 나머지를 학습한다.
    let mut per_rep: Vec<(Vec<(f64, f64)>, Vec<(f64, f64)>)> = vec![];
    if kind == "subsample" {
        let full: Vec<(f64, f64)> = points.to_vec();
        let to_remove = randomtestpoints * full.len() / 100;
        for _ in 0..replicates {
            let mut pool = full.clone();
            let mut test = vec![];
            for _ in 0..to_remove {
                if pool.is_empty() { break; }
                let sel = (split_eng.draw_double() * pool.len() as f64) as usize;
                test.push(pool.remove(sel));
            }
            per_rep.push((pool, test));
        }
    } else {
        let mut pts: Vec<(f64, f64)> = points.to_vec();
        let mut test_pts: Vec<(f64, f64)> = vec![];
        if kind != "crossvalidate" && randomtestpoints > 0 {
            let to_remove = randomtestpoints * pts.len() / 100;
            for _ in 0..to_remove {
                if pts.is_empty() { break; }
                let sel = (split_eng.draw_double() * pts.len() as f64) as usize;
                test_pts.push(pts.remove(sel));
            }
        }
        for (train, _test) in split_eng.replicate_splits(points.len()) {
            let pres: Vec<(f64, f64)> = train.iter().map(|&i| pts[i.min(pts.len() - 1)]).collect();
            per_rep.push((pres, test_pts.clone()));
        }
    }
    // 배경점은 로딩 때 고른 것을 모든 반복이 같이 쓰고, 반복별 난수는 테스트 분할 상태부터 이어진다.
    // 병렬에서도 같은 수가 나오도록 시작 상태만 먼저 순서대로 이어 뽑는다.
    let shared = std::sync::Arc::new(grids.clone());
    let mut state = split_eng.rng_state();
    let mut starts: Vec<i64> = vec![];
    {
        let mut w = Engine::new_shared(names.clone(), shared.clone(), HashSet::new());
        for (pres_sub, _) in per_rep.iter() {
            starts.push(state);
            w.set_rng_state(state);
            w.walk_rng(pres_sub, &rbg);
            state = w.rng_state();
        }
    }
    // 스레드 수: 사용자 상한과 워커 상한(물리 코어-2, 4GB당 1, 최대 6) 중 작은 것.
    let t = if replicates > 1 { threads.min(worker_cap()).max(1) } else { 1 };
    let mut acc: Vec<(String, Vec<(f64, f64, f64, f64, f64, f64)>, f64)> =
        vec![(String::new(), vec![], 0.0); per_rep.len()];
    let mut jk_acc: Vec<Option<(Vec<f64>, Vec<f64>, Vec<f64>, f64, f64, f64)>> =
        vec![None; per_rep.len()];
    // 진행 슬롯은 GUI가 시작 전에 만들어 넘긴다. 코어별 줄이 도중에 진행을 보이게 한다.
    let work = |i: usize| -> (String, Vec<(f64, f64, f64, f64, f64, f64)>, f64, Option<(Vec<f64>, Vec<f64>, Vec<f64>, f64, f64, f64)>) {
        let (pres_sub, test_i) = &per_rep[i];
        let mut re = Engine::new_shared(names.clone(), shared.clone(), HashSet::new());
        re.set_classes(classes);
        if !output_format.is_empty() { re.set_output_format(output_format); }
        re.set_default_prevalence(default_prevalence);
        if let Some(c) = cancel { re.attach_cancel(c.clone()); }
        if let Some(p) = progress { re.attach_progress(p.clone()); }
        re.attach_slots(slots.clone(), i % t);
        re.set_rep_index(i + 1);
        re.set_max_iterations(max_iter);
        re.set_rng_state(starts[i]);
        re.fit(pres_sub, &rbg, betamultiplier, None);
        re.mark_done();
        // 잭나이프가 켜져 있으면 이득·테스트 이득·테스트 AUC를 함께 모은다.
        let jk = if jackknife {
            let (g, t, a, ag, at, aa) = re.jackknife_metrics(betamultiplier, test_i, &rbg);
            Some((g, t, a, ag, at, aa))
        } else { None };
        if respcurves { crate::output::write_response_curves(&re, out_dir, &format!("{}_{}", species, i), true, false, output_format); }
        let sp = re.space().unwrap();
        let auc = {
            let presv: Vec<f64> = pres_sub.iter().map(|(x, y)| re.density_at(*x, *y)).collect();
            let bgs: Vec<f64> = rbg.iter().map(|(x, y)| re.density_at(*x, *y)).collect();
            sp.auc(&presv, &bgs)
        };
        let mut bw: Vec<f64> = sp.density.iter().map(|d| d / sp.density_norm).collect();
        bw.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        // 자바처럼 반복별 모델 파일(격자·계수·표본 예측·표본 평균·결측 표)을 쓴다.
        crate::output::write_model_files(&re, out_dir, &format!("{}_{}", species, i), pres_sub, &rbg, &bw, test_i);
        let line = crate::output::result_line(&re, &format!("{}_{}", species, i), auc, pres_sub, &rbg, &bw, None,
            if test_i.is_empty() { None } else { Some(test_i) });
        let rows = crate::output::omission_rows(&re, pres_sub, &rbg, &bw, test_i);
        // 자바 요약 범례와 HTML은 테스트 분할이 있으면 테스트 AUC를 쓴다.
        let legend_auc = if test_i.is_empty() {
            auc
        } else {
            let sp2 = re.space().unwrap();
            let tv: Vec<f64> = test_i.iter().map(|(x, y)| re.density_at(*x, *y)).collect();
            let bgs: Vec<f64> = rbg.iter().map(|(x, y)| re.density_at(*x, *y)).collect();
            sp2.auc(&tv, &bgs)
        };
        // 반복별 격자 PNG는 여기서 쓰고 적합도는 메모리에 남기지 않는다.
        std::fs::create_dir_all(std::path::Path::new(out_dir).join("plots")).ok();
        let suit = re.suitability();
        let src = &shared[0];
        let mut gi = Grid::new(src.xmin, src.ymin, src.cell, src.cols, src.rows);
        gi.values.copy_from_slice(&suit);
        crate::output::grid_png(&std::path::Path::new(out_dir).join("plots").join(format!("{}_{}.png", species, i)), &gi, 0.0, 1.0);
        (line, rows, legend_auc, jk)
    };
    if t <= 1 {
        for i in 0..per_rep.len() { let r = work(i); acc[i] = (r.0, r.1, r.2); jk_acc[i] = r.3; }
    } else {
        // 일감 큐: 코어가 하나씩 비면 다음 반복을 가져간다. 먼저 끝난 코어가 먼저 다음을 받는다.
        let next = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let work = std::sync::Arc::new(work);
        let n_rep = per_rep.len();
        std::thread::scope(|s| {
            let mut handles: Vec<std::thread::ScopedJoinHandle<'_, Vec<(usize, (String, Vec<(f64, f64, f64, f64, f64, f64)>, f64, Option<JkOne>))>>> = vec![];
            for _ in 0..t {
                let next = next.clone();
                let work = work.clone();
                handles.push(s.spawn(move || {
                    let mut out = vec![];
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if i >= n_rep { break; }
                        out.push((i, work(i)));
                    }
                    out
                }));
            }
            for h in handles {
                for (i, r) in h.join().unwrap() { acc[i] = (r.0, r.1, r.2); jk_acc[i] = r.3; }
            }
        });
    }
    // 자바 replicatedProfiles: 반복별 곡선을 합쳐 평균 곡선을 그린다.
    if respcurves {
        crate::output::write_average_response_curves(out_dir, species, &names, per_rep.len(), output_format);
    }
    (acc, slots, jk_acc)
}

/// Java Runner.naturallyClamped: 점 0..n-1의 값으로 최소·최대를 정하고 ClampedFeature로 감싼다.
fn naturally_clamped(f: Feature, grids: &[Grid]) -> Feature {
    let n = f.n;
    if n == 0 { return Feature::clamped(f, 0.0, 1.0); }
    let mut mn = f.eval_point(0, grids);
    let mut mx = mn;
    for i in 1..n {
        let v = f.eval_point(i, grids);
        if v > mx { mx = v; }
        else if v < mn { mn = v; }
    }
    Feature::clamped(f, mn, mx)
}

/// Java Feature.isMask(): 모든 점에서 같은 값을 가지면 마스크 특성이다.
fn is_mask(f: &Feature) -> bool {
    let n = f.n;
    if n <= 1 { return true; }
    let v0 = f.eval_point(0, &[]);
    for j in 1..n {
        if f.eval_point(j, &[]) != v0 { return false; }
    }
    true
}

fn interp(xs: &[i32], ys: &[f64], xx: f64) -> f64 {
    let mut i = 0;
    while i < xs.len() && xx > xs[i] as f64 { i += 1; }
    if i == 0 { ys[0] }
    else if i == xs.len() { ys[ys.len() - 1] }
    else { ys[i - 1] + (ys[i] - ys[i - 1]) * (xx - xs[i - 1] as f64) / (xs[i] as f64 - xs[i - 1] as f64) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 학습된 모델을 lambdas 파일로 내보내고 복원하면 투영 예측이 같은지 본다.
    #[test]
    fn from_lambdas_matches_trained_projection() {
        let mut names = vec![];
        let mut grids = vec![];
        for (li, name) in ["a", "b"].iter().enumerate() {
            let mut g = Grid::new(0.0, 0.0, 1.0, 6, 6);
            for r in 0..6 { for c in 0..6 { g.values[r * 6 + c] = (r + c + li) as f64 / 10.0; } }
            names.push(name.to_string());
            grids.push(g);
        }
        let mut eng = Engine::new(names.clone(), grids.clone(), HashSet::new());
        eng.set_classes("lqph");
        let points: Vec<(f64, f64)> = (0..8).map(|i| (i as f64 + 0.5, 0.5)).collect();
        let bg: Vec<(f64, f64)> = (0..36).map(|i| ((i % 6) as f64 + 0.5, (i / 6) as f64 + 0.5)).collect();
        eng.fit(&points, &bg, 1.0, None);
        // 모델 파일을,temp 폴더에 쓰고 lambdas를 다시 읽는다.
        let dir = std::env::temp_dir().join("maxent_from_lambdas_test");
        std::fs::create_dir_all(&dir).ok();
        crate::output::write_outputs(&eng, dir.to_str().unwrap(), "sp", eng.auc(),
            &points, &bg, "lqph", 36, None);
        let text = std::fs::read_to_string(dir.join("sp.lambdas")).unwrap();
        let lam = crate::brt::parse_lambdas(&text);
        // 복원에 주는 점 값은 fit과 같은 집합(배경+추가 표본)을 쓴다.
        let mut eng0 = Engine::new(names.clone(), grids.clone(), HashSet::new());
        eng0.set_classes("lqph");
        let pts = eng0.collect_pts(&points, &bg);
        let mut eng2 = Engine::from_lambdas(names, std::sync::Arc::new(grids), HashSet::new(), &lam, pts);
        eng2.set_output_format("cloglog");
        let mut probe = vec![];
        for li in 0..2 {
            let mut g = Grid::new(0.0, 0.0, 1.0, 6, 6);
            for r in 0..6 { for c in 0..6 { g.values[r * 6 + c] = (r * 2 + c + li * 3) as f64 / 9.0; } }
            probe.push(g);
        }
        let v1 = eng.project(&probe);
        let v2 = eng2.project(&probe);
        for i in 0..v1.len() {
            assert!((v1[i] - v2[i]).abs() < 1e-9, "cell {i}: {} vs {}", v1[i], v2[i]);
        }
    }
}
