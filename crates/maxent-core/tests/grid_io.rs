//! 4단계 격자 타입·이진 IO 단위 테스트.
//! .asc·.mxe·.grd·.bil 왕복, 자바가 쓴 캐시 .mxe 읽기, 지연 로드, GridSetFromFile,
//! 런-길이 부호화를 검증한다.

use maxent_core::grid::{Grid, GridType, LazyGrid};
use maxent_core::gridio::Rle;
use maxent_core::gridset::GridSetFromFile;

fn tmp(name: &str) -> std::path::PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!("maxent_grid_io_{}", name));
    p
}

fn sample_grid() -> Grid {
    // 3열 2행 FLOAT 격자. 한 셀은 결측.
    let mut g = Grid::new(10.0, 20.0, 0.5, 3, 2);
    g.grid_type = GridType::Float;
    g.nodata = -9999.0;
    g.name = "sample".to_string();
    g.values[0] = 1.5;
    g.values[1] = 2.5;
    g.values[2] = 3.5;
    g.values[3] = 4.5;
    g.values[4] = f64::NAN; // 결측
    g.values[5] = 6.5;
    g
}

#[test]
fn asc_mxe_roundtrip() {
    let g = sample_grid();
    let mxe = tmp("roundtrip.mxe");
    g.write_mxe(mxe.to_str().unwrap()).unwrap();
    let back = Grid::from_mxe(mxe.to_str().unwrap()).unwrap();
    assert_eq!(back.cols, 3);
    assert_eq!(back.rows, 2);
    assert!((back.xmin - 10.0).abs() < 1e-12);
    assert!((back.ymin - 20.0).abs() < 1e-12);
    assert!((back.cell - 0.5).abs() < 1e-12);
    assert_eq!(back.grid_type, GridType::Float);
    assert!((back.nodata - (-9999.0)).abs() < 1e-12);
    for i in 0..6 {
        if i == 4 {
            assert!(back.values[i].is_nan(), "결측 셀은 NaN이어야 한다");
        } else {
            assert!((back.values[i] - g.values[i]).abs() < 1e-12, "셀 {} 불일치", i);
        }
    }
    std::fs::remove_file(&mxe).ok();
}

#[test]
fn mxe_short_and_byte_roundtrip() {
    // SHORT 격자.
    let mut gs = Grid::new(0.0, 0.0, 1.0, 4, 2);
    gs.grid_type = GridType::Short;
    gs.nodata = -9999.0;
    for (i, v) in [1i16, -2, 3, 4, 5, 6, 7, 8].iter().enumerate() {
        gs.values[i] = *v as f64;
    }
    gs.values[3] = f64::NAN;
    let mxe = tmp("short.mxe");
    gs.write_mxe(mxe.to_str().unwrap()).unwrap();
    let bs = Grid::from_mxe(mxe.to_str().unwrap()).unwrap();
    assert_eq!(bs.grid_type, GridType::Short);
    assert_eq!(bs.eval_short(0, 0), 1);
    assert_eq!(bs.eval_short(0, 1), -2);
    assert_eq!(bs.eval_short(0, 3), 0); // 결측 셀은 NaN→0으로 읽힘
    assert!(bs.values[3].is_nan());
    std::fs::remove_file(&mxe).ok();

    // BYTE 격자.
    let mut gb = Grid::new(0.0, 0.0, 1.0, 3, 2);
    gb.grid_type = GridType::Byte;
    gb.nodata = -128.0;
    gb.values[0] = -127.0;
    gb.values[1] = 0.0;
    gb.values[2] = 127.0;
    gb.values[3] = -1.0;
    gb.values[4] = f64::NAN;
    gb.values[5] = 50.0;
    let mxeb = tmp("byte.mxe");
    gb.write_mxe(mxeb.to_str().unwrap()).unwrap();
    let bb = Grid::from_mxe(mxeb.to_str().unwrap()).unwrap();
    assert_eq!(bb.grid_type, GridType::Byte);
    assert_eq!(bb.eval_byte(0, 0), -127);
    assert_eq!(bb.eval_byte(0, 2), 127);
    assert_eq!(bb.eval_byte(1, 0), -1);
    assert!(bb.values[4].is_nan());
    std::fs::remove_file(&mxeb).ok();
}

