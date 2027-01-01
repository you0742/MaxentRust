//! 원본 density.Convert와 TerminalException의 이식: 격자 파일 일괄 변환과
//! 예외 타입. 변환은 입력 디렉터리의 접미사 일치 파일을 읽어 출력 접미사로
//  다시 쓴다. 출력 접미사가 csv면 모든 격자를 한 CSV로 합친다.

use crate::brt::write_grid_by_ext;
use crate::grid::{Grid, GridType, LazyGrid};
use std::fs;
use std::path::Path;

/// 자바 density.TerminalException: 메시지Cause 한 쌍의 종료 예외.
/// 자바에서는 GridIO·LazyGrid·GUI의 일부 던지기 지점이 주석 처리되어 있어
/// 실제로 던져지는 곳은 없지만, 타입과 필드를 그대로 둔다.
#[derive(Clone, Debug)]
pub struct TerminalException {
    pub msg: String,
    pub cause: Option<String>,
}

impl TerminalException {
    pub fn new(msg: &str, cause: Option<&str>) -> TerminalException {
        TerminalException { msg: msg.to_string(), cause: cause.map(|s| s.to_string()) }
    }
}

impl std::fmt::Display for TerminalException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.cause {
            Some(c) => write!(f, "{}: {}", self.msg, c),
            None => write!(f, "{}", self.msg),
        }
    }
}

/// 자바 Convert의 CSV 값 서식: NumberFormat(US, 그룹 없음, 소수 최대 3자리)의
/// HALF_EVEN 반올림. 자바는 최단 십진 자리열과 그 플래그로 반올림하고 끝 0을
/// 버리며 음의 영은 "-0"으로 남긴다.
pub fn format_csv_value(v: f64) -> String {
    crate::brt::format_java_decimal(v, 3)
}

/// 자바 Convert.readEfficient: LazyGrid로 한 번 스캔해 실수인지 정수인지 찾고,
/// 정수면 값 범위에 따라 바이트·업바이트·숏·인트 격자로 좁혀 돌려준다.
/// 실수면 원본을 FLOAT 격자로 그대로 돌려준다.
pub fn read_efficient(path: &str) -> std::io::Result<Grid> {
    let mut g = LazyGrid::new(path)?;
    let mut isfloat = false;
    let mut started = false;
    let mut min: i32 = 0;
    let mut max: i32 = 0;
    for r in 0..g.rows {
        if isfloat { break; }
        for c in 0..g.cols {
            if !g.has_data(r, c)? { continue; }
            // 자바는 스캔 값을 float으로 좁혀 정수인지 본다.
            let v = g.eval(r, c)? as f32 as f64;
            let iv = v as i32; // 자바 (int)v: 0으로 절단.
            if v != iv as f64 { isfloat = true; break; }
            if !started || min > iv { min = iv; }
            if !started || max < iv { max = iv; }
            started = true;
        }
    }
    // 자바는 스캔 후 g.initialize()로 같은 파일을 다시 읽는다. 러스트 LazyGrid는
    // 한 행만 보존하므로 새 인스턴스로 연다.
    let mut g = LazyGrid::new(path)?;
    let mut out = Grid::new(g.xmin, g.ymin, g.cell, g.cols, g.rows);
    out.name = g.name.clone();
    out.nodata = g.nodata;
    if isfloat {
        out.grid_type = GridType::Float;
        for r in 0..g.rows {
            for c in 0..g.cols {
                out.values[r * g.cols + c] = if g.has_data(r, c)? { g.eval(r, c)? } else { f64::NAN };
            }
        }
        return Ok(out);
    }
    // 자바는 원본 결측 셀을 새 nodata와 비교하지 않고 원본 hasData를 쓴다.
    // 러스트는 결측을 NaN으로 두고 새 nodata와 다른 값만 살린다.
    if min > -128 && max < 128 {
        out.grid_type = GridType::Byte;
        out.nodata = -128.0;
    } else if min >= 0 && max < 255 {
        out.grid_type = GridType::Ubyte;
        out.nodata = 255.0;
    } else if min >= i16::MIN as i32 && max < i16::MAX as i32 {
        out.grid_type = GridType::Short;
        out.nodata = if g.nodata == g.nodata as i16 as f64 { g.nodata as i16 as f64 } else { i16::MAX as f64 };
    } else {
        out.grid_type = GridType::Int;
        out.nodata = if g.nodata == g.nodata as i32 as f64 { g.nodata as i32 as f64 } else { i32::MAX as f64 };
    }
    for r in 0..g.rows {
        for c in 0..g.cols {
            out.values[r * g.cols + c] = if g.has_data(r, c)? { g.eval(r, c)? } else { f64::NAN };
        }
    }
    Ok(out)
}

