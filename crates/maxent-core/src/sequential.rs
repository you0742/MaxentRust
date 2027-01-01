//! 원본 density.Sequential에 대응하는 훈련기.

use crate::features::{Feature, Kind};
use crate::fdlibm::JavaFloat;
use crate::space::Space;

const EPS: f64 = 1e-6;

fn good_alpha_raw(n1: f64, w1: f64, beta1: f64, lambda: f64) -> f64 {
    let w0 = 1.0 - w1;
    let n0 = 1.0 - n1;
    if w0 < EPS || w1 < EPS { return 0.0; }
    let mut alpha = -lambda;
    if n1 - beta1 > EPS {
        let a = ((n1 - beta1) * w0 / ((n0 + beta1) * w1)).jlog();
        if a + lambda > 0.0 { alpha = a; }
    }
    if n0 - beta1 > EPS {
        let a = ((n1 + beta1) * w0 / ((n0 - beta1) * w1)).jlog();
        if a + lambda < 0.0 { alpha = a; }
    }
    if alpha.is_nan() || alpha.is_infinite() { 0.0 } else { alpha }
}

fn delta_loss_bound_raw(n1: f64, w1: f64, beta1: f64, lambda: f64) -> f64 {
    if n1 == -1.0 { return 0.0; }
    let w0 = 1.0 - w1;
    let alpha = good_alpha_raw(n1, w1, beta1, lambda);
    if alpha.is_infinite() { return 0.0; }
    let bound = -n1 * alpha + (w0 + w1 * alpha.jexp()).jlog()
        + beta1 * ((lambda + alpha).abs() - lambda.abs());
    if bound.is_nan() { 0.0 } else { bound }
}

/// 자바 Feature.description: 스케일형(선형·제곱·곱·다각형·스케일·레이어)은
/// "이름: lambda min max", 그 외(힌지·임계·이진)는 "이름 lambda"로 찍는다.
/// 소수부는 자바 NumberFormat 최소 4자리(그룹 쉼표)다.
fn feature_description(f: &Feature) -> String {
    let ek = f.effective_kind();
    let scaled = matches!(ek,
        Kind::Linear | Kind::Square | Kind::Product | Kind::Polyhedral | Kind::Scaled | Kind::Layer);
    if scaled {
        format!("{}: lambda = {} min = {} max = {}", f.name,
            crate::brt::format_java_nf(f.lambda, 4),
            crate::brt::format_java_nf(f.min, 4),
            crate::brt::format_java_nf(f.max, 4))
    } else {
        format!("{} lambda = {}", f.name, crate::brt::format_java_nf(f.lambda, 4))
    }
}

pub struct Sequential<'a> {
    pub x: &'a mut Space,
    max_iterations: usize,
    termination_threshold: f64,
    parallel_update_frequency: usize,
    reg: f64,
    old_loss: f64,
    iteration: usize,
    previous_loss: f64,
    cancel: Option<&'a std::sync::atomic::AtomicBool>,
    /// 자바 Sequential.verbose: 켜면 반복별 학습 진단을 maxent.log에 남긴다.
    verbose: bool,
    /// 자바 Sequential.lasttime/timeIncrement: reportTime의 경과 시간 계산용.
    lasttime: f64,
    time_increment: f64,
    /// 자바 Sequential.startTime: run() 시작 시각. getTime의 기준이다.
    run_start: std::time::Instant,
}

