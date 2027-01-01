//! 자바 MaxEnt 3.4.4 기준 출력과 대조해 검증된 수치를 회귀 방지용으로 고정한다.
//! 데이터는 저장소 루트의 표본·레이어를 그대로 사용한다.

use maxent_core::engine::Engine;
use maxent_core::grid::Grid;
use maxent_core::samples::read_points;
use std::collections::HashSet;
use std::path::Path;

fn data_dir() -> std::path::PathBuf {
    // 크레이트는 maxent-rust/crates/maxent-core 이므로 루트는 세 단계 위다.
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..").to_path_buf()
}

fn fitted() -> Engine {
    let root = data_dir();
    let samples = root.join("01.SpeicesLIST/Kaloula_borealis.csv");
    let layers = root.join("02.ASCII_DATA/GCM-Current/SSP-Current/Present");
    let points = read_points(&samples.to_string_lossy());
    let mut names = vec![];
    let mut grids = vec![];
    let mut paths: Vec<_> = std::fs::read_dir(&layers).unwrap()
        .filter_map(|e| e.ok()).map(|e| e.path())
        .filter(|p| p.extension().map(|x| x == "asc").unwrap_or(false)).collect();
    paths.sort();
    for p in paths {
        names.push(p.file_stem().unwrap().to_string_lossy().to_string());
        grids.push(Grid::from_asc(&p.to_string_lossy(), -9999.0).unwrap());
    }
    let mut eng = Engine::new(names, grids, HashSet::new());
    eng.set_classes("lqph");
    let bg = eng.select_background(1000);
    eng.fit(&points, &bg, 1.0, None);
    eng
}

#[test]
fn 학습_기본_수치() {
    let eng = fitted();
    // 자바 기준: 배경 1000 + 표본 추가분으로 점 1258, AUC 0.8179.
    let space = eng.space().unwrap();
    assert_eq!(space.num_points, 1258);
    assert_eq!(space.num_samples, 260);
    let auc = eng.auc();
    assert!((auc - 0.81790235).abs() < 1e-4, "AUC {}", auc);
}

#[test]
fn 계수_파일_행수() {
    let eng = fitted();
    // 자바 writeWeights는 영 계수를 스킵해 특성 95행, 말미 메타데이터 4행으로 총 99행.
    let space = eng.space().unwrap();
    let nf = space.features.len();
    let mut written = 0;
    for (i, f) in space.features.iter().enumerate() {
        let ek = f.effective_kind();
        let skip = f.lambda == 0.0 && (written > 0 || i + 1 < nf)
            && ek != maxent_core::features::Kind::Linear
            && !(ek == maxent_core::features::Kind::Binary && f.first_category);
        if !skip { written += 1; }
    }
    assert_eq!(written, 95);
}

#[test]
fn 잠키프_이득() {
    let eng = fitted();
    let g = eng.jackknife_gains(1.0);
    let names = eng.layer_names();
    let i1 = names.iter().position(|n| n == "bio1").unwrap();
    let ie = names.iter().position(|n| n == "elev").unwrap();
    // 자바 기준값(반올림 이전 러스트 출력).
    assert!((g[i1] - 0.618636).abs() < 1e-4, "bio1 without {}", g[i1]);
    assert!((g[names.len() + i1] - 0.203379).abs() < 1e-4, "bio1 only {}", g[names.len() + i1]);
    assert!((g[ie] - 0.609937).abs() < 1e-4, "elev without {}", g[ie]);
    assert!((g[names.len() + ie] - 0.330898).abs() < 1e-4, "elev only {}", g[names.len() + ie]);
}

#[test]
fn 투영_격자_크기() {
    let eng = fitted();
    let root = data_dir();
    let proj = root.join("02.ASCII_DATA/GCM-Future/ACCESS-CM2/SSP126/2021-2040");
    let names = eng.layer_names().to_vec();
    let mut pnames = vec![];
    let mut pgrids = vec![];
    let mut paths: Vec<_> = std::fs::read_dir(&proj).unwrap()
        .filter_map(|e| e.ok()).map(|e| e.path())
        .filter(|p| p.extension().map(|x| x == "asc").unwrap_or(false)).collect();
    paths.sort();
    for p in paths {
        pnames.push(p.file_stem().unwrap().to_string_lossy().to_string());
        pgrids.push(Grid::from_asc(&p.to_string_lossy(), -9999.0).unwrap());
    }
    let mut aligned = vec![];
    for n in &names {
        if let Some(k) = pnames.iter().position(|x| x == n) { aligned.push(pgrids[k].clone()); }
    }
    let pred = eng.project(&aligned);
    assert_eq!(pred.len(), aligned[0].cols * aligned[0].rows);
    // 결측 셀은 -9999.
    assert!(pred.iter().any(|v| *v == -9999.0));
}
