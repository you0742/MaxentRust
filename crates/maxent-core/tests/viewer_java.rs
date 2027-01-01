//! 7단계 뷰어·파일 선택 대조 테스트. 자바 기준값은 jjs로 실측해 고정했다.
//! 데이터는 저장소 루트의 표본·레이어를 그대로 사용한다.

use maxent_core::grid::LazyGrid;
use maxent_core::viewer::{grid_zoom_color, list_layer_names, swd_species_names, ShrunkGrid, ZoomView};
use std::path::{Path, PathBuf};

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..").to_path_buf()
}

fn bio1() -> PathBuf {
    data_dir().join("02.ASCII_DATA/GCM-Current/SSP-Current/Present/bio1.asc")
}

#[test]
fn 축소_격자_자바_대조() {
    // 자바 실측: 원본 661x872, 셀 0.0083333333333333.
    // 한계 300 → 220x290, 셀 0.0249999999999999, eval(0,0)=-9999, eval(110,145)=11.162500381469727.
    // 한계 400·500 → 330x436, 셀 0.0166666666666666, eval(0,0)=-9999, eval(165,218)=11.329170227050781.
    let path = bio1().to_string_lossy().to_string();
    let mut s = ShrunkGrid::new(LazyGrid::new(&path).unwrap(), 300);
    assert_eq!(s.rows, 220);
    assert_eq!(s.cols, 290);
    assert!((s.cell - 0.0249999999999999).abs() < 1e-12);
    assert_eq!(s.eval(0, 0).unwrap(), -9999.0);
    assert!((s.eval(110, 145).unwrap() - 11.162500381469727).abs() < 1e-9);

    for max in [400, 500] {
        let mut s = ShrunkGrid::new(LazyGrid::new(&path).unwrap(), max);
        assert_eq!(s.rows, 330);
        assert_eq!(s.cols, 436);
        assert!((s.cell - 0.0166666666666666).abs() < 1e-12);
        assert_eq!(s.eval(0, 0).unwrap(), -9999.0);
        assert!((s.eval(165, 218).unwrap() - 11.329170227050781).abs() < 1e-9);
    }
}

#[test]
fn 색_램프_자바_대조() {
    // 자바 실측: minmax 0, 16.104169845581055.
    // 셀 (330,436) 값 11.329170227050781 → 색 208,255,0. 결측 셀 → 검정(0,0,0).
    let path = bio1().to_string_lossy().to_string();
    // 자바처럼 새 격자에서 셀 값을 읽고, 다른 격자에서 min/max를 스캔한다.
    // LazyGrid는 행 버퍼를 한 행만 보존하므로 스캔 후 되돌아 읽으면 에러가 난다.
    let mut g = LazyGrid::new(&path).unwrap();
    assert!(!g.has_data(0, 0).unwrap());
    let v = g.eval(330, 436).unwrap();
    assert!((v - 11.329170227050781).abs() < 1e-9);
    let mut scan = LazyGrid::new(&path).unwrap();
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    for r in 0..scan.rows {
        for c in 0..scan.cols {
            let val = scan.eval(r, c).unwrap();
            if val == scan.nodata { continue; }
            if val < min { min = val; }
            if val > max { max = val; }
        }
    }
    assert!((min - 0.0).abs() < 1e-12);
    assert!((max - 16.104169845581055).abs() < 1e-9);
    assert_eq!(grid_zoom_color(v, min, max), (208, 255, 0));
}

#[test]
fn 축척_기하_자바_대조() {
    // 자바 실측: 이미지 800x600, 패널 800x600. 재중심 후 중심 300,400.
    // 배율 1.0169491525423728, 시작 -5,-6.
    // 화면 (0,0)→격자 (-5,-6), 역변환 (0,0).
    // 화면 (300,400)→격자 (300,400), 역변환 (300,399).
    // 화면 (599,799)→격자 (604,806), 역변환 (599,798).
    // 2배 축척: 배율 0.5084745762711864, 시작 148,197.
    let z = ZoomView::new(600, 800);
    assert_eq!((z.center_r, z.center_c), (300, 400));
    let (scale, sr, sc) = z.view(800.0, 600.0);
    assert!((scale - 1.0169491525423728).abs() < 1e-12);
    assert_eq!((sr, sc), (-5, -6));
    assert_eq!(z.gridrow(0, scale, sr), -5);
    assert_eq!(z.gridcol(0, scale, sc), -6);
    assert_eq!(z.gridrow(300, scale, sr), 300);
    assert_eq!(z.gridcol(400, scale, sc), 400);
    assert_eq!(z.row2y(300, scale, sr), 300);
    assert_eq!(z.col2x(400, scale, sc), 399);
    assert_eq!(z.gridrow(599, scale, sr), 604);
    assert_eq!(z.gridcol(799, scale, sc), 806);
    assert_eq!(z.row2y(604, scale, sr), 599);
    assert_eq!(z.col2x(806, scale, sc), 798);
    let mut z2 = ZoomView::new(600, 800);
    z2.adjust_zoom(2.0);
    let (scale2, sr2, sc2) = z2.view(800.0, 600.0);
    assert!((scale2 - 0.5084745762711864).abs() < 1e-12);
    assert_eq!((sr2, sc2), (148, 197));
}

#[test]
fn 파일_목록_자바_대조() {
    // 자바 실측: 레이어 디렉터리 .asc 20개, 첫 3개 bio1·bio10·bio11(정렬).
    let dir = data_dir().join("02.ASCII_DATA/GCM-Current/SSP-Current/Present");
    let names = list_layer_names(&dir, &[".asc".to_string()]).unwrap();
    assert_eq!(names.len(), 20);
    assert_eq!(&names[..3], ["bio1", "bio10", "bio11"]);
    // 자바 실측: 표본 CSV의 종 이름은 Kaloula_borealis 하나.
    let csv = data_dir().join("01.SpeicesLIST/Kaloula_borealis.csv");
    let species = swd_species_names(&csv).unwrap();
    assert_eq!(species, vec!["Kaloula_borealis".to_string()]);
}