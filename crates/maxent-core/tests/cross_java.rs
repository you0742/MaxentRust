//! 자바 교차 검증용 파일 생성. 임의 환경변수 MAXENT_CROSS_DIR이 있으면
//! 그 디렉터리에 cross.mxe·cross.grd·cross.gri를 남긴다(테스트는 통과만 확인).

use maxent_core::grid::{Grid, GridType};

#[test]
fn make_cross_files() {
    let dir = match std::env::var("MAXENT_CROSS_DIR") {
        Ok(d) => d,
        Err(_) => return,
    };
    let mut g = Grid::new(10.0, 20.0, 0.5, 3, 2);
    g.grid_type = GridType::Float;
    g.nodata = -9999.0;
    g.name = "cross".to_string();
    g.values[0] = 1.5;
    g.values[1] = 2.5;
    g.values[2] = 3.5;
    g.values[3] = 4.5;
    g.values[4] = f64::NAN;
    g.values[5] = 6.5;
    g.write_mxe(&format!("{}\\cross.mxe", dir)).unwrap();
    g.write_grd(&format!("{}\\cross.grd", dir)).unwrap();
    // DOUBLE 격자도 하나.
    let mut d = Grid::new(0.0, 0.0, 1.0, 2, 2);
    d.grid_type = GridType::Double;
    d.nodata = -9999.0;
    d.values[0] = 1.25;
    d.values[1] = 2.5;
    d.values[2] = 3.75;
    d.values[3] = f64::NAN;
    d.write_mxe(&format!("{}\\cross_double.mxe", dir)).unwrap();
    println!("교차 검증 파일 생성: {}", dir);
}