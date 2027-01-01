//! 원본 FeaturedSpace와 SortedFeatureGenerator에 대응하는 특성 공간.

use crate::features::{Feature, Kind};
use crate::fdlibm::JavaFloat;
use crate::grid::Grid;
use crate::samples::Sample;

pub struct Gen {
    pub base: Feature,
    /// 자바 CachedFeature: 점 값을 한 번 캐시해 정렬·기대치 계산에 재사용한다.
    pub cached: Vec<f64>,
    pub beta: f64,
    pub thr: Vec<f64>,
    /// 자바 임계점 시작 값(valToThr가 t인 점의 값). 기대치 합은 이 값 이상의 점만 더한다.
    pub thr_val: Vec<f64>,
    pub max_val: f64,
    pub min_val: f64,
    pub features: Vec<Option<Feature>>,
    pub sample_expectation: Vec<f64>,
    pub sample_deviation: Vec<f64>,
    pub feature_expectations: Vec<f64>,
    pub hinge: bool,
    /// 자바 SortedFeatureGenerator의 thrFirst/thrLast(표본 값 범위의 문턱 구간).
    pub thr_first: usize,
    pub thr_last: usize,
    /// 점을 기저 특성 값 오름차순으로 정렬한 인덱스(기대치 누적 계산용).
    pub order: Vec<usize>,
    /// 해당 기저 특성에 데이터가 있는 표본 값(자바 SortedFeatureGenerator.samples).
    pub sample_vals: Vec<f64>,
    /// 내보낸 생성자 특성의 Space.features 인덱스.
    pub feature_indices: Vec<Option<usize>>,
}

impl Gen {
    pub fn new(base: Feature, samples: &[Sample], grids: &[Grid], beta: f64, hinge: bool) -> Gen {
        let n = base.n;
        // 자바 SortedFeatureGenerator: 점과 데이터가 있는 표본만 정렬 대상에 넣는다.
        let sample_vals: Vec<f64> = samples.iter()
            .filter(|s| base.has_data(s))
            .map(|s| base.eval_sample(s, grids))
            .collect();
        let num_samples = sample_vals.len();
        // 자바 CachedFeature: 점 값을 캐시한다. 표본 값은 자바와 같이 캐시하지 않는다.
        let cached: Vec<f64> = (0..n).map(|p| base.eval_point(p, grids)).collect();
        let mut pvals: Vec<(usize, f64)> = (0..n).map(|p| (p, cached[p])).collect();
        pvals.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        let order: Vec<usize> = pvals.iter().map(|(p, _)| *p).collect();
        // 점을 먼저, 표본을 뒤에 두어 동일 값에서의 안정 정렬 순서를 자바와 맞춘다.
        let mut vals: Vec<(bool, usize, f64)> = pvals.iter()
            .map(|(p, v)| (false, *p, *v))
            .chain(sample_vals.iter().enumerate().map(|(i, v)| (true, i, *v)))
            .collect();
        vals.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal));
        let prec = vals.iter().map(|(_, _, v)| precision(*v)).fold(f64::INFINITY, f64::min);
        let min_val = vals[0].2;
        let max_val = vals[vals.len() - 1].2;
        let mut thr = vec![];
        let mut thr_val = vec![];
        let mut last = min_val;
        for (_, _, v) in &vals { if *v - last > prec { thr.push((*v + last) / 2.0); thr_val.push(*v); last = *v; } }
        let cnt = thr.len();
        // 자바 ThrFeatureGenerator/HingeFeatureGenerator 생성자.
        let (thr_first, thr_last) = if num_samples == 0 {
            (-1i64, -1i64)
        } else if hinge {
            (0i64, cnt as i64)
        } else {
            let smin = sample_vals.iter().copied().fold(f64::INFINITY, f64::min);
            let smax = sample_vals.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let mut first = cnt as i64;
            for i in 0..cnt { if smin <= thr[i] { first = i as i64; break; } }
            let mut lastx = 0i64;
            for i in (1..=cnt).rev() {
                if smax > thr[i - 1] { lastx = i as i64; break; }
            }
            (first, lastx)
        };
        Gen {
            base, cached, beta, thr, thr_val, max_val, min_val,
            features: vec![None; cnt],
            sample_expectation: vec![0.0; cnt],
            sample_deviation: vec![0.0; cnt],
            feature_expectations: vec![0.0; cnt],
            hinge,
            thr_first: if thr_first < 0 { 0 } else { thr_first as usize },
            thr_last: if thr_last < 0 { 0 } else { thr_last as usize },
            order,
            sample_vals,
            feature_indices: vec![None; cnt],
        }
    }

    pub fn feature_eval(&self, t: usize, p: usize, _grids: &[Grid]) -> f64 {
        let v = self.cached[p];
        if self.hinge {
            if v > self.thr[t] { (v - self.thr[t]) / (self.max_val - self.thr[t]) } else { 0.0 }
        } else if v > self.thr[t] { 1.0 } else { 0.0 }
    }

    /// 자바 Thr/HingeFeatureGenerator.exportFeature: 내보낸 특성을 features에 넣고 재사용.
    pub fn export_feature(&mut self, t: usize) -> Feature {
        if self.features[t].is_none() {
            let f = if self.hinge {
                Feature::hinge(self.base.clone(), self.thr[t], self.max_val)
            } else {
                Feature::threshold(self.base.clone(), self.thr[t])
            };
            let mut f = f;
            f.is_generated = true;
            f.beta = self.beta;
            f.sample_expectation = self.sample_expectation[t];
            f.sample_deviation = self.sample_deviation[t];
            f.expectation = self.feature_expectations[t];
            self.features[t] = Some(f);
        }
        self.features[t].clone().unwrap()
    }
}

