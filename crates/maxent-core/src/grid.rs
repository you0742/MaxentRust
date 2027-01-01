//! 원본 density.Grid와 GridDimension을 대응하는 격자 자료 구조.

use std::fs;
use std::io::{BufRead, Write};

/// 자바 Grid의 타입 상수: SHORT=0, FLOAT=1, BYTE=2, INT=3, DOUBLE=4, UBYTE=5.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GridType { Short = 0, Float = 1, Byte = 2, Int = 3, Double = 4, Ubyte = 5 }

impl GridType {
    /// 자바 Grid.typeName.
    pub fn type_name(self) -> &'static str {
        match self {
            GridType::Short => "SHORT",
            GridType::Float => "FLOAT",
            GridType::Byte => "SIGNEDBYTE",
            GridType::Int => "INT",
            GridType::Double => "DOUBLE",
            GridType::Ubyte => "BYTE",
        }
    }
    /// 자바 Grid.nbits.
    pub fn nbits(self) -> u32 {
        match self {
            GridType::Short => 16,
            GridType::Float => 32,
            GridType::Byte => 16,
            GridType::Int => 32,
            GridType::Double => 64,
            GridType::Ubyte => 8,
        }
    }
    /// 자바 GridIO.grdTypeName: .grd 헤더에 쓰는 데이터 형식 이름.
    pub fn grd_type_name(self) -> &'static str {
        match self {
            GridType::Short => "INT2BYTES",
            GridType::Float => "FLT4BYTES",
            GridType::Byte => "INT2BYTES",
            GridType::Int => "INT4BYTES",
            GridType::Double => "FLT8BYTES",
            GridType::Ubyte => "INT2BYTES",
        }
    }
    pub fn is_float_type(self) -> bool {
        self == GridType::Float || self == GridType::Double
    }
}

/// 자바 DecimalFormat("0.#####E0")과 같은 과학표기: 최단 십진 표기를 소수부
/// 5자리 HALF_EVEN으로 반올림하고, 정수부는 한 자리, 끝 0을 제거한다.
/// 16.0은 "1.6E1", 1.0은 "1E0", -0.001은 "-1E-3"이 된다.
fn java_scientific(v: f64) -> String {
    if v == 0.0 {
        return "0E0".to_string();
    }
    let s = format!("{:e}", v);
    let neg = s.starts_with('-');
    let body = if neg { &s[1..] } else { s.as_str() };
    let (mant, exp): (&str, i32) = match body.find('e') {
        Some(i) => (&body[..i], body[i + 1..].parse().unwrap_or(0)),
        None => (body, 0),
    };
    let (int_part, frac) = match mant.find('.') {
        Some(i) => (&mant[..i], &mant[i + 1..]),
        None => (mant, ""),
    };
    let mut int_part = int_part.to_string();
    let mut frac = frac.to_string();
    let mut exp = exp;
    if frac.len() > 5 {
        let keep: Vec<u8> = frac[..5].bytes().collect();
        let discard = &frac[5..];
        let up = if discard.as_bytes()[0] > b'5' { true }
            else if discard.as_bytes()[0] < b'5' { false }
            else if discard.as_bytes()[1..].iter().any(|&d| d != b'0') { true }
            else { (keep.last().unwrap() - b'0') % 2 == 1 };
        if up {
            let mut digits: Vec<u8> = int_part.bytes().chain(keep.into_iter()).collect();
            let mut carry = true;
            let mut i = digits.len();
            while carry && i > 0 {
                i -= 1;
                if digits[i] == b'9' { digits[i] = b'0'; } else { digits[i] += 1; carry = false; }
            }
            // 반올림 올림이 맨 앞 자리를 넘겨 새 "1"이 생길 때만 지수를 올린다.
            // 9.969047e-1은 9.96905e-1이 되고 지수는 -1로 남는다.
            if carry { digits.insert(0, b'1'); exp += 1; }
            int_part = String::from(digits[0] as char);
            frac = digits[1..].iter().map(|&b| b as char).collect();
        } else {
            frac = String::from_utf8(keep).unwrap_or_default();
        }
    }
    while frac.ends_with('0') { frac.pop(); }
    let mut out = String::new();
    if neg { out.push('-'); }
    out.push_str(&int_part);
    if !frac.is_empty() { out.push('.'); out.push_str(&frac); }
    out.push('E');
    out.push_str(&exp.to_string());
    out
}

#[derive(Clone)]
pub struct Grid {
    pub xmin: f64,
    pub ymin: f64,
    pub cell: f64,
    pub cols: usize,
    pub rows: usize,
    pub values: Vec<f64>,
    /// 자바 Grid.getType: 이식된 타입별 격자 대응. 기본은 FLOAT.
    pub grid_type: GridType,
    /// 자바 Grid.NODATA_value. 기본은 자바 defaultNODATA_value인 -9999.
    pub nodata: f64,
    /// 자바 Grid.name: 파일 이름에서 확장자를 뗀 표기. GRD·CSV 헤더에 쓰인다.
    pub name: String,
}

impl Grid {
    pub fn new(xmin: f64, ymin: f64, cell: f64, cols: usize, rows: usize) -> Grid {
        Grid { xmin, ymin, cell, cols, rows, values: vec![f64::NAN; cols * rows],
               grid_type: GridType::Float, nodata: -9999.0, name: String::new() }
    }

    /// 행 우선(행·열) 색인으로 값을 읽는다. DOUBLE 격자는 자바 Grid.eval처럼
    /// float로 잘라 낸 값을 돌려준다(그 외 타입은 무변환).
    pub fn at(&self, r: usize, c: usize) -> f64 {
        let v = self.values[r * self.cols + c];
        if self.grid_type == GridType::Double { v as f32 as f64 } else { v }
    }

