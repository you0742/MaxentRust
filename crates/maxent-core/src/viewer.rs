//! 원본 자바 버전의 뷰어·파일 선택 로직: 축소 격자(ShrunkGrid), 축척·이동 기하(Zoom·
//! GridZoom), 파일 목록(DirectorySelect·FileSelect). Swing 위젯은 두지 않고 순수 계산만
//! 담는다. 파일 선택 창은 GUI에서 rfd가 대신한다.

use crate::csv::Csv;
use crate::grid::LazyGrid;
use std::fs;
use std::path::Path;

/// 자바 density.ShrunkGrid. 행과 열이 모두 max_rows_and_cols를 넘으면 두 비율 중 큰
/// 것을 올림한 간격(keepEvery)으로 격자를 축소한다. 새 차원은 원점 그대로, 셀은
/// 간격 배, 행·열 수는 정수 나눈 값이다.
pub struct ShrunkGrid {
    grid: LazyGrid,
    pub keep_every: usize,
    pub xmin: f64,
    pub ymin: f64,
    pub cell: f64,
    pub cols: usize,
    pub rows: usize,
    pub nodata: f64,
}

impl ShrunkGrid {
    pub fn new(grid: LazyGrid, max_rows_and_cols: i32) -> ShrunkGrid {
        let mut keep_every = 1usize;
        let max = max_rows_and_cols as usize;
        if max_rows_and_cols != -1 && grid.cols > max && grid.rows > max {
            let mr = grid.rows as f64 / max as f64;
            let mc = grid.cols as f64 / max as f64;
            keep_every = if mr < mc { mr.ceil() } else { mc.ceil() } as usize;
        }
        ShrunkGrid {
            grid,
            keep_every,
            xmin: 0.0, // 아래에서 채운다.
            ymin: 0.0,
            cell: 1.0,
            cols: 0,
            rows: 0,
            nodata: 0.0,
        }
        .with_dims()
    }

    fn with_dims(mut self) -> ShrunkGrid {
        self.xmin = self.grid.xmin;
        self.ymin = self.grid.ymin;
        self.cell = self.grid.cell * self.keep_every as f64;
        self.cols = self.grid.cols / self.keep_every;
        self.rows = self.grid.rows / self.keep_every;
        self.nodata = self.grid.nodata;
        self
    }

    /// 자바 eval(r,c): 원본 격자의 (r*keepEvery, c*keepEvery) 셀을 읽는다.
    pub fn eval(&mut self, r: usize, c: usize) -> std::io::Result<f64> {
        self.grid.eval(r * self.keep_every, c * self.keep_every)
    }

    pub fn has_data(&mut self, r: usize, c: usize) -> std::io::Result<bool> {
        self.grid.has_data(r * self.keep_every, c * self.keep_every)
    }
}

/// 자바 density.Zoom의 축척·이동 기하. 패널 크기와 무관한 순수학만 담는다.
/// center는 (행, 열), zoom_level은 1이 기본이다.
pub struct ZoomView {
    pub img_h: usize,
    pub img_w: usize,
    pub center_r: i64,
    pub center_c: i64,
    pub zoom_level: f64,
}

impl ZoomView {
    /// 자바 setImageDim→recenter(false): 중앙에 두고 축척 1로 되돌린다.
    pub fn new(img_h: usize, img_w: usize) -> ZoomView {
        ZoomView {
            img_h, img_w,
            center_r: (img_h / 2) as i64,
            center_c: (img_w / 2) as i64,
            zoom_level: 1.0,
        }
    }

    /// 자바 adjustZoom(r): 축척에 곱한다.
    pub fn adjust_zoom(&mut self, r: f64) {
        self.zoom_level *= r;
    }

    /// 자바 right(r): 열 중심을 오른쪽으로 r만큼 옮긴다. 양수는 오른쪽.
    pub fn right(&mut self, r: f64) {
        self.center_c = (self.center_c as f64 - r * self.img_w as f64 / self.zoom_level) as i64;
    }