fn precision(f: f64) -> f64 {
    // 자바 SortedFeatureGenerator.precision과 동일: 0이면 0을 돌려준다.
    let f = f.abs();
    if f == 0.0 { return 0.0; }
    let first = f.log10().floor();
    let mut power = 10f64.powf(first);
    let mut x = f;
    let mut last_two = 0;
    for i in 1..=6 {
        let digit = (x / power) as i64;
        last_two = (last_two * 10 + digit) % 100;
        if i >= 2 && (last_two == 0 || last_two == 1 || last_two == 98 || last_two == 99) {
            return power * 50.0;
        }
        x -= digit as f64 * power;
        power /= 10.0;
    }
    power * 5.0
}

pub struct Space {
    pub samples: Vec<Sample>,
    pub num_samples: usize,
    pub num_points: usize,
    pub features: Vec<Feature>,
    pub gens: Vec<Gen>,
    pub density: Vec<f64>,
    pub lp: Vec<f64>,
    pub lp_norm: f64,
    pub density_norm: f64,
    pub entropy: f64,
    pub grids: std::sync::Arc<Vec<Grid>>,
    /// 특성별 점 값 행렬(재계산 방지).
    pub xmat: Vec<Vec<f64>>,
    /// 자바 FeaturedSpace.minDeviation = 0.001 * betaMultiplier.
    pub min_deviation: f64,
}

impl Space {
    pub fn new(samples: Vec<Sample>, features: Vec<Feature>, gens: Vec<Gen>, grids: std::sync::Arc<Vec<Grid>>, min_deviation: f64) -> Space {
        // 원본 FeaturedSpace: numPoints는 배경점(표본 추가분 포함) 수, numSamples는 표본 수.
        let num_points = features.first().map(|f| f.n).unwrap_or(0);
        let num_samples = samples.len();
        let mut s = Space {
            samples, num_samples, num_points, features, gens,
            density: vec![0.0; num_points], lp: vec![0.0; num_points],
            lp_norm: 0.0, density_norm: 0.0, entropy: -1.0, grids,
            xmat: vec![], min_deviation,
        };
        for f in s.features.iter() {
            s.xmat.push((0..num_points).map(|p| f.eval_point(p, &s.grids)).collect());
        }
        s.set_sample_expectations();
        s.set_linear_predictor();
        s.set_density();
        s
    }