    /// 타입 변환 없는 원본 저장 값. GridWriter의 DOUBLE 쓰기에 쓴다.
    pub fn raw_at(&self, r: usize, c: usize) -> f64 {
        self.values[r * self.cols + c]
    }

    /// 자바 GridShort.evalShort 대응.
    pub fn eval_short(&self, r: usize, c: usize) -> i16 {
        self.values[r * self.cols + c] as i16
    }
    /// 자바 GridByte.evalByte 대응.
    pub fn eval_byte(&self, r: usize, c: usize) -> i8 {
        self.values[r * self.cols + c] as i8
    }
    /// 자바 GridInt.evalInt 대응.
    pub fn eval_int(&self, r: usize, c: usize) -> i32 {
        self.values[r * self.cols + c] as i32
    }
    /// 자바 GridDouble.evalDouble 대응(변환 없음).
    pub fn eval_double(&self, r: usize, c: usize) -> f64 {
        self.values[r * self.cols + c]
    }
    /// 자바 GridUbyte.evalUbyte 대응: 부호 있는 바이트를 0..255로 본다.
    pub fn eval_ubyte(&self, r: usize, c: usize) -> i16 {
        let s = self.values[r * self.cols + c] as i8;
        if s >= 0 { s as i16 } else { (s as i16 + 256) as i16 }
    }
    /// 자바 Grid.eval의 타입별 float 결과를 f64로 담는다.
    pub fn eval_typed(&self, r: usize, c: usize) -> f64 {
        match self.grid_type {
            GridType::Short => self.eval_short(r, c) as f64,
            GridType::Byte => self.eval_byte(r, c) as f64,
            GridType::Int => self.eval_int(r, c) as f32 as f64,
            GridType::Double => self.eval_double(r, c) as f32 as f64,
            GridType::Ubyte => self.eval_ubyte(r, c) as f64,
            GridType::Float => self.values[r * self.cols + c],
        }
    }

    /// 자바 Grid.hasData: 경계 안이고 결측이 아닌 셀. 결측은 NaN 또는 nodata 값.
    pub fn has_data(&self, r: usize, c: usize) -> bool {
        if r >= self.rows || c >= self.cols {
            return false;
        }
        let v = self.values[r * self.cols + c];
        !v.is_nan() && v != self.nodata
    }

    /// 원본 GridDimension.toRow/toCol 규칙으로 좌표가 속한 셀 값을 반환한다.
    pub fn sample(&self, x: f64, y: f64) -> f64 {
        let cf = ((x - self.xmin) / self.cell).floor();
        let rf = self.rows as f64 - 1.0 - ((y - self.ymin) / self.cell).floor();
        if !cf.is_finite() || !rf.is_finite() || cf < 0.0 || rf < 0.0 {
            return f64::NAN;
        }
        let c = cf as usize;
        let r = rf as usize;
        if c >= self.cols || r >= self.rows {
            return f64::NAN;
        }
        let v = self.values[r * self.cols + c];
        if self.grid_type == GridType::Double { v as f32 as f64 } else { v }
    }