    /// 자바 down(r): 행 중심을 아래로 r만큼 옮긴다. 양수는 아래.
    pub fn down(&mut self, r: f64) {
        self.center_r = (self.center_r as f64 - r * self.img_h as f64 / self.zoom_level) as i64;
    }

    /// 자바 sweep(r1,c1,r2,c2): 두 점을 대각으로 잡으면 그 중심과 축척으로 맞춘다.
    pub fn sweep(&mut self, r1: i64, c1: i64, r2: i64, c2: i64, width: f64, height: f64) {
        if r1 == r2 || c1 == c2 { return; }
        self.center_r = ((r1 + r2) as f64 / 2.0) as i64;
        self.center_c = ((c1 + c2) as f64 / 2.0) as i64;
        let rdiff = (r1 - r2).abs() as f64;
        let cdiff = (c1 - c2).abs() as f64;
        let rscale = height / rdiff;
        let cscale = width / cdiff;
        self.zoom_level = if rscale < cscale { rscale } else { cscale };
    }

    /// 자바 recenter: 중앙과 축척 1로 되돌린다.
    pub fn recenter(&mut self) {
        self.center_r = (self.img_h / 2) as i64;
        self.center_c = (self.img_w / 2) as i64;
        self.zoom_level = 1.0;
    }

    /// 자바 makeImage의 확대 배율과 시작 행·열. width·height는 패널 크기다.
    /// hratio·wratio 중 큰 것이 배율이고, 시작점은 중심에서 패널 절반을 뺀 정수다.
    pub fn view(&self, width: f64, height: f64) -> (f64, i64, i64) {
        let hratio = self.img_h as f64 / self.zoom_level / (height - 10.0);
        let wratio = self.img_w as f64 / self.zoom_level / (width - 10.0);
        let scale = if hratio > wratio { hratio } else { wratio };
        let startrow = self.center_r - ((height * scale) / 2.0) as i64;
        let startcol = self.center_c - ((width * scale) / 2.0) as i64;
        (scale, startrow, startcol)
    }

    /// 자바 gridrow(r): 화면 행을 격자 행으로 바꾼다.
    pub fn gridrow(&self, r: i64, scale: f64, startrow: i64) -> i64 {
        startrow + (r as f64 * scale) as i64
    }

    /// 자바 gridcol(c): 화면 열을 격자 열로 바꾼다.
    pub fn gridcol(&self, c: i64, scale: f64, startcol: i64) -> i64 {
        startcol + (c as f64 * scale) as i64
    }

    /// 자바 row2y(r): 격자 행을 화면 y로 되돌린다.
    pub fn row2y(&self, r: i64, scale: f64, startrow: i64) -> i64 {
        ((r as f64 + 0.5 - startrow as f64) / scale) as i64
    }

    /// 자바 col2x(c): 격자 열을 화면 x로 되돌린다.
    pub fn col2x(&self, c: i64, scale: f64, startcol: i64) -> i64 {
        ((c as f64 + 0.5 - startcol as f64) / scale) as i64
    }
}

/// 자바 GridZoom.showColor의 적색→황색→녹색→청록→청색 램프. 인덱스는
/// (max-v)*1020/(max-min)의 정수 절단이다. nodata는 자바처럼 검정(0)으로 둔다.
pub fn grid_zoom_color(v: f64, min: f64, max: f64) -> (u8, u8, u8) {
    let i = ((max - v) * 1020.0 / (max - min)) as i32;
    let red = if i < 256 { 255 } else if i > 510 { 0 } else { 510 - i };
    let green = if i < 256 { i } else if i < 765 { 255 } else { 1020 - i };
    let blue = if i < 510 { 0 } else if i < 765 { i - 510 } else { 255 };
    (red as u8, green as u8, blue as u8)
}