    pub fn set_sample_expectations(&mut self) {
        // 자바 FeaturedSpace.setSampleExpectations + getDividedSampleInfo + Interval, biasDiv=1.
        let min_dev = self.min_deviation;
        for f in self.features.iter_mut() {
            // min/max는 표본이 아니라 모든 격자점에서 구한다(자바 getDividedSampleInfo).
            let (mut mn, mut mx) = (f64::INFINITY, f64::NEG_INFINITY);
            for i in 0..f.n {
                let v = f.eval_point(i, &self.grids);
                if v < mn { mn = v; }
                if v > mx { mx = v; }
            }
            let (mut sum, mut sum2, mut cnt) = (0.0, 0.0, 0usize);
            for i in 0..self.num_samples {
                let s = &self.samples[i];
                if !f.has_data(s) { continue; }
                let v = f.eval_sample(s, &self.grids);
                sum += v; sum2 += v * v; cnt += 1;
            }
            let (avg, std) = if cnt == 0 {
                ((mn + mx) / 2.0, 0.5 * (mx - mn))
            } else if cnt == 1 {
                (sum, 0.5 * (mx - mn))
            } else {
                let avg = sum / cnt as f64;
                let mut std = if sum2 < cnt as f64 * avg * avg { 0.0 }
                    else { ((sum2 - cnt as f64 * avg * avg) / (cnt - 1) as f64).sqrt() };
                if std > 0.5 * (mx - mn) { std = 0.5 * (mx - mn); }
                (avg, std)
            };
            let beta = f.beta;
            f.sample_expectation = avg;
            // Interval.getMid()/getDev(): cnt==0이면 low=min, high=max, 아니면 대칭 구간.
            let mut dev = if cnt == 0 { 0.5 * (mx - mn) }
                else { beta / (cnt as f64).sqrt() * std };
            if dev < min_dev {
                if f.kind == Kind::Binary && f.sample_expectation == 1.0 && cnt > 0 {
                    dev = 1.0 / (2.0 * cnt as f64);
                } else {
                    dev = min_dev;
                }
            }
            f.sample_deviation = dev;
            if cnt == 0 { f.active = false; }
        }
        // 자바 ThrFeatureGenerator/HingeFeatureGenerator.setSampleExpectations.
        // 자바는 표본을 값 내림차순으로 순회하며 원값 합(sum1/sum2/wsum)을 누적하고,
        // 임계점 시작 값 이상만 포함한 합으로 csum1/csum2를 만든 뒤 avg를 구한다.
        // 기대치·편차는 Interval.getMid()/getDev()(0.5*(low+high), 0.5*(high-low))로 내보낸다.
        for g in self.gens.iter_mut() {
            let cnt = g.sample_vals.len();
            if cnt == 0 || g.thr_first >= g.thr_last { continue; }
            let nsm = cnt as f64;
            if g.hinge {
                // 자바는 정렬된 값(오름차순)을 큰 쪽부터 순회하며 표본을 누적한다.
                // 오름차순 정렬 후 두 포인터가 sv[p-1](가장 큰 값)부터 내림차순으로 더한다.
                let mut sv: Vec<f64> = g.sample_vals.clone();
                sv.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                let mut sum1 = 0.0; let mut sum2 = 0.0; let mut wsum = 0.0;
                let mut p = sv.len();
                for t in (g.thr_first..g.thr_last.min(g.thr.len())).rev() {
                    while p > 0 && sv[p - 1] >= g.thr_val[t] {
                        sum1 += sv[p - 1];
                        sum2 += sv[p - 1] * sv[p - 1];
                        wsum += 1.0;
                        p -= 1;
                    }
                    let denom = g.max_val - g.thr[t];
                    let csum1 = (sum1 - g.thr[t] * wsum) / denom;
                    let csum2 = (sum2 - 2.0 * sum1 * g.thr[t]
                        + g.thr[t] * g.thr[t] * wsum) / denom / denom;
                    let avg = csum1 / nsm;
                    let std = if nsm > 1.0 {
                        let mut s = if csum2 < nsm * avg * avg { 0.0 }
                            else { ((csum2 - nsm * avg * avg) / (nsm - 1.0)).sqrt() };
                        if s > 0.5 { s = 0.5; }
                        if s < 1.0 / nsm.sqrt() { s = 1.0 / nsm.sqrt(); }
                        s
                    } else { 0.5 };
                    let d = g.beta / nsm.sqrt() * std;
                    let low = avg - d;
                    let high = avg + d;
                    g.sample_expectation[t] = 0.5 * (low + high);
                    let mut dev = 0.5 * (high - low);
                    if dev < min_dev { dev = min_dev; }
                    g.sample_deviation[t] = dev;
                }
            } else {
                for t in g.thr_first..g.thr_last.min(g.thr.len()) {
                    let (avg, std) = {
                        let mut above = 0usize;
                        for v in &g.sample_vals { if *v > g.thr[t] { above += 1; } }
                        if cnt == 1 {
                            (above as f64, 0.5)
                        } else {
                            let avg = above as f64 / nsm;
                            let s2f = above as f64;
                            let mut std = if s2f < nsm * avg * avg { 0.0 }
                                else { ((s2f - nsm * avg * avg) / (nsm - 1.0)).sqrt() };
                            if std > 0.5 { std = 0.5; }
                            (avg, std)
                        }
                    };
                    let d = g.beta / nsm.sqrt() * std;
                    let low = avg - d;
                    let high = avg + d;
                    g.sample_expectation[t] = 0.5 * (low + high);
                    let mut dev = 0.5 * (high - low);
                    if dev < min_dev { dev = min_dev; }
                    g.sample_deviation[t] = dev;
                }
            }
        }
    }

