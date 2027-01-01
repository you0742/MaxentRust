//! 원본 density.Feature 계층에 대응하는 특성.

use crate::grid::Grid;
use crate::samples::Sample;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Layer,
    Linear,
    Square,
    Product,
    Threshold,
    Hinge,
    Polyhedral,
    Binary,
    Scaled,
    Clamped,
    Const,
    Rev,
}

#[derive(Clone)]
pub struct Feature {
    pub name: String,
    pub var: String,
    pub kind: Kind,
    pub n: usize,
    pub layer_idx: usize,
    pub point_vals: Vec<f64>,
    pub base: Option<Box<Feature>>,
    pub base2: Option<Box<Feature>>,
    pub lambda: f64,
    pub beta: f64,
    pub sample_expectation: f64,
    pub sample_deviation: f64,
    pub expectation: f64,
    pub previous_lambda: f64,
    pub previous_contribution: f64,
    pub contribution: f64,
    pub last_change: i64,
    pub last_expectation_update: i64,
    pub active: bool,
    pub is_binary: bool,
    /// 자바 BinaryFeature.isFirstCategory: 범주별 첫 이진 특성(마스크용).
    pub first_category: bool,
    pub is_generated: bool,
    pub thr: f64,
    pub min: f64,
    pub max: f64,
    pub target: f64,
    /// 자바 ConstFeature의 상수 값. 기본 1.0.
    pub cval: f64,
}

impl Feature {
    fn leaf(name: &str, var: &str, kind: Kind, n: usize) -> Feature {
        Feature {
            name: name.to_string(), var: var.to_string(), kind, n,
            layer_idx: 0, point_vals: vec![], base: None, base2: None,
            lambda: 0.0, beta: 0.0, sample_expectation: 0.0, sample_deviation: 0.0,
            expectation: 0.0, previous_lambda: 0.0, previous_contribution: 0.0,
            contribution: 0.0, last_change: -1, last_expectation_update: -1,
            active: true, is_binary: false, first_category: false, is_generated: false,
            thr: 0.0, min: 0.0, max: 1.0, target: 0.0, cval: 1.0,
        }
    }

    pub fn layer(_grid: &Grid, name: &str, idx: usize, point_vals: Vec<f64>) -> Feature {
        let mut f = Feature::leaf(name, name, Kind::Layer, point_vals.len());
        f.layer_idx = idx;
        f.point_vals = point_vals;
        f
    }

    /// 점 값 없이 이름과 레이어 인덱스만 갖는 Layer 특성. lambdas 복원 경로에서 쓴다.
    pub fn layer_ref(name: &str, idx: usize) -> Feature {
        let mut f = Feature::leaf(name, name, Kind::Layer, 0);
        f.layer_idx = idx;
        f
    }
    /// 저장된 min/max를 그대로 쓰는 Scaled 래퍼. 점 값이 없는 복원 경로에서 쓴다.
    pub fn scaled_manual(f: Feature, min: f64, max: f64) -> Feature {
        let mut g = Feature::leaf(&f.name, &f.var, Kind::Scaled, f.n);
        g.base = Some(Box::new(f));
        g.min = min; g.max = max;
        g
    }
    pub fn linear(f: Feature) -> Feature {
        let mut g = Feature::leaf(&f.name, &f.var, Kind::Linear, f.n);
        g.base = Some(Box::new(f));
        g
    }
    pub fn square(f: Feature) -> Feature {
        let mut g = Feature::leaf(&(f.name.clone() + "^2"), &f.var, Kind::Square, f.n);
        g.base = Some(Box::new(f));
        g
    }
    /// 자바 PolyhedralFeature: 이름은 원본 이름에 ^p, 값은 (v - v*v)/4.
    pub fn polyhedral(f: Feature) -> Feature {
        let mut g = Feature::leaf(&(f.name.clone() + "^p"), &f.var, Kind::Polyhedral, f.n);
        g.base = Some(Box::new(f));
        g
    }
    pub fn product(a: Feature, b: Feature) -> Feature {
        let mut g = Feature::leaf(&(a.name.clone() + "*" + &b.name), &a.var, Kind::Product, a.n);
        g.base = Some(Box::new(a));
        g.base2 = Some(Box::new(b));
        g
    }
    pub fn threshold(f: Feature, thr: f64) -> Feature {
        let mut g = Feature::leaf(&format!("({}<{})", thr, f.name), &f.var, Kind::Threshold, f.n);
        g.base = Some(Box::new(f));
        g.thr = thr;
        g.is_binary = true;
        g
    }
    pub fn hinge(f: Feature, min: f64, max: f64) -> Feature {
        let mut g = Feature::leaf(&format!("'{}", f.name), &f.var, Kind::Hinge, f.n);
        g.base = Some(Box::new(f));
        g.min = min; g.max = max;
        g
    }
    pub fn binary(f: Feature, target: f64) -> Feature {
        let mut g = Feature::leaf(&format!("({}={})", f.name, target), &f.var, Kind::Binary, f.n);
        g.base = Some(Box::new(f));
        g.target = target;
        g.is_binary = true;
        g
    }
    pub fn scaled(f: Feature) -> Feature {
        let (mut mn, mut mx) = (f64::MAX, f64::MIN);
        for i in 0..f.n { let v = f.eval_point(i, &[]); if v < mn { mn = v; } if v > mx { mx = v; } }
        let mut g = Feature::leaf(&f.name, &f.var, Kind::Scaled, f.n);
        g.base = Some(Box::new(f));
        g.min = mn; g.max = mx;
        g
    }
    pub fn clamped(f: Feature, min: f64, max: f64) -> Feature {
        let mut g = Feature::leaf(&f.name, &f.var, Kind::Clamped, f.n);
        g.base = Some(Box::new(f));
        g.min = min; g.max = max;
        g
    }
    /// 자바 ConstFeature: 모든 점에서 같은 상수 c를 돌려준다.
    pub fn constant(c: f64, n: usize) -> Feature {
        let mut g = Feature::leaf("const", "const", Kind::Const, n);
        g.cval = c;
        g
    }
    pub fn rev(f: Feature) -> Feature {
        let mut g = Feature::leaf(&(f.name.clone() + "__rev"), &f.var, Kind::Rev, f.n);
        g.base = Some(Box::new(f));
        g
    }