/// 자바 SampleSet.sanitizeSpeciesName: 앞뒤 공백을 자르고 공백과 기호를 밑줄로
/// 바꾼 뒤 따옴표를 지운다. 따옴표는 밑줄로 바꾸지 않고 그대로 삭제한다.
pub fn sanitize_species_name(s: &str) -> String {
    let mapped: String = s.trim_matches(|c: char| c <= ' ').chars().map(|c| {
        match c {
            ' ' | '?' | '!' | '~' | '\'' | '\\' | '/' | '{' | '}' | '(' | ')' => '_',
            '"' => '\0', // 자바처럼 삭제한다.
            _ => c,
        }
    }).collect();
    mapped.chars().filter(|&c| c != '\0').collect()
}

/// 자바 FileSelect.getNames: SWD의 종 이름 열을 정리해 중복 없이 모은 뒤 정렬한다.
/// 헤더가 종 열보다 적으면 빈 목록이다.
pub fn swd_species_names(path: &Path) -> std::io::Result<Vec<String>> {
    let mut csv = Csv::open(&path.to_string_lossy())?;
    if csv.headers.len() <= 0 { return Ok(vec![]); }
    let mut set: Vec<String> = vec![];
    while let Some(rec) = csv.get_record() {
        if rec.is_empty() { continue; }
        let name = sanitize_species_name(&rec[0]);
        if name.is_empty() { continue; }
        if !set.contains(&name) { set.push(name); }
    }
    set.sort();
    Ok(set)
}