    pub fn ensure_row(&mut self, idx: usize) {
        while self.xmat.len() <= idx {
            let row: Vec<f64> = (0..self.num_points)
                .map(|p| self.features[idx].eval_point(p, &self.grids)).collect();
            self.xmat.push(row);
        }
    }

    pub fn set_linear_predictor(&mut self) {
        for v in self.lp.iter_mut() { *v = 0.0; }
        for j in 0..self.features.len() {
            let lam = self.features[j].lambda;
            if lam != 0.0 {
                self.ensure_row(j);
                for i in 0..self.num_points {
                    self.lp[i] += lam * self.xmat[j][i];
                }
            }
        }
        self.set_linear_predictor_normalizer();
    }

    pub fn set_linear_predictor_normalizer(&mut self) {
        if self.num_points == 0 { self.lp_norm = 0.0; return; }
        let mut m = self.lp[0];
        for i in 1..self.num_points { if self.lp[i] > m { m = self.lp[i]; } }
        self.lp_norm = m;
    }

    /// 자바 FeaturedSpace.setDensity(toUpdate): 밀도와 지정 특성·생성자 기대치 갱신.
    pub fn update_density_expectations(&mut self, to_update: &[usize]) {
        self.density_norm = 0.0;
        for i in 0..self.num_points {
            let d = (self.lp[i] - self.lp_norm).jexp();
            self.density[i] = d;
            self.density_norm += d;
        }
        for &j in to_update {
            self.ensure_row(j);
            let mut sum = 0.0;
            for i in 0..self.num_points { sum += self.density[i] * self.xmat[j][i]; }
            self.features[j].expectation = sum / self.density_norm;
        }
        self.update_gen_expectations();
    }

    /// 자바 Thr/HingeFeatureGenerator.updateFeatureExpectations: 값 내림차순 누적.
    fn update_gen_expectations(&mut self) {
        for g in self.gens.iter_mut() {
            if g.thr_first >= g.thr_last { continue; }
            let mut wsum = 0.0;
            let mut vsum = 0.0;
            let mut p = g.order.len();
            for t in (g.thr_first..g.thr_last.min(g.thr.len())).rev() {
                while p > 0 {
                    let idx = g.order[p - 1];
                    let v = g.cached[idx];
                    if v >= g.thr_val[t] {
                        let d = self.density[idx];
                        wsum += d;
                        vsum += d * v;
                        p -= 1;
                    } else { break; }
                }
                let exp = if g.hinge {
                    (vsum - g.thr[t] * wsum) / self.density_norm / (g.max_val - g.thr[t])
                } else {
                    wsum / self.density_norm
                };
                g.feature_expectations[t] = exp;
                if let Some(f) = g.features[t].as_mut() { f.expectation = exp; }
                if let Some(fi) = g.feature_indices[t] {
                    self.features[fi].expectation = exp;
                }
            }
        }
    }