    /// ASCII 그리드(.asc)를 읽는다. 원본 GridIO.readASC처럼 float(32비트)로 저장하고
    /// nodata는 NaN으로 둔다.
    pub fn from_asc(path: &str, nodata: f64) -> std::io::Result<Grid> {
        let text = fs::read_to_string(path)?;
        let mut lines = text.lines();
        let mut ncols = 0;
        let mut nrows = 0;
        let mut xmin = 0.0;
        let mut ymin = 0.0;
        let mut cell = 1.0;
        let mut ndv = nodata;
        let mut header_done = 0;
        let mut pending: Option<String> = None;
        while header_done < 6 {
            let line = match lines.next() {
                Some(l) => l.to_string(),
                None => break,
            };
            let low = line.trim_start().to_ascii_lowercase();
            if low.starts_with("ncols") || low.starts_with("nrows")
                || low.starts_with("xllcorner") || low.starts_with("yllcorner")
                || low.starts_with("cellsize") || low.starts_with("nodata_value")
            {
                let mut it = line.split_whitespace();
                match it.next().map(|s| s.to_ascii_lowercase()).as_deref() {
                    Some("ncols") => ncols = it.next().unwrap_or("0").parse().unwrap_or(0),
                    Some("nrows") => nrows = it.next().unwrap_or("0").parse().unwrap_or(0),
                    Some("xllcorner") => xmin = it.next().unwrap_or("0").parse().unwrap_or(0.0),
                    Some("yllcorner") => ymin = it.next().unwrap_or("0").parse().unwrap_or(0.0),
                    Some("cellsize") => cell = it.next().unwrap_or("1").parse().unwrap_or(1.0),
                    Some("nodata_value") => ndv = it.next().unwrap_or("-9999").parse().unwrap_or(nodata),
                    _ => {}
                }
                header_done += 1;
            } else {
                pending = Some(line);
                break;
            }
        }
        let mut g = Grid::new(xmin, ymin, cell, ncols, nrows);
        let ndv32 = ndv as f32;
        let mut all_lines: Vec<String> = Vec::new();
        if let Some(p) = pending {
            all_lines.push(p);
        }
        all_lines.extend(lines.map(|s| s.to_string()));
        let mut idx = 0usize;
        'outer: for line in &all_lines {
            for tok in line.split_whitespace() {
                if idx >= ncols * nrows {
                    break 'outer;
                }
                let v: f32 = tok.replace(',', ".").parse().unwrap_or(f32::NAN);
                let v = if v.is_nan() || v == ndv32 { f64::NAN } else { v as f64 };
                g.values[idx] = v;
                idx += 1;
            }
        }
        // 자바 GridIO.readASC의 타입 판정: nodata가 short에 맞고 모든 값이
        // short 범위 정수면 SHORT 경로, 아니면 FLOAT. SHORT 경로에서는 결측을
        // 제외한 최솟값·최대값으로 BYTE(-128 nodata)·UBYTE(255 nodata)를 고른다.
        let nodata_f = ndv as f64;
        let nodata_short = nodata_f == ((nodata_f as f32) as f64)
            && nodata_f >= -32768.0 && nodata_f <= 32767.0;
        let mut all_short = nodata_short;
        let mut min = f64::MAX;
        let mut max = f64::MIN;
        for &v in g.values.iter() {
            if v.is_nan() { continue; }
            if v != v.round() || v < -32768.0 || v > 32767.0 { all_short = false; }
            if v < min { min = v; }
            if v > max { max = v; }
        }
        if !all_short {
            g.grid_type = GridType::Float;
            g.nodata = nodata_f;
        } else if min > -128.0 && max < 128.0 {
            g.grid_type = GridType::Byte;
            g.nodata = -128.0;
        } else if min >= 0.0 && max < 255.0 {
            g.grid_type = GridType::Ubyte;
            g.nodata = 255.0;
        } else {
            g.grid_type = GridType::Short;
            g.nodata = nodata_f;
        }
        // 자바 readASC의 이름: 파일 이름에서 확장자(.asc 4글자)를 뗀 것.
        let stem = std::path::Path::new(path)
            .file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        g.name = stem;
        Ok(g)
    }

    /// ASCII 그리드(.asc)로 쓴다. 원본 GridWriter의 헤더 형식과 같고 nodata는 NaN으로 기록한다.
    /// 자바 GridWriter의 ASC 출력과 같다: 헤더는 공백 정렬, NODATA_value는 정수,
    /// 데이터 셀은 격자 타입이 정수 계열이면 정수, FLOAT/DOUBLE이면 과학표기
    /// "0.#####E0"(최단 십진 표기를 소수부 5자리 HALF_EVEN으로 반올림).
    pub fn write_asc(&self, path: &str, nodata: f64) -> std::io::Result<()> {
        let mut s = String::new();
        s.push_str(&format!(
            "ncols         {}\nnrows         {}\nxllcorner     {}\nyllcorner     {}\ncellsize      {}\nNODATA_value  {}\n",
            self.cols, self.rows, self.xmin, self.ymin, self.cell, nodata as i64));
        let is_int = matches!(self.grid_type,
            GridType::Short | GridType::Byte | GridType::Int | GridType::Ubyte);
        for r in 0..self.rows {
            let line: Vec<String> = (0..self.cols).map(|c| {
                let v = self.values[r * self.cols + c];
                if v.is_nan() { format!("{}", nodata as i64) }
                else if is_int { format!("{}", v as i64) }
                else { java_scientific(v) }
            }).collect();
            s.push_str(&line.join(" "));
            s.push('\n');
        }
        crate::textio::write_crlf(path, &s)
    }

    /// 자바 GridIO.readMXE: GZIP 안의 자바 직렬화 스트림에서 치수·nodata·타입·값을 읽는다.
    pub fn from_mxe(path: &str) -> std::io::Result<Grid> {
        let file = fs::File::open(path)?;
        let mut gz = flate2::read::GzDecoder::new(file);
        let payload = crate::gridio::mxe_read_blocks(&mut gz)?;
        let mut cur = std::io::Cursor::new(payload);
        let xmin = crate::gridio::r_f64_be(&mut cur)?;
        let ymin = crate::gridio::r_f64_be(&mut cur)?;
        let cell = crate::gridio::r_f64_be(&mut cur)?;
        let nrows = crate::gridio::r_i32_be(&mut cur)? as usize;
        let ncols = crate::gridio::r_i32_be(&mut cur)? as usize;
        let nodata = crate::gridio::r_i32_be(&mut cur)? as f64;
        let native = crate::gridio::r_i32_be(&mut cur)?;
        let mut g = Grid::new(xmin, ymin, cell, ncols, nrows);
        g.nodata = nodata;
        let gt = match native {
            0 => GridType::Short,
            1 => GridType::Float,
            2 => GridType::Byte,
            3 => GridType::Int,
            4 => GridType::Double,
            5 => GridType::Ubyte,
            _ => GridType::Float,
        };
        g.grid_type = gt;
        for i in 0..(nrows * ncols) {
            let v = match gt {
                GridType::Short => crate::gridio::r_i16_be(&mut cur)? as f64,
                GridType::Byte => crate::gridio::r_i8(&mut cur)? as f64,
                GridType::Ubyte => {
                    let b = crate::gridio::r_i8(&mut cur)?;
                    if b >= 0 { b as f64 } else { (b as i16 + 256) as f64 }
                }
                GridType::Int => crate::gridio::r_i32_be(&mut cur)? as f64,
                GridType::Double => {
                    let d = crate::gridio::r_f64_be(&mut cur)?;
                    if d.is_nan() { nodata } else { d }
                }
                GridType::Float => {
                    let f = crate::gridio::r_f32_be(&mut cur)?;
                    if f.is_nan() { nodata } else { f as f64 }
                }
            };
            g.values[i] = if v == nodata || v.is_nan() { f64::NAN } else { v };
        }
        g.name = std::path::Path::new(path)
            .file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        Ok(g)
    }

    /// 자바 GridWriter의 .mxe 쓰기: 매직 + 1024바이트 블록을 GZIP으로 감싼다.
    pub fn write_mxe(&self, path: &str) -> std::io::Result<()> {
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        gz.write_all(&[0xac, 0xed, 0x00, 0x05])?;
        let mut payload: Vec<u8> = Vec::new();
        crate::gridio::w_f64_be(&mut payload, self.xmin)?;
        crate::gridio::w_f64_be(&mut payload, self.ymin)?;
        crate::gridio::w_f64_be(&mut payload, self.cell)?;
        crate::gridio::w_i32_be(&mut payload, self.rows as i32)?;
        crate::gridio::w_i32_be(&mut payload, self.cols as i32)?;
        crate::gridio::w_i32_be(&mut payload, self.nodata as i32)?;
        crate::gridio::w_i32_be(&mut payload, self.grid_type as i32)?;
        for r in 0..self.rows {
            for c in 0..self.cols {
                let has = self.has_data(r, c);
                match self.grid_type {
                    GridType::Short => crate::gridio::w_i16_be(
                        &mut payload, if has { self.eval_short(r, c) } else { self.nodata as i16 })?,
                    GridType::Byte => crate::gridio::w_i8(
                        &mut payload, if has { self.eval_byte(r, c) } else { self.nodata as i8 })?,
                    GridType::Int => crate::gridio::w_i32_be(
                        &mut payload, if has { self.eval_int(r, c) } else { self.nodata as i32 })?,
                    GridType::Double => crate::gridio::w_f64_be(
                        &mut payload, if has { self.raw_at(r, c) } else { self.nodata })?,
                    GridType::Float => crate::gridio::w_f32_be(
                        &mut payload, if has { self.values[r * self.cols + c] as f32 } else { self.nodata as f32 })?,
                    GridType::Ubyte => {
                        let v = if has { self.eval_ubyte(r, c) } else { self.nodata as i16 };
                        crate::gridio::w_i8(&mut payload, if v > 127 { (v - 256) as i8 } else { v as i8 })?
                    }
                }
            }
        }
        crate::gridio::mxe_write_blocks(&mut gz, &payload)?;
        let mut out = gz.finish()?;
        // 자바 GZIPOutputStream 헤더의 OS 바이트는 0(FAT/MS-DOS)이고 flate2는
        // 255(알 수 없음)를 쓰므로 자바와 바이트를 맞추려고 0으로 고친다.
        out[9] = 0;
        fs::write(path, out)
    }

    /// 자바 GridIO.readGRD: .grd/.gri 또는 .bil/.hdr 쌍을 읽어 리틀엔디안 값으로 채운다.
    pub fn from_grd(path: &str) -> std::io::Result<Grid> {
        let (hdr, gri) = grd_pair(path);
        let hdr_lower = hdr.to_lowercase();
        let mut g;
        if hdr_lower.ends_with(".hdr") {
            let bh = crate::gridio::BilHeader::load(&hdr)?;
            let nr = bh.get("NROWS").parse::<usize>().unwrap_or(0);
            let nc = bh.get("NCOLS").parse::<usize>().unwrap_or(0);
            let minx = bh.get("ULXMAP").parse::<f64>().unwrap_or(0.0);
            let maxy = bh.get("ULYMAP").parse::<f64>().unwrap_or(0.0);
            let xdim = bh.get("XDIM").parse::<f64>().unwrap_or(1.0);
            let ydim = bh.get("YDIM").parse::<f64>().unwrap_or(1.0);
            let nodata = bh.get("NODATA").parse::<f64>().unwrap_or(-9999.0);
            let nbits = bh.get("NBITS").parse::<i32>().unwrap_or(32);
            let isfloat = bh.get("PIXELTYPE") == "FLOAT";
            let gt = match nbits {
                8 => GridType::Byte,
                16 => GridType::Short,
                32 => if isfloat { GridType::Float } else { GridType::Int },
                64 => GridType::Double,
                _ => GridType::Float,
            };
            let xmin = minx - xdim / 2.0;
            let ymin = maxy - ydim * (nr as f64 - 0.5);
            g = Grid::new(xmin, ymin, xdim, nc, nr);
            g.nodata = nodata;
            g.grid_type = gt;
            g.name = std::path::Path::new(&hdr)
                .file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        } else {
            let ini = crate::gridio::IniFile::load(&hdr)?;
            let ncols = ini.get("GeoReference", "Columns").parse::<usize>().unwrap_or(0);
            let nrows = ini.get("GeoReference", "Rows").parse::<usize>().unwrap_or(0);
            let minx = ini.get("GeoReference", "MinX").parse::<f64>().unwrap_or(0.0);
            let maxx = ini.get("GeoReference", "MaxX").parse::<f64>().unwrap_or(0.0);
            let miny = ini.get("GeoReference", "MinY").parse::<f64>().unwrap_or(0.0);
            let maxy = ini.get("GeoReference", "MaxY").parse::<f64>().unwrap_or(0.0);
            let cellsizex = (maxx - minx) / ncols as f64;
            let cellsizey = (maxy - miny) / nrows as f64;
            if (cellsizex - cellsizey) > cellsizex * 0.000001 {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("그리드 파일 {}: x와 y 해상도가 달라 지원되지 않는다", hdr),
                ));
            }
            let datatype = ini.get("Data", "DataType");
            let dtname = crate::gridio::grd_type_name_of(&datatype).unwrap_or("FLOAT");
            let gt = match dtname {
                "SHORT" => GridType::Short,
                "FLOAT" => GridType::Float,
                "INT" => GridType::Int,
                "DOUBLE" => GridType::Double,
                "BYTE" => GridType::Byte,
                _ => GridType::Float,
            };
            let nodata = ini.get("Data", "NoDataValue").parse::<f64>().unwrap_or(-9999.0);
            g = Grid::new(minx, miny, cellsizex, ncols, nrows);
            g.nodata = nodata;
            g.grid_type = gt;
            g.name = ini.get("General", "Title");
        }
        let file = fs::File::open(&gri)?;
        let mut rd = std::io::BufReader::new(file);
        for i in 0..(g.rows * g.cols) {
            let v = match g.grid_type {
                GridType::Short => crate::gridio::r_i16_le(&mut rd)? as f64,
                GridType::Byte => crate::gridio::r_i8(&mut rd)? as f64,
                GridType::Ubyte => {
                    let b = crate::gridio::r_i8(&mut rd)?;
                    if b >= 0 { b as f64 } else { (b as i16 + 256) as f64 }
                }
                GridType::Int => crate::gridio::r_i32_le(&mut rd)? as f64,
                GridType::Double => {
                    let d = crate::gridio::r_f64_le(&mut rd)?;
                    if d.is_nan() { g.nodata } else { d }
                }
                GridType::Float => {
                    let f = crate::gridio::r_f32_le(&mut rd)?;
                    if f.is_nan() { g.nodata } else { f as f64 }
                }
            };
            g.values[i] = if v == g.nodata || v.is_nan() { f64::NAN } else { v };
        }
        Ok(g)
    }

    /// 자바 GridWriter의 .grd/.bil 쓰기: 리틀엔디안 값 파일과 헤더를 함께 쓴다.
    pub fn write_grd(&self, path: &str) -> std::io::Result<()> {
        let path_lower = path.to_lowercase();
        let root = match path.rfind('.') {
            Some(i) if i > 0 => &path[..i],
            _ => path,
        };
        let (grdfile, grifile) = if path_lower.ends_with(".bil") {
            (format!("{}.hdr", root), format!("{}.bil", root))
        } else {
            (format!("{}.grd", root), format!("{}.gri", root))
        };
        let is_bil = path_lower.ends_with(".bil");
        // 값 쓰기 + GRD 헤더용 최소·최대 추적(자바는 eval의 float 값으로 갱신).
        let mut minw = f64::MAX;
        let mut maxw = f64::MIN;
        let mut started = false;
        let file = fs::File::create(&grifile)?;
        let mut wr = std::io::BufWriter::new(file);
        for r in 0..self.rows {
            for c in 0..self.cols {
                let has = self.has_data(r, c);
                if has {
                    let v = self.eval_typed(r, c);
                    if !started || v < minw { minw = v; }
                    if !started || v > maxw { maxw = v; }
                    started = true;
                }
                match self.grid_type {
                    GridType::Short => crate::gridio::w_i16_le(
                        &mut wr, if has { self.eval_short(r, c) } else { self.nodata as i16 })?,
                    GridType::Int => crate::gridio::w_i32_le(
                        &mut wr, if has { self.eval_int(r, c) } else { self.nodata as i32 })?,
                    GridType::Byte => {
                        // .grd는 서명된 바이트를 short로 쓴다.
                        crate::gridio::w_i16_le(
                            &mut wr, if has { self.eval_byte(r, c) as i16 } else { self.nodata as i16 })?
                    }
                    GridType::Ubyte => {
                        if has {
                            let val = self.eval_ubyte(r, c);
                            crate::gridio::w_i16_le(&mut wr, val)?;
                        } else {
                            crate::gridio::w_i16_le(&mut wr, -1)?;
                        }
                    }
                    GridType::Float => crate::gridio::w_f32_le(
                        &mut wr, if has { self.values[r * self.cols + c] as f32 } else { self.nodata as f32 })?,
                    GridType::Double => crate::gridio::w_f64_le(
                        &mut wr, if has { self.raw_at(r, c) } else { self.nodata })?,
                }
            }
        }
        wr.flush()?;
        // 헤더 쓰기.
        let nodata_out = if self.grid_type == GridType::Ubyte { -1 } else { self.nodata as i32 };
        // 자바 PrintWriter.println은 줄 끝을 \r\n으로 쓴다. double 필드는
        // Double.toString 표기("0.0"), NoDataValue는 (int) 캐스트라 정수다.
        let mut h = String::new();
        if is_bil {
            let rowlength = self.cols * (self.grid_type.nbits() as usize) / 8;
            h.push_str("BYTEORDER     I\r\n");
            h.push_str("LAYOUT        BIL\r\n");
            h.push_str(&format!("NROWS         {}\r\n", self.rows));
            h.push_str(&format!("NCOLS         {}\r\n", self.cols));
            h.push_str("NBANDS        1\r\n");
            h.push_str(&format!("NBITS         {}\r\n", self.grid_type.nbits()));
            if self.grid_type.is_float_type() {
                h.push_str("PIXELTYPE     FLOAT\r\n");
            }
            h.push_str(&format!("BANDROWBYTES  {}\r\n", rowlength));
            h.push_str(&format!("TOTALROWBYTES {}\r\n", rowlength));
            h.push_str("BANDGAPBYTES  0\r\n");
            h.push_str(&format!("NODATA        {}\r\n", nodata_out));
            h.push_str(&format!("ULXMAP        {}\r\n", crate::brt::java_double_string(self.xmin + self.cell / 2.0)));
            h.push_str(&format!("ULYMAP        {}\r\n", crate::brt::java_double_string(self.ymin + self.cell * (self.rows as f64 - 0.5))));
            h.push_str(&format!("XDIM          {}\r\n", crate::brt::java_double_string(self.cell)));
            h.push_str(&format!("YDIM          {}\r\n", crate::brt::java_double_string(self.cell)));
        } else {
            h.push_str("[GeoReference]\r\n");
            h.push_str(&format!("Columns={}\r\n", self.cols));
            h.push_str(&format!("Rows={}\r\n", self.rows));
            h.push_str(&format!("MinX={}\r\n", crate::brt::java_double_string(self.xmin)));
            h.push_str(&format!("MinY={}\r\n", crate::brt::java_double_string(self.ymin)));
            h.push_str(&format!("MaxX={}\r\n", crate::brt::java_double_string(self.xmin + self.cols as f64 * self.cell)));
            h.push_str(&format!("MaxY={}\r\n", crate::brt::java_double_string(self.ymin + self.rows as f64 * self.cell)));
            h.push_str(&format!("ResolutionX={}\r\n", crate::brt::java_double_string(self.cell)));
            h.push_str(&format!("ResolutionY={}\r\n", crate::brt::java_double_string(self.cell)));
            h.push_str("[Data]\r\n");
            h.push_str(&format!("DataType={}\r\n", self.grid_type.grd_type_name()));
            h.push_str(&format!("MinValue={}\r\n", crate::brt::java_double_string(minw)));
            h.push_str(&format!("MaxValue={}\r\n", crate::brt::java_double_string(maxw)));
            h.push_str(&format!("NoDataValue={}\r\n", nodata_out));
            h.push_str("[General]\r\n");
            h.push_str("Creator=MaxEnt\r\n");
            h.push_str(&format!("Version={}\r\n", crate::params::utils::version()));
            h.push_str(&format!("Title={}\r\n", self.name));
            h.push_str(&format!("Created={}\r\n", crate::textio::date_string()));
        }
        fs::write(&grdfile, h)
    }

    /// 자바 GridIO.readGrid: 확장자로 읽기 방식을 고른다.
    pub fn read_grid(path: &str, nodata: f64) -> std::io::Result<Grid> {
        let lower = path.to_lowercase();
        if lower.ends_with(".asc") {
            Grid::from_asc(path, nodata)
        } else if lower.ends_with(".mxe") {
            Grid::from_mxe(path)
        } else if lower.ends_with(".grd") || lower.ends_with(".gri") || lower.ends_with(".bil") {
            Grid::from_grd(path)
        } else {
            Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("파일 {}의 접미사를 인식할 수 없다", path),
            ))
        }
    }
}