/// 자바 Convert.toCsv: 격자들을 한 CSV로 합친다. 헤더는 "row,column"에 이어
/// 각 격자 이름, 행은 모든 격자에 데이터가 있는 셀만 쓴다. 차원이 다르면
/// 예외(자바 RuntimeException).
pub fn to_csv(files: &[String], outdir: &str, prefix: &str) -> std::io::Result<()> {
    let mut grids: Vec<LazyGrid> = Vec::with_capacity(files.len());
    for f in files {
        grids.push(LazyGrid::new(f)?);
    }
    let d0 = &grids[0];
    for (i, g) in grids.iter().enumerate().skip(1) {
        if g.xmin != d0.xmin || g.ymin != d0.ymin || g.cell != d0.cell
            || g.rows != d0.rows || g.cols != d0.cols {
            let n0 = Path::new(&files[0]).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            let n1 = Path::new(&files[i]).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData,
                format!("파일 {}와 {}의 지리적 차원이 다르다", n0, n1)));
        }
    }
    let mut out = String::new();
    out.push_str("row,column");
    for g in grids.iter() {
        out.push(',');
        out.push_str(&g.name);
    }
    out.push('\n');
    let nrows = d0.rows;
    let ncols = d0.cols;
    for r in 0..nrows {
        for c in 0..ncols {
            let mut hasdata = true;
            for g in grids.iter_mut() {
                if !g.has_data(r, c)? { hasdata = false; break; }
            }
            if !hasdata { continue; }
            out.push_str(&format!("{},{}", r, c));
            for g in grids.iter_mut() {
                out.push(',');
                out.push_str(&format_csv_value(g.eval(r, c)?));
            }
            out.push('\n');
        }
    }
    crate::textio::write_crlf(Path::new(outdir).join(format!("{}.csv", prefix)), &out)
}

