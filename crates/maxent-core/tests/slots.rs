//! 멀티코어 실행 중 코어별 진행 슬롯이 실제로 갱신되는지 확인한다.

use maxent_core::engine;
use maxent_core::grid::Grid;
use maxent_core::samples::read_points;
use std::path::Path;
use std::sync::atomic::Ordering;

#[test]
fn 코어_슬롯_실행중_갱신() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..").to_path_buf();
    let points = read_points(&root.join("01.SpeicesLIST/Kaloula_borealis.csv").to_string_lossy());
    let mut names = vec![];
    let mut grids = vec![];
    let mut paths: Vec<_> = std::fs::read_dir(root.join("02.ASCII_DATA/GCM-Current/SSP-Current/Present")).unwrap()
        .filter_map(|e| e.ok()).map(|e| e.path())
        .filter(|p| p.extension().map(|x| x == "asc").unwrap_or(false)).collect();
    paths.sort();
    for p in paths {
        names.push(p.file_stem().unwrap().to_string_lossy().to_string());
        grids.push(Grid::from_asc(&p.to_string_lossy(), -9999.0).unwrap());
    }
    let slots = std::sync::Arc::new((0..4).map(|_| std::sync::atomic::AtomicUsize::new(0)).collect::<Vec<_>>());
    let poll = slots.clone();
    let handle = std::thread::spawn(move || {
        let mut max = 0usize;
        for _ in 0..4000 {
            for s in poll.iter() { max = max.max(s.load(Ordering::Relaxed)); }
            std::thread::sleep(std::time::Duration::from_millis(5));
            if max >= 1_000_000 { break; }
        }
        max
    });
    let out = std::env::temp_dir().join("maxent_slots_test");
    std::fs::create_dir_all(&out).ok();
    let (_acc, _s, _jk) = engine::run_replicates(names, grids, "lqph", &points, &points, 1.0, "cloglog", 0.5,
        4, "subsample", "Kaloula_borealis", &out.to_string_lossy(), 1000, 25, 50, false, false,
        usize::MAX, None, None, slots.clone());
    let max = handle.join().unwrap();
    assert!(max > 0, "슬롯이 실행 중 갱신되지 않음");
}