impl<'a> Sequential<'a> {
    pub fn new(x: &'a mut Space, max_iterations: usize, convergence: f64) -> Sequential<'a> {
        for f in x.features.iter_mut() {
            f.last_change = -1;
            f.last_expectation_update = -1;
            f.previous_lambda = f.lambda;
        }
        let reg = x.l1reg();
        Sequential { x, max_iterations, termination_threshold: convergence,
            parallel_update_frequency: 30, reg, old_loss: 0.0, iteration: 0,
            previous_loss: f64::INFINITY, cancel: None,
            verbose: false, lasttime: 0.0, time_increment: 0.0,
            run_start: std::time::Instant::now() }
    }

    /// 자바 Sequential.verbose 설정. 켜면 학습 진단을 maxent.log에 남긴다.
    pub fn set_verbose(&mut self, v: bool) { self.verbose = v; }

    /// 자바 Sequential.getTime: run() 시작 이후 경과 초를 구하고 timeIncrement를 갱신한다.
    /// 자바는 currentTimeMillis 기준이라 밀리초 정밀도이므로 러스트도 밀리초로 자른다.
    fn get_time(&mut self) -> f64 {
        let time = (self.run_start.elapsed().as_secs_f64() * 1000.0).round() / 1000.0;
        self.time_increment = if self.lasttime == 0.0 { time } else { time - self.lasttime };
        self.lasttime = time;
        time
    }

    /// 자바 Sequential.reportTime: "{이름}: {경과초} {증가분}"을 찍는다.
    fn report_time(&mut self, s: &str) {
        if self.verbose {
            let t = self.get_time();
            crate::log::echoln(&format!("{}: {} {}", s,
                crate::brt::java_double_string(t),
                crate::brt::format_java_nf(self.time_increment, 6)));
        }
    }

    /// 자바 Sequential.describeIteration: 반복 요약, 특성 설명, alpha 줄을 찍는다.
    /// idx가 None이면 요약 행만 찍는다(학습 종료 시).
    fn describe_iteration(&mut self, idx: Option<usize>, new_loss: f64, old_loss: f64,
        alpha: f64, loss_bound: f64, cnt: usize) {
        let t = self.get_time();
        crate::log::echoln(&format!("{}: time = {} loss = {}", cnt,
            crate::brt::format_java_nf(t, 6),
            crate::brt::format_java_nf(new_loss, 6)));
        if let Some(idx) = idx {
            let f = &self.x.features[idx];
            crate::log::echoln(&feature_description(f));
            let (n1, w1) = (f.sample_expectation, f.expectation);
            crate::log::echoln(&format!("alpha = {} lossBound = {} W1 = {} N1 = {} deltaLoss = {}",
                crate::brt::format_java_nf(alpha, 6),
                crate::brt::format_java_nf(loss_bound, 6),
                crate::brt::format_java_nf(w1, 6),
                crate::brt::format_java_nf(n1, 6),
                crate::brt::format_java_nf(new_loss - old_loss, 6)));
        }
    }

    /// 취소 플래그: 설정하면 다음 반복에서 학습을 멈춘다.
    pub fn set_cancel(&mut self, c: &'a std::sync::atomic::AtomicBool) { self.cancel = Some(c); }

    fn loss(&self) -> f64 { self.x.loss() + self.reg }

    fn set_reg(&mut self) { self.reg = self.x.l1reg(); }

    fn deriv(&self, f: &Feature) -> f64 {
        let (n1, w1, b) = (f.sample_expectation, f.expectation, f.sample_deviation);
        let u = w1 - n1;
        if f.lambda > 0.0 { u + b }
        else if f.lambda < 0.0 { u - b }
        else if u + b > 0.0 { u + b }
        else if u - b < 0.0 { u - b }
        else { 0.0 }
    }

    fn good_alpha(&self, f: &Feature) -> f64 {
        good_alpha_raw(f.sample_expectation, f.expectation, f.sample_deviation, f.lambda)
    }

    pub fn delta_loss_bound(&self, f: &Feature) -> f64 {
        if !f.active { return 0.0; }
        delta_loss_bound_raw(f.sample_expectation, f.expectation, f.sample_deviation, f.lambda)
    }

    fn newton_step_at(&mut self, idx: usize) -> f64 {
        let (q, lambda, deriv) = {
            let f = &self.x.features[idx];
            (f.expectation, f.lambda, self.deriv(f))
        };
        let mut uthu = 0.0;
        for i in 0..self.x.num_points {
            let e = self.x.xmat[idx][i];
            uthu += self.x.density[i] * e * e;
        }
        let uthu = uthu / self.x.density_norm - q * q;
        if uthu < EPS * EPS { return 0.0; }
        let mut step = -deriv / uthu;
        if (step + lambda) * lambda < 0.0 {
            if self.verbose {
                crate::log::echoln(&format!("Reducing newton stepsize from {} to {}",
                    crate::brt::java_double_string(step), crate::brt::java_double_string(-lambda)));
            }
            step = -lambda;
        }
        self.report_time("NewtonStep");
        step
    }

    /// 자바 newtonStep(double[] u): 특성 방향 u에 대한 뉴턴 스텝 크기.
    fn newton_step_direction(&mut self, u: &[f64]) -> f64 {
        let mut idxs: Vec<usize> = vec![];
        let mut uu: Vec<f64> = vec![];
        for (j, &v) in u.iter().enumerate() {
            if v != 0.0 { idxs.push(j); uu.push(v); }
        }
        let m = idxs.len();
        if self.verbose {
            crate::log::echoln(&format!("Updating {} features", m));
        }
        let mut sum = vec![0.0; m];
        let (mut u_thu, mut u_ty) = (0.0, 0.0);
        for i in 0..self.x.num_points {
            let density = self.x.density[i];
            let mut ftu = 0.0;
            for k in 0..m {
                let val = self.x.xmat[idxs[k]][i];
                ftu += uu[k] * val;
                sum[k] += density * val;
            }
            u_thu += density * ftu * ftu;
            u_ty += density * ftu;
        }
        for k in 0..m {
            let j = idxs[k];
            self.x.features[j].expectation = sum[k] / self.x.density_norm;
            self.x.features[j].last_expectation_update = self.iteration as i64;
        }
        let dn = self.x.density_norm;
        u_ty /= dn;
        u_thu = u_thu / dn - u_ty * u_ty;
        if u_thu < EPS * EPS { return 0.0; }
        let derivs: Vec<f64> = self.x.features.iter().map(|f| self.deriv(f)).collect();
        let mut xty = 0.0;
        for j in 0..derivs.len() { xty += derivs[j] * u[j]; }
        let mut step_size = -xty / u_thu;
        for j in 0..self.x.features.len() {
            let lambdaj = self.x.features[j].lambda;
            if (step_size * u[j] + lambdaj) * lambdaj < 0.0 {
                if self.verbose {
                    crate::log::echoln(&format!("Reducing stepsize from {} to {}",
                        crate::brt::java_double_string(step_size),
                        crate::brt::java_double_string(-lambdaj / u[j])));
                }
                step_size = -lambdaj / u[j];
            }
        }
        if self.verbose {
            crate::log::echoln(&format!("Newton: returning {} ", crate::brt::java_double_string(step_size)));
        }
        step_size
    }

    fn new_loss_change(&self, f: &Feature, alpha: f64) -> f64 {
        let mut z = 0.0;
        for i in 0..self.x.num_points {
            z += self.x.density[i] * (alpha * f.eval_point(i, &self.x.grids)).jexp();
        }
        -alpha * f.sample_expectation + z.jlog()
            + ((f.lambda + alpha).abs() - f.lambda.abs()) * f.sample_deviation
    }

    fn search_alpha(&self, f: &Feature, alpha: f64) -> f64 {
        let mut alpha = alpha;
        let mut current = self.new_loss_change(f, alpha);
        loop {
            let try_loss = self.new_loss_change(f, alpha * 4.0);
            if try_loss >= current { break; }
            if try_loss.is_nan() || try_loss.is_infinite() { break; }
            current = try_loss;
            alpha *= 4.0;
        }
        let t2 = self.new_loss_change(f, alpha * 2.0);
        if t2 < current && !t2.is_nan() && !t2.is_infinite() { alpha *= 2.0; }
        alpha
    }

    fn reduce_alpha(&self, alpha: f64) -> f64 {
        if self.iteration < 10 { alpha / 50.0 }
        else if self.iteration < 20 { alpha / 10.0 }
        else if self.iteration < 50 { alpha / 3.0 }
        else { alpha }
    }

    /// 자바 getBestFeature: 기저 특성과 생성자 밴드를 함께 경합시킨다.
    fn get_best_feature(&mut self) -> Option<usize> {
        let mut best_lb = 1.0;
        let mut best_base: Option<usize> = None;
        let mut best_gen: Option<(usize, usize)> = None;
        for j in 0..self.x.features.len() {
            let f = &self.x.features[j];
            if f.active && !f.is_generated {
                let lb = delta_loss_bound_raw(f.sample_expectation, f.expectation, f.sample_deviation, f.lambda);
                if lb < best_lb { best_base = Some(j); best_lb = lb; }
            }
        }
        for gi in 0..self.x.gens.len() {
            let (first, last) = {
                let g = &self.x.gens[gi];
                (g.thr_first, g.thr_last.min(g.thr.len()))
            };
            for t in first..last {
                let g = &self.x.gens[gi];
                let lambda = match g.feature_indices[t] {
                    Some(idx) => self.x.features[idx].lambda,
                    None => g.features[t].as_ref().map(|f| f.lambda).unwrap_or(0.0),
                };
                let lb = delta_loss_bound_raw(
                    g.sample_expectation[t], g.feature_expectations[t],
                    g.sample_deviation[t], lambda);
                if lb < best_lb {
                    best_gen = Some((gi, t));
                    best_base = None;
                    best_lb = lb;
                }
            }
        }
        if let Some((gi, t)) = best_gen {
            let idx = self.x.export_gen_feature(gi, t);
            return Some(idx);
        }
        best_base
    }

    fn features_to_update(&self) -> Vec<usize> {
        let mut list: Vec<usize> = vec![];
        let mut dlb: Vec<f64> = vec![];
        let it = self.iteration as i64;
        for j in 0..self.x.features.len() {
            let f = &self.x.features[j];
            if f.active && !f.is_generated
                && (it < f.last_change + 10 || j % 20 == self.iteration % 20) {
                list.push(j);
            }
            dlb.push(self.delta_loss_bound(f));
        }
        // 자바 Sequential.featuresToUpdate: deltaLossBound을 DoubleIndexSort로 오름차순 정렬한다.
        let order = crate::sorts::DoubleIndexSort::sort(&dlb);
        for j in order.into_iter().take(5) {
            let f = &self.x.features[j];
            if f.active && !f.is_generated && !list.contains(&j) { list.push(j); }
        }
        if self.verbose {
            crate::log::echoln(&format!("Updating {} features", list.len()));
        }
        list
    }

    fn set_feature_expectation(&mut self, idx: usize) {
        let mut sum = 0.0;
        for i in 0..self.x.num_points {
            sum += self.x.density[i] * self.x.xmat[idx][i];
        }
        self.x.features[idx].expectation = sum / self.x.density_norm;
        self.x.features[idx].last_expectation_update = self.iteration as i64;
    }

    fn increase_lambda_single(&mut self, idx: usize, alpha: f64, to_update: &[usize]) -> f64 {
        let f = &self.x.features[idx];
        self.reg += ((f.lambda + alpha).abs() - f.lambda.abs()) * f.sample_deviation;
        self.x.increase_lambda(idx, alpha, to_update);
        self.report_time("increaseLambda");
        for &j in to_update {
            self.x.features[j].last_expectation_update = self.iteration as i64;
        }
        self.loss()
    }

    fn increase_lambda_vec(&mut self, alpha: &[f64], to_update: &[usize]) -> f64 {
        self.x.increase_lambda_many(alpha, to_update);
        for &j in to_update {
            self.x.features[j].last_expectation_update = self.iteration as i64;
        }
        self.set_reg();
        self.loss()
    }

    fn do_sequential_update(&mut self, idx: usize) -> f64 {
        let old_lambda = self.x.features[idx].lambda;
        let mut alpha;
        let mut new_loss;
        if !self.x.features[idx].is_generated
            && self.x.features[idx].last_expectation_update != self.iteration as i64 - 1 {
            self.set_feature_expectation(idx);
        }
        self.x.features[idx].last_change = self.iteration as i64;
        let to_update = self.features_to_update();
        let dlb = self.delta_loss_bound(&self.x.features[idx]);
        if self.x.features[idx].is_binary {
            alpha = self.good_alpha(&self.x.features[idx]);
            alpha = self.reduce_alpha(alpha);
            new_loss = self.increase_lambda_single(idx, alpha, &to_update);
        } else {
            alpha = self.newton_step_at(idx);
            alpha = self.reduce_alpha(alpha);
            new_loss = self.increase_lambda_single(idx, alpha, &to_update);
            if new_loss - self.old_loss > dlb {
                if self.verbose {
                    crate::log::echoln(&format!("Undoing: newLoss {}, oldLoss {}, deltaLossBound {}",
                        crate::brt::java_double_string(new_loss),
                        crate::brt::java_double_string(self.old_loss),
                        crate::brt::java_double_string(dlb)));
                }
                self.increase_lambda_single(idx, -alpha, &[idx]);
                let ga = self.good_alpha(&self.x.features[idx]);
                let a2 = {
                    let f = &self.x.features[idx];
                    self.search_alpha(f, ga)
                };
                alpha = self.reduce_alpha(a2);
                self.report_time("Search");
                new_loss = self.increase_lambda_single(idx, alpha, &to_update);
            }
        }
        if alpha * old_lambda < 0.0 {
            if self.verbose {
                crate::log::echo(&format!("Undoing contribution: was {}",
                    crate::brt::java_double_string(self.x.features[idx].contribution)));
            }
            let c = &mut self.x.features[idx].contribution;
            *c += new_loss - self.old_loss;
            if *c < 0.0 { *c = 0.0; }
            if self.verbose {
                crate::log::echoln(&format!(" now {}",
                    crate::brt::java_double_string(*c)));
            }
        } else {
            self.x.features[idx].contribution += self.old_loss - new_loss;
        }
        if self.verbose {
            self.describe_iteration(Some(idx), new_loss, self.old_loss, alpha, dlb, self.iteration);
        }
        new_loss
    }

    fn do_parallel_update(&mut self) -> f64 {
        let nf = self.x.features.len();
        let mut alpha = vec![0.0; nf];
        let mut contribdelta = vec![0.0; nf];
        for j in 0..nf {
            let f = &mut self.x.features[j];
            if f.is_binary || f.lambda == 0.0 { alpha[j] = 0.0; }
            else { alpha[j] = f.lambda - f.previous_lambda; }
            f.previous_lambda = f.lambda;
            let cd = f.contribution - f.previous_contribution;
            contribdelta[j] = if cd < 0.0 { 0.0 } else { cd };
            f.previous_contribution = f.contribution;
        }
        let step_size = self.newton_step_direction(&alpha);
        for j in 0..nf {
            let lambdaj = self.x.features[j].lambda;
            alpha[j] *= step_size;
            if alpha[j] != -lambdaj && (alpha[j] + lambdaj).abs() < EPS {
                if self.verbose {
                    crate::log::echoln(&format!("Zeroing out {}", self.x.features[j].name));
                }
                alpha[j] = -lambdaj;
            }
        }
        let losswas = self.loss();
        let to_update = self.features_to_update();
        let mut lossnow = self.increase_lambda_vec(&alpha, &to_update);
        if self.verbose {
            crate::log::echoln(&format!("Loss was {}, now {}, delta {}",
                crate::brt::java_double_string(losswas),
                crate::brt::java_double_string(lossnow),
                crate::brt::format_java_nf(lossnow - losswas, 6)));
        }
        if lossnow > losswas {
            if self.verbose { crate::log::echoln("Undoing..."); }
            for a in alpha.iter_mut() { *a = -*a; }
            lossnow = self.increase_lambda_vec(&alpha, &to_update);
            if self.verbose {
                crate::log::echoln(&format!(" loss back to {}",
                    crate::brt::java_double_string(lossnow)));
            }
        } else {
            let deltaloss = losswas - lossnow;
            let mut contribsum = 0.0;
            for j in 0..nf { if alpha[j] != 0.0 { contribsum += contribdelta[j]; } }
            for j in 0..nf {
                if alpha[j] != 0.0 && contribsum > 0.0 {
                    self.x.features[j].contribution += deltaloss * contribdelta[j] / contribsum;
                }
            }
        }
        self.report_time("parallelUpdate");
        lossnow
    }

    fn termination_test(&mut self, new_loss: f64) -> bool {
        if self.iteration == 0 { self.previous_loss = new_loss; return false; }
        if self.iteration % 20 != 0 { return false; }
        if self.previous_loss - new_loss < self.termination_threshold {
            if self.verbose {
                crate::log::echoln(&format!("Converged after {} iterations", self.iteration));
            }
            return true;
        }
        let gain = (self.x.num_points as f64).jlog() - new_loss;
        if gain > 10000.0 {
            crate::log::echoln("Terminated because gain exceeded 10000");
            return true;
        }
        self.previous_loss = new_loss;
        false
    }

    /// 완료된 갱신 횟수(자바 Iterations 열).
    pub fn iteration_count(&self) -> usize { self.iteration + 1 }

    pub fn run(&mut self, on_iteration: Option<&dyn Fn(usize)>) -> f64 {
        // 자바 run()은 시작 시각을 갱신하고 lasttime을 0으로 되돌린다.
        self.run_start = std::time::Instant::now();
        self.lasttime = 0.0;
        self.time_increment = 0.0;
        let mut new_loss = self.loss();
        crate::log::echoln(&format!("Initial loss: {}", crate::brt::java_double_string(new_loss)));
        // 자바는 루프가 정상 종료하면 iteration이 maxIterations가 된 뒤
        // describeIteration(null, ...)을 찍는다..break로 끝난 경우는 그 iteration 값.
        let mut normal_end = true;
        for it in 0..self.max_iterations {
            self.iteration = it;
            self.old_loss = new_loss;
            if let Some(cb) = on_iteration { cb(it); }
            if let Some(c) = self.cancel {
                if c.load(std::sync::atomic::Ordering::Relaxed) { normal_end = false; break; }
            }
            if it > 0 && self.parallel_update_frequency > 0 && it % self.parallel_update_frequency == 0 {
                new_loss = self.do_parallel_update();
            } else {
                match self.get_best_feature() {
                    Some(j) => new_loss = self.do_sequential_update(j),
                    None => { normal_end = false; break; }
                }
            }
            if self.termination_test(new_loss) { normal_end = false; break; }
        }
        let final_cnt = if normal_end { self.max_iterations } else { self.iteration };
        self.describe_iteration(None, new_loss, -1.0, -1.0, -1.0, final_cnt);
        self.loss()
    }
}
