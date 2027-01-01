//! 원본 GridIO·GridWriter·RunLengthEncoding·com/macfaq/io의 이진 입출력 기반.
//!
//! .mxe는 자바 직렬화 스트림(매직 AC ED 00 05 + 1024바이트 블록)에 GZIP을 씌운 형태이고,
//! .grd/.bil은 리틀엔디안 값 파일에 헤더(.grd는 INI, .bil은 공백 텍스트)를 붙인 형태이다.
//! 이 모듈은 그 두 형식의 저수준 읽기·쓰기와 런-길이 부호화를 제공한다.

use std::io::{self, Read, Write};

// ---------------------------------------------------------------------------
// 엔디안 기본형 읽기·쓰기
// ---------------------------------------------------------------------------

pub fn r_i8(rd: &mut dyn Read) -> io::Result<i8> {
    let mut b = [0u8; 1];
    rd.read_exact(&mut b)?;
    Ok(b[0] as i8)
}

pub fn r_i16_le(rd: &mut dyn Read) -> io::Result<i16> {
    let mut b = [0u8; 2];
    rd.read_exact(&mut b)?;
    Ok(i16::from_le_bytes(b))
}

pub fn r_i16_be(rd: &mut dyn Read) -> io::Result<i16> {
    let mut b = [0u8; 2];
    rd.read_exact(&mut b)?;
    Ok(i16::from_be_bytes(b))
}

pub fn r_i32_le(rd: &mut dyn Read) -> io::Result<i32> {
    let mut b = [0u8; 4];
    rd.read_exact(&mut b)?;
    Ok(i32::from_le_bytes(b))
}

pub fn r_i32_be(rd: &mut dyn Read) -> io::Result<i32> {
    let mut b = [0u8; 4];
    rd.read_exact(&mut b)?;
    Ok(i32::from_be_bytes(b))
}

pub fn r_f32_le(rd: &mut dyn Read) -> io::Result<f32> {
    let mut b = [0u8; 4];
    rd.read_exact(&mut b)?;
    Ok(f32::from_le_bytes(b))
}

pub fn r_f32_be(rd: &mut dyn Read) -> io::Result<f32> {
    let mut b = [0u8; 4];
    rd.read_exact(&mut b)?;
    Ok(f32::from_be_bytes(b))
}

pub fn r_f64_be(rd: &mut dyn Read) -> io::Result<f64> {
    let mut b = [0u8; 8];
    rd.read_exact(&mut b)?;
    Ok(f64::from_be_bytes(b))
}

pub fn r_f64_le(rd: &mut dyn Read) -> io::Result<f64> {
    let mut b = [0u8; 8];
    rd.read_exact(&mut b)?;
    Ok(f64::from_le_bytes(b))
}

pub fn w_f64_le(wr: &mut dyn Write, v: f64) -> io::Result<()> {
    wr.write_all(&v.to_le_bytes())
}

pub fn w_i8(wr: &mut dyn Write, v: i8) -> io::Result<()> {
    wr.write_all(&[v as u8])
}

pub fn w_i16_le(wr: &mut dyn Write, v: i16) -> io::Result<()> {
    wr.write_all(&v.to_le_bytes())
}

pub fn w_i16_be(wr: &mut dyn Write, v: i16) -> io::Result<()> {
    wr.write_all(&v.to_be_bytes())
}

pub fn w_i32_le(wr: &mut dyn Write, v: i32) -> io::Result<()> {
    wr.write_all(&v.to_le_bytes())
}

pub fn w_i32_be(wr: &mut dyn Write, v: i32) -> io::Result<()> {
    wr.write_all(&v.to_be_bytes())
}

pub fn w_f32_le(wr: &mut dyn Write, v: f32) -> io::Result<()> {
    wr.write_all(&v.to_le_bytes())
}

pub fn w_f32_be(wr: &mut dyn Write, v: f32) -> io::Result<()> {
    wr.write_all(&v.to_be_bytes())
}

pub fn w_f64_be(wr: &mut dyn Write, v: f64) -> io::Result<()> {
    wr.write_all(&v.to_be_bytes())
}

// ---------------------------------------------------------------------------
// .mxe 블록 프레이밍
// ---------------------------------------------------------------------------
// 자바 BlockDataOutputStream은 1024바이트 버퍼를 채울 때마다 블록을 쓴다.
// 길이가 255 이하이면 0x77 + 1바이트 길이, 그 이상이면 0x7a + 4바이트(빅엔디안) 길이.
// 매직(AC ED 00 05)은 블록 앞에 따로 온다.

const MXE_BLOCK: usize = 1024;

pub fn mxe_write_blocks<W: Write>(w: &mut W, payload: &[u8]) -> io::Result<()> {
    let mut off = 0;
    while off < payload.len() {
        let end = (off + MXE_BLOCK).min(payload.len());
        let chunk = &payload[off..end];
        let len = chunk.len();
        if len <= 255 {
            w.write_all(&[0x77])?;
            w.write_all(&[len as u8])?;
        } else {
            w.write_all(&[0x7a])?;
            w.write_all(&(len as u32).to_be_bytes())?;
        }
        w.write_all(chunk)?;
        off = end;
    }
    Ok(())
}