/// 자바 GridIO의 .grd/.gri 또는 .bil/.hdr 쌍 경로 결정.
fn grd_pair(path: &str) -> (String, String) {
    let root = match path.rfind('.') {
        Some(i) if i > 0 => &path[..i],
        _ => path,
    };
    let lower = path.to_lowercase();
    if lower.ends_with(".bil") {
        let hdr = if std::path::Path::new(&format!("{}.hdr", root)).exists() {
            format!("{}.hdr", root)
        } else {
            format!("{}.HDR", root)
        };
        (hdr, path.to_string())
    } else {
        let hdr = if std::path::Path::new(&format!("{}.GRD", root)).exists() {
            format!("{}.GRD", root)
        } else if std::path::Path::new(&format!("{}.grd", root)).exists() {
            format!("{}.grd", root)
        } else {
            format!("{}.grd", root)
        };
        let gri = if std::path::Path::new(&format!("{}.GRI", root)).exists() {
            format!("{}.GRI", root)
        } else if std::path::Path::new(&format!("{}.gri", root)).exists() {
            format!("{}.gri", root)
        } else {
            format!("{}.gri", root)
        };
        (hdr, gri)
    }
}

// ---------------------------------------------------------------------------
// LazyGrid: 행 단위로 지연 로드하는 격자
// ---------------------------------------------------------------------------
// 자바 density.LazyGrid 대응. 생성 때 헤더만 읽고, eval이 한 행씩 흐르면서 읽는다.
// 전체 격자를 메모리에 올리지 않으므로 큰 레이어에서 메모리를 아낀다.