    /// 자바 초기 setDensity(): 활성 비생성 특성과 생성자 기대치를 갱신한다.
    pub fn set_density(&mut self) {
        let to_update: Vec<usize> = (0..self.features.len())
            .filter(|&j| self.features[j].active && !self.features[j].is_generated)
            .collect();
        self.update_density_expectations(&to_update);
    }

    /// 생성자 밴드의 특성을 Space.features에 내보내고 인덱스를 돌려준다.
    pub fn export_gen_feature(&mut self, gi: usize, t: usize) -> usize {
        if let Some(idx) = self.gens[gi].feature_indices[t] { return idx; }
        let base = self.gens[gi].base.clone();
        let mut f = if self.gens[gi].hinge {
            Feature::hinge(base, self.gens[gi].thr[t], self.gens[gi].max_val)
        } else {
            Feature::threshold(base, self.gens[gi].thr[t])
        };
        f.is_generated = true;
        f.beta = self.gens[gi].beta;
        f.sample_expectation = self.gens[gi].sample_expectation[t];
        f.sample_deviation = self.gens[gi].sample_deviation[t];
        f.expectation = self.gens[gi].feature_expectations[t];
        let idx = self.features.len();
        self.features.push(f);
        self.gens[gi].features[t] = Some(self.features[idx].clone());
        self.gens[gi].feature_indices[t] = Some(idx);
        self.ensure_row(idx);
        idx
    }

    pub fn get_density(&self, i: usize) -> f64 { self.density[i] }

    pub fn linear_predictor_at(&self, s: &Sample) -> f64 {
        let mut lp = 0.0;
        for f in self.features.iter() {
            if !f.has_data(s) { return -1.0; }
            lp += f.lambda * f.eval_sample(s, &self.grids);
        }
        lp
    }

    pub fn l1reg(&self) -> f64 {
        self.features.iter().map(|f| f.lambda.abs() * f.sample_deviation).sum()
    }

    pub fn loss(&self) -> f64 {
        let sum: f64 = self.features.iter().map(|f| f.lambda * f.sample_expectation).sum();
        -sum + self.lp_norm + self.density_norm.jlog()
    }

    pub fn entropy_val(&self) -> f64 {
        // 자바 FeaturedSpace.getEntropy: -sum d*ln(d), d는 정규화 밀도.
        let mut e = 0.0;
        for i in 0..self.num_points {
            let d = self.density[i] / self.density_norm;
            if d > 0.0 { e += -d * d.jlog(); }
        }
        e
    }

    /// 자바 FeaturedSpace.increaseLambda(h, alpha, toUpdate).
    pub fn increase_lambda(&mut self, idx: usize, alpha: f64, to_update: &[usize]) {
        if alpha == 0.0 { return; }
        self.ensure_row(idx);
        self.features[idx].lambda += alpha;
        for i in 0..self.num_points {
            self.lp[i] += alpha * self.xmat[idx][i];
            if i == 0 || self.lp[i] > self.lp_norm { self.lp_norm = self.lp[i]; }
        }
        self.update_density_expectations(to_update);
    }

    /// 자바 FeaturedSpace.increaseLambda(alpha[], toUpdate).
    pub fn increase_lambda_many(&mut self, alpha: &[f64], to_update: &[usize]) {
        for j in 0..self.features.len() {
            if alpha[j] == 0.0 { continue; }
            self.ensure_row(j);
            self.features[j].lambda += alpha[j];
            for i in 0..self.num_points {
                self.lp[i] += alpha[j] * self.xmat[j][i];
            }
        }
        self.set_linear_predictor_normalizer();
        self.update_density_expectations(to_update);
    }

