//! 원본 density.GridSet·GridSetDummy·GridSetFromFile 대응.
//!
//! GridSet은 격자 집합을 특성 집합으로 바꾸는 기반이고, GridSetDummy는 점별
//! featureMap에서 이름을 찾아 0.0 특성을 동적으로 만드는 더미이며,
//! GridSetFromFile은 점 목록 CSV를 읽어 격자처럼 쓰는 로더이다.

use crate::csv::Csv;
use crate::features::Feature;
use crate::grid::Grid;

/// 자바 Layer의 타입 상수.
pub const LAYER_UNKNOWN: i32 = 0;
pub const LAYER_CONT: i32 = 1;
pub const LAYER_CAT: i32 = 2;

/// 자바 SampleSet의 점 목록 열 상수.
const SPECIES_INDEX: usize = 0;
const X_INDEX: usize = 1;
const Y_INDEX: usize = 2;
const FIRST_ENV_VAR: usize = 3;
const NODATA_VALUE: f64 = -9999.0;

// ---------------------------------------------------------------------------
// GridSet
// ---------------------------------------------------------------------------

/// 자바 density.GridSet: 격자와 레이어 집합을 특성으로 바꾼다.
#[derive(Clone)]
pub struct GridSet {
    pub grids: Vec<Grid>,
    /// (레이어 이름, 타입). 타입은 자바 Layer 상수.
    pub layers: Vec<(String, i32)>,
    pub num_points: usize,
    pub dimension: Option<Grid>,
    features: Option<Vec<Feature>>,
}

impl GridSet {
    pub fn new(grids: Vec<Grid>, layers: Vec<(String, i32)>) -> GridSet {
        let num_points = grids.first().map(|g| g.cols * g.rows).unwrap_or(0);
        GridSet { grids, layers, num_points, dimension: None, features: None }
    }

    pub fn get_layers(&self) -> &[(String, i32)] {
        &self.layers
    }

    pub fn get_num_points(&self) -> usize {
        self.num_points
    }

    /// 자바 GridSet.toFeatures: 각 격자를 점 값 특성으로 바꾼다(캐시).
    pub fn to_features(&mut self) -> &[Feature] {
        if self.features.is_none() {
            let mut feats = Vec::new();
            for (i, g) in self.grids.iter().enumerate() {
                let name = self.layers.get(i).map(|l| l.0.clone()).unwrap_or_else(|| g.name.clone());
                let point_vals: Vec<f64> = (0..g.rows * g.cols).map(|k| g.values[k]).collect();
                feats.push(Feature::layer(g, &name, i, point_vals));
            }
            self.features = Some(feats);
        }
        self.features.as_ref().unwrap()
    }

    /// 자바 GridSet.getFeature: 이름으로 특성을 찾는다.
    pub fn get_feature(&mut self, s: &str) -> Option<Feature> {
        self.to_features();
        self.features.as_ref()?.iter().find(|f| f.name == s).cloned()
    }
}

// ---------------------------------------------------------------------------
// GridSetDummy
// ---------------------------------------------------------------------------

/// 자바 GridSetDummy: 각 표본이 featureMap에 매핑한 이름을 동적 특성으로 만든다.
/// 값은 점의 featureMap에서 찾고, 없을 때 0.0을 돌려주는 더미 특성.
#[derive(Default)]
pub struct GridSetDummy {
    feature_names: Vec<String>,
    features: Vec<Feature>,
}

impl GridSetDummy {
    pub fn new() -> GridSetDummy {
        GridSetDummy::default()
    }

    pub fn get_num_points(&self) -> usize {
        0
    }

    /// 자바 GridSetDummy.getFeature: 이름이 없으면 0.0 특성을 새로 만들어 추가한다.
    pub fn get_feature(&mut self, s: &str) -> Feature {
        let idx = match self.feature_names.iter().position(|n| n == s) {
            Some(i) => i,
            None => {
                self.feature_names.push(s.to_string());
                // 점 값이 없는 더미: point_vals가 비어 있으면 0.0을 돌려준다.
                self.features.push(Feature::constant(0.0, 0));
                self.feature_names.len() - 1
            }
        };
        self.features[idx].clone()
    }
}

// ---------------------------------------------------------------------------
// GridSetFromFile
// ---------------------------------------------------------------------------

/// 자바 GridSetFromFile: 점 목록 CSV를 읽어 변수별 값 행렬과 좌표를 만든다.
/// 결측(NODATA_value) 행은 경고 후 건너뛴다.
pub struct GridSetFromFile {
    pub file_name: String,
    pub nvars: usize,
    /// 변수별 값: allvals[점][변수].
    pub allvals: Vec<Vec<f64>>,
    pub varnames: Vec<String>,
    pub varindex: Vec<usize>,
    /// 점 좌표: coords[점] = [x, y].
    pub coords: Vec<[f64; 2]>,
    pub coord_names: [String; 2],
    /// 변수별 레이어 타입(자바 Layer 상수).
    pub layer_types: Vec<i32>,
    features: Option<Vec<Feature>>,
}