/// 매직을 건너뛰고 모든 블록 페이로드를 이어 붙인 바이트 스트림을 돌려준다.
pub fn mxe_read_blocks<R: Read>(r: &mut R) -> io::Result<Vec<u8>> {
    let mut magic = [0u8; 4];
    r.read_exact(&mut magic)?;
    if magic != [0xac, 0xed, 0x00, 0x05] {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "나쁜 .mxe 매직"));
    }
    let mut out: Vec<u8> = Vec::new();
    let mut marker = [0u8; 1];
    loop {
        match r.read(&mut marker)? {
            0 => break, // 끝
            _ => {}
        }
        let len = match marker[0] {
            0x77 => {
                let mut l = [0u8; 1];
                r.read_exact(&mut l)?;
                l[0] as usize
            }
            0x7a => {
                let mut l = [0u8; 4];
                r.read_exact(&mut l)?;
                u32::from_be_bytes(l) as usize
            }
            other => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("나쁜 .mxe 블록 마커 0x{:02x}", other),
                ))
            }
        };
        let mut buf = vec![0u8; len];
        r.read_exact(&mut buf)?;
        out.extend_from_slice(&buf);
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// INI 파서(.grd 헤더)와 BIL 헤더 파서
// ---------------------------------------------------------------------------

/// 자바 GetIniValueParser의 읽기 전용 대응: 섹션·필드 이름은 소문자로, 값은 trim.
pub struct IniFile {
    map: std::collections::HashMap<(String, String), String>,
}

impl IniFile {
    pub fn load(path: &str) -> io::Result<IniFile> {
        let text = std::fs::read_to_string(path)?;
        let mut map = std::collections::HashMap::new();
        let mut subject = String::new();
        for line in text.lines() {
            let line = line.trim();
            if line.starts_with('[') && line.ends_with(']') {
                subject = line[1..line.len() - 1].to_lowercase();
            } else if let Some(eq) = line.find('=') {
                if line.starts_with(';') {
                    continue;
                }
                let variable = line[..eq].trim().to_lowercase();
                let value = line[eq + 1..].trim().to_string();
                if !variable.is_empty() && !value.is_empty() {
                    map.insert((subject.clone(), variable), value);
                }
            }
        }
        Ok(IniFile { map })
    }

    pub fn get(&self, subject: &str, variable: &str) -> String {
        self.map
            .get(&(subject.to_lowercase(), variable.to_lowercase()))
            .cloned()
            .unwrap_or_default()
    }
}

/// 자바 GridIO.GRDHeader의 BIL(.hdr) 헤더: 공백으로 나눈 키·값, 키는 대문자.
pub struct BilHeader {
    pub map: std::collections::HashMap<String, String>,
}

impl BilHeader {
    pub fn load(path: &str) -> io::Result<BilHeader> {
        let text = std::fs::read_to_string(path)?;
        let mut map = std::collections::HashMap::new();
        for line in text.lines() {
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.len() > 1 {
                map.insert(fields[0].to_uppercase(), fields[1].to_string());
            }
        }
        Ok(BilHeader { map })
    }

    pub fn get(&self, key: &str) -> String {
        self.map.get(&key.to_uppercase()).cloned().unwrap_or_default()
    }
}

// ---------------------------------------------------------------------------
// GRD 타입 이름 표
// ---------------------------------------------------------------------------

/// 자바 GridIO.GRDTypeNames: .grd 헤더의 DataType을 Grid 타입 이름으로 환원.
pub fn grd_type_name_of(datatype: &str) -> Option<&'static str> {
    let up = datatype.to_uppercase();
    Some(match up.as_str() {
        "SMALLINT" | "INT2BYTES" | "INT2B" | "INT2S" => "SHORT",
        "SINGLE" | "FLT4BYTES" | "FLT4B" | "FLT4S" => "FLOAT",
        "LONGINT" | "INTEGER" | "INT4BYTES" | "INT4B" | "INT4S" => "INT",
        "FLT8BYTES" | "FLT8B" | "FLT8S" => "DOUBLE",
        "INT1B" | "INT1S" => "BYTE",
        _ => return None,
    })
}

// ---------------------------------------------------------------------------
// RunLengthEncoding
// ---------------------------------------------------------------------------
// 부호 없는 카운트 바이트 b는 값 하나를 b+1번, 음수 -b는 리터럴 b개를 뜻한다.
// 128개 초과 연속은 카운트 127(128개)로 쪼갠다. 압축률은 (카운트+값*bpp)/(길이*bpp).

pub struct Rle {
    pub counts_used: usize,
    pub vals_used: usize,
    pub ratio: f64,
}

impl Rle {
    pub fn new() -> Rle {
        Rle { counts_used: 0, vals_used: 0, ratio: 0.0 }
    }