    /// 자바 FeaturedSpace.getAUC의 DeLong 분산: (AUC, 표준편차)를 돌려준다.
    pub fn auc_sd(&self, pres: &[f64], bg: &[f64]) -> (f64, f64) {
        let mut d: Vec<f64> = pres.iter().copied().filter(|v| v.is_finite()).collect();
        let mut y: Vec<f64> = bg.iter().copied().filter(|v| v.is_finite()).collect();
        if d.is_empty() || y.is_empty() { return (f64::NAN, f64::NAN); }
        d.sort_by(|a, b| a.total_cmp(b));
        y.sort_by(|a, b| a.total_cmp(b));
        let (dn, yn) = (d.len(), y.len());
        let (mut dc, mut yc) = (0usize, 0usize);
        let mut auc2 = 0i64;
        let mut e114 = 0i64;
        let mut e104 = 0i64;
        let mut e014 = 0i64;
        while dc < dn || yc < yn {
            let t = if dc < dn && (yc == yn || d[dc] < y[yc]) { d[dc] } else { y[yc] };
            let (mut de, mut ye) = (0i64, 0i64);
            while dc < dn && d[dc] == t { de += 1; dc += 1; }
            while yc < yn && y[yc] == t { ye += 1; yc += 1; }
            let g = (dn - dc) as i64;
            let l = yc as i64 - ye;
            auc2 += de * l * 2 + de * ye;
            e114 += de * l * 4 + de * ye;
            e104 += de * (l * (l - 1) * 2 + ye * (ye - 1) / 2 + l * ye * 2);
            e014 += ye * (g * (g - 1) * 2 + de * (de - 1) / 2 + g * de * 2);
        }
        let auc = auc2 as f64 / (dn as f64 * yn as f64 * 2.0);
        let e10 = e104 as f64 / (2.0 * dn as f64 * yn as f64 * (yn as f64 - 1.0)) - auc * auc;
        let e01 = e014 as f64 / (2.0 * dn as f64 * (dn as f64 - 1.0) * yn as f64) - auc * auc;
        let e11 = e114 as f64 / (4.0 * dn as f64 * yn as f64) - auc * auc;
        let variance = ((yn as f64 - 1.0) * e10 + (dn as f64 - 1.0) * e01 + e11) / (dn as f64 * yn as f64);
        let sd = if dn == 1 { -1.0 } else { variance.max(0.0).sqrt() };
        (auc, sd)
    }

    pub fn auc(&self, pres: &[f64], bg: &[f64]) -> f64 {
        // 결측(NaN)은 원본과 같이 AUC 계산에서 제외한다.
        let mut d: Vec<f64> = pres.iter().copied().filter(|v| v.is_finite()).collect();
        let mut y: Vec<f64> = bg.iter().copied().filter(|v| v.is_finite()).collect();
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

    /// 자바 FeaturedSpace.aucmax: 테스트 AUC의 최대치(결측 제외, 자바는 정수 누적).
    pub fn auc_max(&self, pres: &[f64], bg: &[f64]) -> f64 {
        let mut d: Vec<f64> = pres.iter().copied().filter(|v| v.is_finite()).collect();
        let mut y: Vec<f64> = bg.iter().copied().filter(|v| v.is_finite()).collect();
        if d.is_empty() || y.is_empty() { return f64::NAN; }
        d.sort_by(|a, b| a.total_cmp(b));
        y.sort_by(|a, b| a.total_cmp(b));
        let (dn, yn) = (d.len(), y.len());
        let (mut dc, mut yc) = (0usize, 0usize);
        let mut aucmax2: i64 = 0;
        let mut cum = 0f64;
        while dc < dn || yc < yn {
            let t = if dc < dn && (yc == yn || d[dc] < y[yc]) { d[dc] } else { y[yc] };
            let mut ye = 0i64;
            while dc < dn && d[dc] == t { dc += 1; }
            while yc < yn && y[yc] == t { ye += 1; yc += 1; }
            let l = yc as i64 - ye;
            aucmax2 += (t * ye as f64 * (l * 2 + ye) as f64) as i64;
            cum += t * ye as f64;
        }
        aucmax2 as f64 / (cum * yn as f64 * 2.0)
    }
}