/// 자바 Convert.main: indir의 접미사 일치 파일을 모두 읽어 outdir에 outsuff로
/// 쓴다. savemem이 참이면 readEfficient, 거짓이면 GridIO.readGrid(확장자 분기).
/// outsuff가 csv면 합치기 모드로 돌린다.
pub fn convert(indir: &str, insuff: &str, outdir: &str, outsuff: &str, savemem: bool)
    -> std::io::Result<()> {
    let mut files: Vec<String> = Vec::new();
    for e in fs::read_dir(indir)? {
        let e = e?;
        let name = e.file_name().to_string_lossy().to_lowercase();
        if name.ends_with(&insuff.to_lowercase()) {
            files.push(e.path().to_string_lossy().to_string());
        }
    }
    files.sort();
    if outsuff.to_lowercase() == "csv" {
        let prefix = Path::new(indir).file_name()
            .map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        return to_csv(&files, outdir, &prefix);
    }
    for f in &files {
        println!("{}", f);
        let grid = if savemem {
            read_efficient(f)?
        } else {
            Grid::read_grid(f, -9999.0)?
        };
        println!("Data type: {}", grid.grid_type.type_name());
        let stem = Path::new(f).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        let base = if stem.to_lowercase().ends_with(&insuff.to_lowercase())
            && stem.len() >= insuff.len() { &stem[..stem.len() - insuff.len()] } else { stem.as_str() };
        let out = Path::new(outdir).join(format!("{}{}", base, outsuff));
        let out_str = out.to_string_lossy().to_string();
        write_grid_by_ext(&grid, &out_str)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 값이 주어진 격자를 .asc로 쓰고 경로를 돌려준다.
    fn write_asc(name: &str, cols: usize, rows: usize, nodata: f64, f: impl Fn(usize, usize) -> f64) -> String {
        let dir = std::env::temp_dir().join("convert_test");
        let _ = fs::create_dir_all(&dir);
        let path = dir.join(name);
        let mut s = format!("ncols         {}\nnrows         {}\nxllcorner     0.0\nyllcorner     0.0\ncellsize      1.0\nNODATA_value  {}\n",
            cols, rows, nodata as i64);
        for r in 0..rows {
            let line: Vec<String> = (0..cols).map(|c| format!("{}", f(r, c))).collect();
            s.push_str(&line.join(" "));
            s.push('\n');
        }
        fs::write(&path, s).unwrap();
        path.to_string_lossy().to_string()
    }

    #[test]
    fn 정수_격자는_바이트로_좁힌다() {
        // 자바 실측: 값 0..99, nodata -9999 → SIGNEDBYTE, nodata -128.
        let p = write_asc("intg.asc", 10, 10, -9999.0, |r, c| (r * 10 + c) as f64);
        let g = read_efficient(&p).unwrap();
        assert_eq!(g.grid_type, GridType::Byte);
        assert_eq!(g.nodata, -128.0);
        assert_eq!(g.values[0], 0.0);
        assert_eq!(g.values[99], 99.0);
        fs::remove_file(&p).ok();
    }

    #[test]
    fn 실수_격자는_float_그대로() {
        let p = write_asc("float.asc", 10, 10, -9999.0, |r, c| (r * 10 + c) as f64 / 2.0);
        let g = read_efficient(&p).unwrap();
        assert_eq!(g.grid_type, GridType::Float);
        assert_eq!(g.values[1], 0.5);
        fs::remove_file(&p).ok();
    }

    #[test]
    fn nodata가_숏_범위_밖이면_float() {
        // 자바 readGrid는 nodata가 short에 안 들어으면 float으로 읽지만
        // readEfficient는 값 범위로 좁히므로 바이트가 된다. -t의 차이 지점.
        let p = write_asc("big.asc", 4, 4, 40000.0, |r, c| (r * 4 + c) as f64);
        let g = read_efficient(&p).unwrap();
        assert_eq!(g.grid_type, GridType::Byte);
        assert_eq!(g.nodata, -128.0);
        let g2 = Grid::read_grid(&p, -9999.0).unwrap();
        assert_eq!(g2.grid_type, GridType::Float);
        fs::remove_file(&p).ok();
    }

    #[test]
    fn csv_값_서식() {
        // 자바 NumberFormat 실측(jjs): 동률 경계는 최단 자리열과 플래그로 정한다.
        assert_eq!(format_csv_value(11.162500381469727), "11.163");
        assert_eq!(format_csv_value(-0.0005), "-0");
        assert_eq!(format_csv_value(2.6749999), "2.675");
        assert_eq!(format_csv_value(100.0), "100");
        assert_eq!(format_csv_value(0.5), "0.5");
        assert_eq!(format_csv_value(0.0005), "0");
        assert_eq!(format_csv_value(0.0015), "0.002");
        assert_eq!(format_csv_value(0.0025), "0.003");
        assert_eq!(format_csv_value(0.0035), "0.004");
        assert_eq!(format_csv_value(0.0045), "0.004");
        assert_eq!(format_csv_value(0.0085), "0.009");
        assert_eq!(format_csv_value(0.0125), "0.013");
        assert_eq!(format_csv_value(1.0005), "1");
        assert_eq!(format_csv_value(0.50005), "0.5");
        assert_eq!(format_csv_value(12.34565), "12.346");
        assert_eq!(format_csv_value(0.00015), "0");
        assert_eq!(format_csv_value(0.00025), "0");
        assert_eq!(format_csv_value(0.00095), "0.001");
        assert_eq!(format_csv_value(0.00051), "0.001");
        assert_eq!(format_csv_value(-0.0), "-0");
        assert_eq!(format_csv_value(0.0), "0");
    }

    #[test]
    fn csv_합치기() {
        let dir = std::env::temp_dir().join("convert_csv");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let a = write_asc("a.asc", 3, 3, -9999.0, |r, c| (r * 3 + c) as f64);
        let b = write_asc("b.asc", 3, 3, -9999.0, |r, c| (r * 3 + c) as f64 / 4.0);
        // 한쪽만 결측인 셀은 행에서 빠진다.
        let mut text = fs::read_to_string(&b).unwrap();
        text = text.replace("0 0.25 0.5", "0 -9999 0.5");
        fs::write(&b, text).unwrap();
        to_csv(&[a, b], dir.to_str().unwrap(), "in").unwrap();
        let out = fs::read_to_string(dir.join("in.csv")).unwrap();
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines[0], "row,column,a,b");
        // (0,1)은 b가 결측이라 빠지고 8행(헤더 1)이 남는다.
        assert_eq!(lines.len(), 9);
        assert_eq!(lines[1], "0,0,0,0");
        assert_eq!(lines[2], "0,2,2,0.5");
        fs::remove_dir_all(&dir).ok();
    }
}