impl GridSetFromFile {
    /// 자바 GridSetFromFile(filename, layers). layers가 None이면 헤더의
    /// firstEnvVar 이후 모든 열을 변수로 쓴다.
    pub fn new(file_name: &str, layers: Option<&[(String, i32)]>) -> std::io::Result<GridSetFromFile> {
        let mut csv = Csv::open(file_name)?;
        if let Some(ls) = layers {
            for (name, _) in ls {
                if !csv.has_field(name) || csv.field_index(name) < FIRST_ENV_VAR {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        format!("파일 {}에 변수 {}가 없다", file_name, name),
                    ));
                }
            }
        }
        let nvars = match layers {
            None => csv.headers.len().saturating_sub(FIRST_ENV_VAR),
            Some(ls) => ls.len(),
        };
        let mut varnames = Vec::new();
        let mut varindex = Vec::new();
        let mut layer_types = Vec::new();
        for i in 0..nvars {
            match layers {
                None => {
                    varnames.push(csv.headers[i + FIRST_ENV_VAR].clone());
                    varindex.push(i + FIRST_ENV_VAR);
                    layer_types.push(LAYER_UNKNOWN);
                }
                Some(ls) => {
                    varnames.push(ls[i].0.clone());
                    varindex.push(csv.field_index(&ls[i].0));
                    layer_types.push(ls[i].1);
                }
            }
        }
        if nvars < 1 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("파일 {}에 환경 변수 열이 없다", file_name),
            ));
        }
        let mut allvals: Vec<Vec<f64>> = Vec::new();
        let mut coords: Vec<[f64; 2]> = Vec::new();
        let mut warned_nodata = false;
        while let Some(record) = csv.get_record() {
            let _ = record;
            let mut vals = vec![0.0; nvars];
            let coords_row = [
                csv.get(X_INDEX).unwrap_or("0").parse::<f64>().unwrap_or(0.0),
                csv.get(Y_INDEX).unwrap_or("0").parse::<f64>().unwrap_or(0.0),
            ];
            let mut skip = false;
            for i in 0..nvars {
                let raw = csv.get(varindex[i]).unwrap_or("0");
                let v = raw.parse::<f64>().map_err(|e| {
                    std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string())
                })?;
                vals[i] = v;
                if v == NODATA_VALUE {
                    if !warned_nodata {
                        crate::params::utils::warn2(
                            &format!("파일 {}에 값 {}이(가) 있어 결측 값으로 다룬다", file_name, NODATA_VALUE),
                            "nodataInBackground",
                        );
                        warned_nodata = true;
                    }
                    skip = true;
                }
            }
            if !skip {
                allvals.push(vals);
                coords.push(coords_row);
            }
        }
        let coord_names = [
            csv.headers.get(X_INDEX).cloned().unwrap_or_default(),
            csv.headers.get(Y_INDEX).cloned().unwrap_or_default(),
        ];
        let _ = SPECIES_INDEX;
        Ok(GridSetFromFile {
            file_name: file_name.to_string(),
            nvars,
            allvals,
            varnames,
            varindex,
            coords,
            coord_names,
            layer_types,
            features: None,
        })
    }

    /// 자바 GridSetFromFile.getGrid: 이름에 맞는 변수 열을 1×n 격자로 돌려준다.
    pub fn get_grid(&self, name: &str) -> Option<Grid> {
        let index = self.varnames.iter().position(|n| n == name)?;
        let n = self.allvals.len();
        let mut g = Grid::new(0.0, 0.0, 1.0, n, 1);
        for c in 0..n {
            g.values[c] = self.allvals[c][index];
        }
        g.grid_type = crate::grid::GridType::Double;
        g.nodata = NODATA_VALUE;
        g.name = name.to_string();
        Some(g)
    }

    /// 자바 GridSetFromFile.toFeatures: 각 변수를 점 값 특성으로 만든다(캐시).
    pub fn to_features(&mut self) -> &[Feature] {
        if self.features.is_none() {
            let mut feats = Vec::new();
            for i in 0..self.nvars {
                let point_vals: Vec<f64> = self.allvals.iter().map(|row| row[i]).collect();
                let mut f = Feature::layer(&Grid::new(0.0, 0.0, 1.0, 0, 0), &self.varnames[i], i, point_vals);
                f.var = self.varnames[i].clone();
                feats.push(f);
            }
            self.features = Some(feats);
        }
        self.features.as_ref().unwrap()
    }

    pub fn get_feature(&mut self, s: &str) -> Option<Feature> {
        self.to_features();
        self.features.as_ref()?.iter().find(|f| f.name == s).cloned()
    }

    pub fn get_num_points(&self) -> usize {
        self.allvals.len()
    }
}