#[test]
fn grd_roundtrip() {
    let g = sample_grid();
    let base = tmp("grd");
    let grd = format!("{}.grd", base.to_str().unwrap());
    g.write_grd(&grd).unwrap();
    let back = Grid::from_grd(&grd).unwrap();
    assert_eq!(back.cols, 3);
    assert_eq!(back.rows, 2);
    assert!((back.xmin - 10.0).abs() < 1e-9);
    assert!((back.cell - 0.5).abs() < 1e-9);
    assert_eq!(back.grid_type, GridType::Float);
    for i in [0, 1, 2, 3, 5] {
        assert!((back.values[i] - g.values[i]).abs() < 1e-6, "grd 셀 {} 불일치", i);
    }
    assert!(back.values[4].is_nan());
    std::fs::remove_file(&grd).ok();
    std::fs::remove_file(format!("{}.gri", base.to_str().unwrap())).ok();
}

#[test]
fn bil_roundtrip() {
    let mut g = Grid::new(100.0, 200.0, 2.0, 3, 2);
    g.grid_type = GridType::Int;
    g.nodata = -9999.0;
    for (i, v) in [10i32, 20, 30, 40, 50, 60].iter().enumerate() {
        g.values[i] = *v as f64;
    }
    g.values[2] = f64::NAN;
    let base = tmp("bil");
    let bil = format!("{}.bil", base.to_str().unwrap());
    g.write_grd(&bil).unwrap();
    let back = Grid::from_grd(&bil).unwrap();
    assert_eq!(back.grid_type, GridType::Int);
    assert_eq!(back.eval_int(0, 0), 10);
    assert_eq!(back.eval_int(0, 1), 20);
    assert_eq!(back.eval_int(1, 2), 60);
    assert!(back.values[2].is_nan());
    std::fs::remove_file(&bil).ok();
    std::fs::remove_file(format!("{}.hdr", base.to_str().unwrap())).ok();
}

#[test]
fn java_cache_mxe_read() {
    // 자바가 쓴 캐시 bio1.mxe를 읽어 치수와 셀 값이 자바 리더와 같은지 확인.
    let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = manifest.join("../../02.ASCII_DATA/GCM-Current/SSP-Current/Present/maxent.cache/bio1.mxe");
    if !path.exists() {
        return; // 데이터가 없으면 건너뛴다.
    }
    let g = Grid::from_mxe(path.to_str().unwrap()).unwrap();
    assert_eq!(g.cols, 872);
    assert_eq!(g.rows, 661);
    assert!((g.xmin - 124.60833333333).abs() < 1e-7, "xll={}", g.xmin);
    assert!((g.ymin - 33.108333333333).abs() < 1e-7, "yll={}", g.ymin);
    assert!((g.cell - 0.0083333333333333).abs() < 1e-10, "cell={}", g.cell);
    assert_eq!(g.grid_type, GridType::Float);
    assert!((g.nodata - (-9999.0)).abs() < 1e-12);
    // 자바: eval(0,0)=-9999(결측), eval(300,400)=10.125.
    assert!(g.values[0].is_nan(), "첫 셀은 결측");
    let v = g.at(300, 400);
    assert!((v - 10.125).abs() < 1e-6, "cell(300,400)={}", v);
}

#[test]
fn lazy_grid_asc_matches_full() {
    // .asc를 지연 로드해 전체 로드와 값이 같은지, 행 단위로 읽히는지 확인.
    let g = sample_grid();
    let asc = tmp("lazy.asc");
    g.write_asc(asc.to_str().unwrap(), -9999.0).unwrap();
    let mut lz = LazyGrid::new(asc.to_str().unwrap()).unwrap();
    assert_eq!(lz.cols, 3);
    assert_eq!(lz.rows, 2);
    assert!((lz.eval(0, 0).unwrap() - 1.5).abs() < 1e-12);
    assert!(lz.has_data(0, 0).unwrap());
    assert!((lz.eval(0, 2).unwrap() - 3.5).abs() < 1e-12);
    assert!((lz.eval(1, 0).unwrap() - 4.5).abs() < 1e-12);
    // 결측 셀은 nodata와 같다.
    assert!((lz.eval(1, 1).unwrap() - (-9999.0)).abs() < 1e-12);
    assert!(!lz.has_data(1, 1).unwrap());
    // 자바처럼 이미 지난 행으로 되돌아 읽으면 에러가 난다.
    assert!(lz.eval(0, 0).is_err());
    std::fs::remove_file(&asc).ok();
}