    pub fn eval_point(&self, p: usize, grids: &[Grid]) -> f64 {
        match self.kind {
            Kind::Layer => self.point_vals[p],
            Kind::Const => self.cval,
            Kind::Product => self.base.as_ref().unwrap().eval_point(p, grids)
                * self.base2.as_ref().unwrap().eval_point(p, grids),
            _ => {
                let v = self.base.as_ref().unwrap().eval_point(p, grids);
                self.map(v)
            }
        }
    }

    pub fn eval_sample(&self, s: &Sample, grids: &[Grid]) -> f64 {
        match self.kind {
            Kind::Layer => *s.vals.get(&self.name).unwrap_or(&f64::NAN),
            Kind::Const => self.cval,
            Kind::Product => self.base.as_ref().unwrap().eval_sample(s, grids)
                * self.base2.as_ref().unwrap().eval_sample(s, grids),
            _ => {
                let v = self.base.as_ref().unwrap().eval_sample(s, grids);
                self.map(v)
            }
        }
    }

    pub fn eval_vals(&self, vals: &[f64]) -> f64 {
        self.eval_vals_clamp(vals, true)
    }

    /// 클램프 여부만 고른 평가. clamp=false면 Clamped가 원값을 그대로 쓴다(비클램핑 예측용).
    pub fn eval_vals_clamp(&self, vals: &[f64], clamp: bool) -> f64 {
        match self.kind {
            Kind::Layer => vals[self.layer_idx],
            Kind::Const => self.cval,
            Kind::Product => self.base.as_ref().unwrap().eval_vals_clamp(vals, clamp)
                * self.base2.as_ref().unwrap().eval_vals_clamp(vals, clamp),
            _ => {
                let v = self.base.as_ref().unwrap().eval_vals_clamp(vals, clamp);
                if self.kind == Kind::Clamped && !clamp { v } else { self.map(v) }
            }
        }
    }

    fn map(&self, v: f64) -> f64 {
        match self.kind {
            Kind::Square => v * v,
            Kind::Threshold => if v > self.thr { 1.0 } else { 0.0 },
            Kind::Hinge => if v > self.min { (v - self.min) / (self.max - self.min) } else { 0.0 },
            Kind::Binary => if v == self.target { 1.0 } else { 0.0 },
            Kind::Polyhedral => (v - v * v) / 4.0,
            Kind::Scaled => {
                let scale = self.max - self.min;
                let scale = if scale == 0.0 { 1.0 } else { scale };
                (v - self.min) / scale
            }
            Kind::Clamped => v.clamp(self.min, self.max),
            Kind::Rev => -v,
            _ => v,
        }
    }

    /// 자바 Feature.getType처럼 Scaled/Clamped/Rev 래퍼를 벗긴 실제 특성 종류.
    /// 계수 파일의 스킵 규칙(LINEAR·첫 이진 범주 보존)에 쓴다.
    pub fn effective_kind(&self) -> Kind {
        // 자바 getType: PolyhedralFeature는 SquareFeature의 하위 클래스라 SQUARE로 본다.
        if self.kind == Kind::Polyhedral { return Kind::Square; }
        let mut f = self;
        loop {
            match f.kind {
                Kind::Scaled | Kind::Clamped | Kind::Rev => match &f.base {
                    Some(b) => f = b,
                    None => break,
                },
                _ => break,
            }
        }
        f.kind
    }

    pub fn has_data(&self, s: &Sample) -> bool {
        match self.kind {
            Kind::Layer => s.has(&self.name),
            Kind::Const => true,
            _ => self.base.as_ref().unwrap().has_data(s),
        }
    }
}