enum LazySrc {
    Asc {
        rd: std::io::BufReader<fs::File>,
        tokens: Vec<String>,
        pos: usize,
    },
    Mxe { st: crate::gridio::MxeStream<fs::File> },
    Grd { rd: std::io::BufReader<fs::File> },
}

pub struct LazyGrid {
    pub xmin: f64,
    pub ymin: f64,
    pub cell: f64,
    pub cols: usize,
    pub rows: usize,
    pub nodata: f64,
    pub grid_type: GridType,
    pub name: String,
    /// 현재 적재된 행 인덱스. 초기 -1(아직 아무 행도 안 읽음).
    row: isize,
    current_row: Vec<f64>,
    src: LazySrc,
}

impl LazyGrid {
    /// 자바 LazyGrid(fileName): 확장자로 소스를 고르고 첫 행을 미리 읽는다.
    pub fn new(path: &str) -> std::io::Result<LazyGrid> {
        let lower = path.to_lowercase();
        let mut lg = if lower.ends_with(".asc") {
            LazyGrid::init_asc(path)?
        } else if lower.ends_with(".grd") || lower.ends_with(".gri") || lower.ends_with(".bil") {
            LazyGrid::init_grd(path)?
        } else {
            LazyGrid::init_mxe(path)?
        };
        lg.row = -1;
        lg.current_row = vec![0.0; lg.cols];
        lg.read_row()?;
        lg.name = std::path::Path::new(path)
            .file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        Ok(lg)
    }

