//! 2단계 특성 파이프라인 단위 테스트: 다각형·상수 특성, 생성자 캐시, 이진 첫 범주.

use maxent_core::features::{Feature, Kind};
use maxent_core::space::Gen;

fn layer(vals: Vec<f64>) -> Feature {
    // Feature::layer는 격자 인자를 값으로 쓰지 않으므로 1행 격자 파일을 임시로 만든다.
    let path = std::env::temp_dir().join("maxent_feat_test.asc");
    std::fs::write(&path, "ncols 1\nnrows 1\nxllcorner 0\nyllcorner 0\ncellsize 1\nNODATA_value -9999\n0\n").unwrap();
    let grid = maxent_core::grid::Grid::from_asc(&path.to_string_lossy(), -9999.0).unwrap();
    Feature::layer(&grid, "x", 0, vals)
}

#[test]
fn 다각형_특성_값과_이름() {
    let f = Feature::polyhedral(layer(vec![0.0, 1.0, 2.0]));
    assert!(f.name.ends_with("^p"), "{}", f.name);
    let vals: Vec<f64> = (0..3).map(|p| f.eval_point(p, &[])).collect();
    // 자바 PolyhedralFeature: (v - v*v)/4.
    assert!((vals[0] - 0.0).abs() < 1e-12);
    assert!((vals[1] - 0.0).abs() < 1e-12);
    assert!((vals[2] + 0.5).abs() < 1e-12);
    // 자바 getType: 다각형은 제곱으로 본다.
    assert_eq!(f.effective_kind(), Kind::Square);
}

#[test]
fn 상수_특성_값() {
    let f = Feature::constant(2.5, 4);
    for p in 0..4 { assert_eq!(f.eval_point(p, &[]), 2.5); }
    let g = Feature::constant(1.0, 2);
    assert_eq!(g.eval_point(0, &[]), 1.0);
}

#[test]
fn 생성자_캐시는_원본과_같다() {
    let base = layer(vec![3.0, 1.0, 2.0]);
    let mut g = Gen::new(base.clone(), &[], &[], 1.0, false);
    for p in 0..base.n {
        assert_eq!(g.cached[p], base.eval_point(p, &[]));
    }
    // 임계값은 정렬된 값 사이 간격이 정밀도보다 클 때만 생긴다.
    assert!(!g.thr.is_empty());
    // 캐시된 값으로 평가한 임계 특성이 원본 값과 같은 부울을 준다.
    let f = g.export_feature(0);
    for p in 0..base.n {
        let v = base.eval_point(p, &[]);
        let expect = if v > g.thr[0] { 1.0 } else { 0.0 };
        assert_eq!(f.eval_point(p, &[]), expect);
    }
}

#[test]
fn 이진_첫_범주_표식() {
    let base = layer(vec![5.0, 7.0, 5.0]);
    let vals: Vec<f64> = base.point_vals.clone();
    let mut sorted = vals.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    sorted.dedup();
    for (k, v) in sorted.iter().enumerate() {
        let mut bf = Feature::binary(base.clone(), *v);
        if k == 0 { bf.first_category = true; }
        assert_eq!(bf.eval_point(0, &[]), if base.point_vals[0] == *v { 1.0 } else { 0.0 });
    }
}