    /// 자바 RunLengthEncoding.compress. bpp는 값 하나당 바이트(정수·짧은 2, float 4).
    pub fn compress<T: Copy + PartialEq>(&mut self, from: &[T], bpp: usize) -> (Vec<i8>, Vec<T>) {
        let mut counts: Vec<i8> = Vec::new();
        let mut vals: Vec<T> = Vec::new();
        let mut start = 0usize;
        let n = from.len();
        while start < n {
            let current = from[start];
            let mut i = start + 1;
            while i < n && from[i] == current {
                i += 1;
            }
            while i > start + 128 {
                counts.push(127);
                vals.push(current);
                start += 128;
            }
            if i == start + 1 {
                // 리터럴run: 서로 다른 값들을 하나씩 모은다.
                while i <= n && (i == n || from[i] != from[i - 1]) {
                    vals.push(from[i - 1]);
                    i += 1;
                }
                let mut cnt = i as isize - start as isize - 1;
                while cnt > 128 {
                    counts.push(-128);
                    cnt -= 128;
                }
                if cnt > 0 {
                    counts.push(-(cnt as i8));
                }
                start = i - 1;
            } else {
                counts.push((i - start - 1) as i8);
                vals.push(current);
                start = i;
            }
        }
        self.counts_used = counts.len();
        self.vals_used = vals.len();
        self.ratio = (counts.len() + bpp * vals.len()) as f64 / (bpp * n) as f64;
        (counts, vals)
    }

    /// 자바 RunLengthEncoding.decompress.
    pub fn decompress<T: Copy>(&self, counts: &[i8], vals: &[T], into: &mut [T]) {
        let mut tcnt = 0usize;
        let mut vcnt = 0usize;
        for &b in counts {
            if b < 0 {
                for _ in b..0 {
                    into[tcnt] = vals[vcnt];
                    tcnt += 1;
                    vcnt += 1;
                }
            } else {
                for _ in 0..=b {
                    into[tcnt] = vals[vcnt];
                    tcnt += 1;
                }
                vcnt += 1;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// .mxe 스트림 리더
// ---------------------------------------------------------------------------
// 자바 LazyGrid처럼 GZIP을 흐르면서 블록 하나씩 읽어 행 단위로 값을 뺀다.
// 블록 경계를 넘어 빅엔디안 기본형을 읽는다.

pub struct MxeStream<R: Read> {
    gz: flate2::read::GzDecoder<R>,
    block: Vec<u8>,
    pos: usize,
    eof: bool,
}

impl<R: Read> MxeStream<R> {
    pub fn new(r: R) -> io::Result<MxeStream<R>> {
        let mut s = MxeStream { gz: flate2::read::GzDecoder::new(r), block: Vec::new(), pos: 0, eof: false };
        let mut magic = [0u8; 4];
        s.gz.read_exact(&mut magic)?;
        if magic != [0xac, 0xed, 0x00, 0x05] {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "나쁜 .mxe 매직"));
        }
        Ok(s)
    }

    fn fill(&mut self) -> io::Result<()> {
        if self.pos < self.block.len() {
            return Ok(());
        }
        if self.eof {
            return Ok(());
        }
        let mut marker = [0u8; 1];
        if self.gz.read(&mut marker)? == 0 {
            self.eof = true;
            self.block.clear();
            self.pos = 0;
            return Ok(());
        }
        let len = match marker[0] {
            0x77 => {
                let mut l = [0u8; 1];
                self.gz.read_exact(&mut l)?;
                l[0] as usize
            }
            0x7a => {
                let mut l = [0u8; 4];
                self.gz.read_exact(&mut l)?;
                u32::from_be_bytes(l) as usize
            }
            other => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("나쁜 .mxe 블록 마커 0x{:02x}", other),
                ))
            }
        };
        self.block = vec![0u8; len];
        self.gz.read_exact(&mut self.block)?;
        self.pos = 0;
        Ok(())
    }

    pub fn read_byte(&mut self) -> io::Result<i8> {
        self.fill()?;
        if self.pos >= self.block.len() {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, ".mxe 끝"));
        }
        let b = self.block[self.pos];
        self.pos += 1;
        Ok(b as i8)
    }

    pub fn read_i16_be(&mut self) -> io::Result<i16> {
        let lo = self.read_byte()? as u8 as i16;
        let hi = self.read_byte()? as u8 as i16;
        Ok((hi << 8) | lo)
    }

    pub fn read_i32_be(&mut self) -> io::Result<i32> {
        let mut v: u32 = 0;
        for shift in [24, 16, 8, 0] {
            let b = self.read_byte()? as u8 as u32;
            v |= b << shift;
        }
        Ok(v as i32)
    }

    pub fn read_f32_be(&mut self) -> io::Result<f32> {
        let bits = self.read_i32_be()?;
        Ok(f32::from_bits(bits as u32))
    }

    pub fn read_f64_be(&mut self) -> io::Result<f64> {
        let mut bits: u64 = 0;
        for shift in [56, 48, 40, 32, 24, 16, 8, 0] {
            let b = self.read_byte()? as u8 as u64;
            bits |= b << shift;
        }
        Ok(f64::from_bits(bits))
    }
}