    fn init_asc(path: &str) -> std::io::Result<LazyGrid> {
        let file = fs::File::open(path)?;
        let mut rd = std::io::BufReader::new(file);
        // 자바 getDimension: 행 단위 6줄, 각 줄의 두 번째 토큰.
        let mut vals: Vec<String> = Vec::new();
        for _ in 0..6 {
            let mut line = String::new();
            rd.read_line(&mut line)?;
            let tok = line.split_whitespace().nth(1).unwrap_or("").to_string();
            vals.push(tok);
        }
        let cols: usize = vals[0].parse().unwrap_or(0);
        let rows: usize = vals[1].parse().unwrap_or(0);
        let xmin: f64 = vals[2].parse().unwrap_or(0.0);
        let ymin: f64 = vals[3].parse().unwrap_or(0.0);
        let cell: f64 = vals[4].parse().unwrap_or(1.0);
        let nodata: f64 = vals[5].parse().unwrap_or(-9999.0);
        Ok(LazyGrid {
            xmin, ymin, cell, cols, rows, nodata,
            grid_type: GridType::Float, name: String::new(),
            row: -1, current_row: Vec::new(),
            src: LazySrc::Asc { rd, tokens: Vec::new(), pos: 0 },
        })
    }

    fn init_mxe(path: &str) -> std::io::Result<LazyGrid> {
        let file = fs::File::open(path)?;
        let mut st = crate::gridio::MxeStream::new(file)?;
        let xmin = st.read_f64_be()?;
        let ymin = st.read_f64_be()?;
        let cell = st.read_f64_be()?;
        let rows = st.read_i32_be()? as usize;
        let cols = st.read_i32_be()? as usize;
        let nodata = st.read_i32_be()? as f64;
        let native = st.read_i32_be()?;
        let gt = match native {
            0 => GridType::Short, 1 => GridType::Float, 2 => GridType::Byte,
            3 => GridType::Int, 4 => GridType::Double, 5 => GridType::Ubyte,
            _ => GridType::Float,
        };
        Ok(LazyGrid {
            xmin, ymin, cell, cols, rows, nodata,
            grid_type: gt, name: String::new(),
            row: -1, current_row: Vec::new(),
            src: LazySrc::Mxe { st },
        })
    }