#[test]
fn lazy_grid_mxe_matches_full() {
    let g = sample_grid();
    let mxe = tmp("lazy.mxe");
    g.write_mxe(mxe.to_str().unwrap()).unwrap();
    let mut lz = LazyGrid::new(mxe.to_str().unwrap()).unwrap();
    assert_eq!(lz.cols, 3);
    assert_eq!(lz.rows, 2);
    assert!((lz.eval(0, 0).unwrap() - 1.5).abs() < 1e-12);
    assert!((lz.eval(1, 2).unwrap() - 6.5).abs() < 1e-12);
    assert!((lz.eval(1, 1).unwrap() - (-9999.0)).abs() < 1e-12);
    std::fs::remove_file(&mxe).ok();
}

#[test]
fn gridset_from_file_loads() {
    let csv = tmp("points.csv");
    std::fs::write(
        &csv,
        "species,longitude,latitude,env1,env2\n\
         a,1.0,2.0,10.0,20.0\n\
         b,3.0,4.0,30.0,-9999.0\n\
         c,5.0,6.0,50.0,60.0\n",
    )
    .unwrap();
    let gs = GridSetFromFile::new(csv.to_str().unwrap(), None).unwrap();
    // 결측 행(b)은 건너뛴다.
    assert_eq!(gs.get_num_points(), 2);
    assert_eq!(gs.nvars, 2);
    assert_eq!(gs.varnames, vec!["env1".to_string(), "env2".to_string()]);
    assert_eq!(gs.allvals[0], vec![10.0, 20.0]);
    assert_eq!(gs.allvals[1], vec![50.0, 60.0]);
    assert_eq!(gs.coords[0], [1.0, 2.0]);
    assert_eq!(gs.coords[1], [5.0, 6.0]);
    assert_eq!(gs.coord_names, ["longitude".to_string(), "latitude".to_string()]);
    // getGrid는 변수 열을 1×n 격자로.
    let g1 = gs.get_grid("env1").unwrap();
    assert_eq!(g1.cols, 2);
    assert_eq!(g1.rows, 1);
    assert!((g1.values[0] - 10.0).abs() < 1e-12);
    assert!((g1.values[1] - 50.0).abs() < 1e-12);
    let g2 = gs.get_grid("env2").unwrap();
    assert!((g2.values[1] - 60.0).abs() < 1e-12);
    std::fs::remove_file(&csv).ok();
}

#[test]
fn rle_roundtrip_and_ratio() {
    // 연속 5개, 리터럴 3개, 연속 130개(128+2) 조합.
    let mut from: Vec<i16> = vec![7; 5];
    from.extend_from_slice(&[1, 2, 3]);
    from.extend(vec![-4; 130]);
    from.extend_from_slice(&[9, 9, 9, 9, 9]);
    let mut rle = Rle::new();
    let (counts, vals) = rle.compress(&from, 2);
    let mut into = vec![0i16; from.len()];
    rle.decompress(&counts, &vals, &mut into);
    assert_eq!(into, from, "런-길이 왕복 불일치");
    // 압축된 크기가 원본(2바이트당)보다 작아야 한다.
    assert!(rle.ratio < 1.0, "압축률={}", rle.ratio);

    // float도 같은 알고리즘(압축률은 4바이트 기준).
    let mut ff: Vec<f32> = vec![1.5; 300];
    ff.extend_from_slice(&[0.5, 1.5, 2.5]);
    let mut rle2 = Rle::new();
    let (c2, v2) = rle2.compress(&ff, 4);
    let mut into2 = vec![0f32; ff.len()];
    rle2.decompress(&c2, &v2, &mut into2);
    assert_eq!(into2, ff);
}

#[test]
fn read_grid_dispatch() {
    let g = sample_grid();
    let asc = tmp("dispatch.asc");
    g.write_asc(asc.to_str().unwrap(), -9999.0).unwrap();
    let via = Grid::read_grid(asc.to_str().unwrap(), -9999.0).unwrap();
    assert_eq!(via.cols, 3);
    assert!((via.at(0, 0) - 1.5).abs() < 1e-12);
    std::fs::remove_file(&asc).ok();

    let mxe = tmp("dispatch.mxe");
    g.write_mxe(mxe.to_str().unwrap()).unwrap();
    let via2 = Grid::read_grid(mxe.to_str().unwrap(), -9999.0).unwrap();
    assert!((via2.at(0, 0) - 1.5).abs() < 1e-12);
    std::fs::remove_file(&mxe).ok();
}