/// 자바 DirectorySelect.getFiles: 디렉터리면 접미사(소문자 비교)에 맞는 파일 이름을
/// 접미사를 잘라내고 정렬해 반환한다. 파일이면 CSV 헤더의 환경변수 열(3번부터)을
/// 반환한다.
pub fn list_layer_names(dir: &Path, suffixes: &[String]) -> std::io::Result<Vec<String>> {
    if dir.is_file() {
        let csv = Csv::open(&dir.to_string_lossy())?;
        if 3 >= csv.headers.len() { return Ok(vec![]); }
        return Ok(csv.headers[3..].to_vec());
    }
    let mut out: Vec<String> = vec![];
    for e in fs::read_dir(dir)? {
        let name = e?.file_name().to_string_lossy().to_lowercase();
        for suf in suffixes {
            if name.ends_with(suf) {
                out.push(name[..name.len() - suf.len()].to_string());
                break;
            }
        }
    }
    out.sort();
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::{Grid, GridType};

    /// 값이 r*cols+c인 크기의 .asc를 만들어 LazyGrid로 읽는다.
    fn test_lazy(cols: usize, rows: usize) -> LazyGrid {
        let mut g = Grid::new(0.0, 0.0, 1.0, cols, rows);
        g.grid_type = GridType::Float;
        g.nodata = -9999.0;
        for r in 0..rows { for c in 0..cols { g.values[r * cols + c] = (r * cols + c) as f64; } }
        let path = std::env::temp_dir().join(format!("maxent_viewer_{}_{}.asc", cols, rows));
        g.write_asc(path.to_str().unwrap(), -9999.0).unwrap();
        LazyGrid::new(path.to_str().unwrap()).unwrap()
    }

    #[test]
    fn 축소_격자_간격과_차원() {
        // 100x100 격자를 30 한도로 축소하면 두 비율 모두 100/30=3.33→올림 4다.
        let g = test_lazy(100, 100);
        let s = ShrunkGrid::new(g, 30);
        assert_eq!(s.keep_every, 4);
        assert_eq!(s.rows, 25);
        assert_eq!(s.cols, 25);
        assert_eq!(s.cell, 4.0);
        // 한쪽만 한도를 넘으면 축소하지 않는다.
        let g2 = test_lazy(100, 100);
        let s2 = ShrunkGrid::new(g2, 150);
        assert_eq!(s2.keep_every, 1);
        // -1이면 항상 축소하지 않는다.
        let g3 = test_lazy(100, 100);
        let s3 = ShrunkGrid::new(g3, -1);
        assert_eq!(s3.keep_every, 1);
    }

    #[test]
    fn 축소_격자_셀_읽기() {
        let g = test_lazy(8, 8);
        let mut s = ShrunkGrid::new(g, 4);
        assert_eq!(s.keep_every, 2);
        assert_eq!(s.eval(0, 0).unwrap(), 0.0);
        assert_eq!(s.eval(1, 2).unwrap(), (2 * 8 + 4) as f64);
        assert_eq!(s.eval(3, 3).unwrap(), (6 * 8 + 6) as f64);
    }

    #[test]
    fn 축척_기하_재중심과_배율() {
        let mut z = ZoomView::new(600, 800);
        assert_eq!((z.center_r, z.center_c), (300, 400));
        assert_eq!(z.zoom_level, 1.0);
        z.adjust_zoom(2.0);
        assert_eq!(z.zoom_level, 2.0);
        z.recenter();
        assert_eq!((z.center_r, z.center_c, z.zoom_level), (300, 400, 1.0));
    }

    #[test]
    fn 축척_기하_화면_매핑() {
        let z = ZoomView::new(600, 800);
        let (scale, startrow, startcol) = z.view(800.0, 600.0);
        // hratio=600/590, wratio=800/790. 큰 쪽이 배율이다.
        assert!(scale > 0.0);
        assert!(startrow < 0 && startcol < 0); // 중심 300,400에서 절반을 빼면 음수.
        let r = z.gridrow(100, scale, startrow);
        let y = z.row2y(r, scale, startrow);
        assert!((y - 100).abs() <= 1); // 왕복은 1화소 오차 안이다.
    }

    #[test]
    fn 축척_기하_대각_이동() {
        let mut z = ZoomView::new(600, 800);
        z.sweep(100, 200, 300, 600, 800.0, 600.0);
        assert_eq!((z.center_r, z.center_c), (200, 400));
        // rdiff=200, cdiff=400. rscale=3, cscale=2 → 작은 쪽 2.
        assert_eq!(z.zoom_level, 2.0);
        // 한쪽이 같으면 그대로 둔다.
        z.sweep(5, 5, 5, 9, 800.0, 600.0);
        assert_eq!((z.center_r, z.center_c), (200, 400));
    }

    #[test]
    fn 색_램프_경계() {
        // 자바 GridZoom: i=(max-v)*1020/(max-min) 정수 절단. 최대값은 적색, 최소값은
        // 청색, 가운데는 녹색이다.
        assert_eq!(grid_zoom_color(1.0, 0.0, 1.0), (255, 0, 0)); // i=0 → 적색
        assert_eq!(grid_zoom_color(0.0, 0.0, 1.0), (0, 0, 255)); // i=1020 → 청색
        assert_eq!(grid_zoom_color(0.5, 0.0, 1.0), (0, 255, 0)); // i=510 → 녹색
        assert_eq!(grid_zoom_color(0.75, 0.0, 1.0), (255, 255, 0)); // i=255 → 적색 끝
    }

    #[test]
    fn 종_이름_정리() {
        // 자바는 공백 하나하나를 밑줄로 바꾼다. 연속 공백은 연속 밑줄이 된다.
        assert_eq!(sanitize_species_name(" Kaloula  borealis "), "Kaloula__borealis");
        assert_eq!(sanitize_species_name("a?b!c~d\"e"), "a_b_c_de");
        assert_eq!(sanitize_species_name("x/y\\z{w}(v)"), "x_y_z_w__v_");
    }

    #[test]
    fn 파일_목록_접미사_잘라내기() {
        let dir = std::env::temp_dir().join("viewer_list_test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("bio1.asc"), "").unwrap();
        fs::write(dir.join("bio2.asc"), "").unwrap();
        fs::write(dir.join("note.txt"), "").unwrap();
        let suf = vec![".asc".to_string()];
        let names = list_layer_names(&dir, &suf).unwrap();
        assert_eq!(names, vec!["bio1", "bio2"]);
        fs::remove_dir_all(&dir).unwrap();
    }
}