    fn init_grd(path: &str) -> std::io::Result<LazyGrid> {
        let (hdr, gri) = grd_pair(path);
        let hdr_lower = hdr.to_lowercase();
        let xmin; let ymin; let cell; let rows; let cols; let nodata; let gt;
        if hdr_lower.ends_with(".hdr") {
            let bh = crate::gridio::BilHeader::load(&hdr)?;
            let nr = bh.get("NROWS").parse::<usize>().unwrap_or(0);
            let nc = bh.get("NCOLS").parse::<usize>().unwrap_or(0);
            let minx = bh.get("ULXMAP").parse::<f64>().unwrap_or(0.0);
            let maxy = bh.get("ULYMAP").parse::<f64>().unwrap_or(0.0);
            let xdim = bh.get("XDIM").parse::<f64>().unwrap_or(1.0);
            let ydim = bh.get("YDIM").parse::<f64>().unwrap_or(1.0);
            nodata = bh.get("NODATA").parse::<f64>().unwrap_or(-9999.0);
            let nbits = bh.get("NBITS").parse::<i32>().unwrap_or(32);
            let isfloat = bh.get("PIXELTYPE") == "FLOAT";
            gt = match nbits {
                8 => GridType::Byte, 16 => GridType::Short,
                32 => if isfloat { GridType::Float } else { GridType::Int },
                64 => GridType::Double, _ => GridType::Float,
            };
            xmin = minx - xdim / 2.0;
            ymin = maxy - ydim * (nr as f64 - 0.5);
            cell = xdim; rows = nr; cols = nc;
        } else {
            let ini = crate::gridio::IniFile::load(&hdr)?;
            cols = ini.get("GeoReference", "Columns").parse::<usize>().unwrap_or(0);
            rows = ini.get("GeoReference", "Rows").parse::<usize>().unwrap_or(0);
            let minx = ini.get("GeoReference", "MinX").parse::<f64>().unwrap_or(0.0);
            let maxx = ini.get("GeoReference", "MaxX").parse::<f64>().unwrap_or(0.0);
            let miny = ini.get("GeoReference", "MinY").parse::<f64>().unwrap_or(0.0);
            let maxy = ini.get("GeoReference", "MaxY").parse::<f64>().unwrap_or(0.0);
            cell = (maxx - minx) / cols as f64;
            let cellsizey = (maxy - miny) / rows as f64;
            if (cell - cellsizey) > cell * 0.000001 {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("그리드 파일 {}: x와 y 해상도가 달라 지원되지 않는다", hdr),
                ));
            }
            let dtname = crate::gridio::grd_type_name_of(&ini.get("Data", "DataType")).unwrap_or("FLOAT");
            gt = match dtname {
                "SHORT" => GridType::Short, "FLOAT" => GridType::Float, "INT" => GridType::Int,
                "DOUBLE" => GridType::Double, "BYTE" => GridType::Byte, _ => GridType::Float,
            };
            nodata = ini.get("Data", "NoDataValue").parse::<f64>().unwrap_or(-9999.0);
            xmin = minx; ymin = miny;
        }
        let file = fs::File::open(&gri)?;
        let rd = std::io::BufReader::new(file);
        Ok(LazyGrid {
            xmin, ymin, cell, cols, rows, nodata,
            grid_type: gt, name: String::new(),
            row: -1, current_row: Vec::new(),
            src: LazySrc::Grd { rd },
        })
    }

    /// 다음 한 행을 읽는다. 자바 LazyGrid.readRow.
    fn read_row(&mut self) -> std::io::Result<()> {
        match &mut self.src {
            LazySrc::Asc { rd, tokens, pos } => {
                let mut j = 0;
                while j < self.cols {
                    if *pos >= tokens.len() {
                        let mut line = String::new();
                        let n = rd.read_line(&mut line)?;
                        if n == 0 {
                            break;
                        }
                        *tokens = line.split_whitespace().map(|s| s.to_string()).collect();
                        *pos = 0;
                        continue;
                    }
                    let tok = tokens[*pos].clone();
                    *pos += 1;
                    let v: f32 = tok.replace(',', ".").parse().unwrap_or(f32::NAN);
                    self.current_row[j] = if v.is_nan() { self.nodata } else { v as f64 };
                    j += 1;
                }
            }
            LazySrc::Mxe { st } => {
                for j in 0..self.cols {
                    let v = match self.grid_type {
                        GridType::Short => st.read_i16_be()? as f64,
                        GridType::Byte => st.read_byte()? as f64,
                        GridType::Ubyte => {
                            let b = st.read_byte()?;
                            if b >= 0 { b as f64 } else { (b as i16 + 256) as f64 }
                        }
                        GridType::Int => st.read_i32_be()? as f64,
                        GridType::Double => {
                            let d = st.read_f64_be()?;
                            if d.is_nan() { self.nodata } else { d }
                        }
                        GridType::Float => {
                            let f = st.read_f32_be()?;
                            if f.is_nan() { self.nodata } else { f as f64 }
                        }
                    };
                    self.current_row[j] = v;
                }
            }
            LazySrc::Grd { rd } => {
                for j in 0..self.cols {
                    let v = match self.grid_type {
                        GridType::Short => crate::gridio::r_i16_le(rd)? as f64,
                        GridType::Byte => crate::gridio::r_i8(rd)? as f64,
                        GridType::Ubyte => {
                            let b = crate::gridio::r_i8(rd)?;
                            if b >= 0 { b as f64 } else { (b as i16 + 256) as f64 }
                        }
                        GridType::Int => crate::gridio::r_i32_le(rd)? as f64,
                        GridType::Double => {
                            let d = crate::gridio::r_f64_le(rd)?;
                            if d.is_nan() { self.nodata } else { d }
                        }
                        GridType::Float => {
                            let f = crate::gridio::r_f32_le(rd)?;
                            if f.is_nan() { self.nodata } else { f as f64 }
                        }
                    };
                    self.current_row[j] = v;
                }
            }
        }
        self.row += 1;
        Ok(())
    }

    /// 자바 LazyGrid.eval: 요청 행까지 한 행씩 읽는다. 이미 지난 행으로 되돌아
    /// 읽으면 자바처럼 에러를 낸다(행 버퍼는 한 행만 보존한다).
    pub fn eval(&mut self, r: usize, c: usize) -> std::io::Result<f64> {
        while (r as isize) > self.row {
            self.read_row()?;
        }
        if (r as isize) < self.row {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("LazyGrid: trying to read from a row after it has been processed (row {})", r),
            ));
        }
        Ok(self.current_row[c])
    }

    /// 자바 LazyGrid.hasData: 결측이 아닌 셀.
    pub fn has_data(&mut self, r: usize, c: usize) -> std::io::Result<bool> {
        let v = self.eval(r, c)?;
        Ok(v != self.nodata as f64)
    }

    /// 자바 LazyGrid.eval(double[] xy): 좌표로 셀 값을 읽는다.
    pub fn eval_xy(&mut self, x: f64, y: f64) -> std::io::Result<f64> {
        let cf = ((x - self.xmin) / self.cell).floor();
        let rf = self.rows as f64 - 1.0 - ((y - self.ymin) / self.cell).floor();
        if !cf.is_finite() || !rf.is_finite() || cf < 0.0 || rf < 0.0 {
            return Ok(f64::NAN);
        }
        let c = cf as usize;
        let r = rf as usize;
        if c >= self.cols || r >= self.rows {
            return Ok(f64::NAN);
        }
        self.eval(r, c)
    }
}

#[cfg(test)]
mod tests {
    use super::java_scientific;

    #[test]
    fn java_scientific_표기() {
        // 자바 DecimalFormat("0.#####E0") 실측 표기.
        assert_eq!(java_scientific(16.0), "1.6E1");
        assert_eq!(java_scientific(1.0), "1E0");
        assert_eq!(java_scientific(-0.001), "-1E-3");
        assert_eq!(java_scientific(0.0), "0E0");
    }

    #[test]
    fn java_scientific_올림_지수() {
        // 반올림 올림이 맨 앞 자리를 넘지 않으면 지수는 그대로다.
        // 자바 예측 격자 실측: 0.9969047124538674 → 9.96905E-1.
        assert_eq!(java_scientific(0.9969047124538674), "9.96905E-1");
        assert_eq!(java_scientific(0.009132615449333858), "9.13262E-3");
        // 올림이 자리를 넘기면 지수가 올라간다: 0.9999995 → 1E0.
        assert_eq!(java_scientific(0.9999995), "1E0");
    }
}
