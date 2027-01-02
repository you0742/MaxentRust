//! 정합성 매니페스트: 학습 폴더 루트와 투영 폴더별 maxent_manifest.json.
//!
//! 자바 원본에는 없는 이식본 전용 기능이다. 학습이 끝날 때 출력 루트(학습
//! 폴더)에 현재 상태 기록(모델 파트)을 쓴다. 투영 폴더 하나가 끝날 때 그
//! 기록을 복사해 폴더 안에 남기고, 거기에 폴더 파트(반복 번호, 종 접두 .asc
//! 파일 해시, 완료 시각)를 붙인다. 다시 실행할 때 check가 루트 기록과 폴더
//! 사본, 현재 파일을 서로 비교해 어긴 폴더 목록을 돌려주고, GUI가 그 목록으로
//! 재투영 여부를 묻는 dialog를 띄운다.
//!
//! 해시는 SHA-256 hex다.

use std::path::{Path, PathBuf};
use sha2::{Sha256, Digest};

/// 매니페스트 읽기-수정-쓰기를 직렬화한다. 같은 폴더를 병렬 워커가 동시에
/// 기록해 유실이 생기는 것을 막는다. 서로 다른 폴더는 파일이 달라 경쟁이 없다.
static WRITE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// 파일 하나를 읽어 SHA-256 hex 문자열을 돌려준다. 없으면 None.
pub fn sha256_file(path: &Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    let mut h = Sha256::new();
    h.update(&bytes);
    Some(h.finalize().iter().map(|b| format!("{:02x}", b)).collect())
}

/// 모델 파트 기록. 람다스 파일에서 해시를 계산하고 시각을 지금으로 박는다.
#[derive(Clone)]
pub struct ModelStamp {
    pub species: String,
    pub lambdas_sha256: String,
    pub replicates: usize,
    pub replicate_lambdas: Vec<String>,
    pub trained_at: String,
    pub layers: String,
    pub outputformat: String,
}

impl ModelStamp {
    /// 출력 루트의 람다스 파일들로 모델 기록을 만든다. 기준 파일이 없으면
    /// 반복 파일 해시만 채워지고 기준 해시는 빈 문자열이 된다.
    pub fn new(out_dir: &str, species: &str, replicates: usize, layers: &str, outputformat: &str) -> ModelStamp {
        let lambdas_sha256 = sha256_file(&Path::new(out_dir).join(format!("{species}.lambdas"))).unwrap_or_default();
        let replicate_lambdas = (0..replicates)
            .filter_map(|i| sha256_file(&Path::new(out_dir).join(format!("{species}_{i}.lambdas"))))
            .collect();
        ModelStamp {
            species: species.to_string(),
            lambdas_sha256,
            replicates,
            replicate_lambdas,
            trained_at: now_local(),
            layers: layers.to_string(),
            outputformat: outputformat.to_string(),
        }
    }
}

/// 검증 결과. 모델이 바뀌었는지와 어긴 폴더 상대 경로 목록을 담는다.
#[derive(Clone)]
pub struct Mismatch {
    pub model_changed: bool,
    pub folders: Vec<String>,
}

#[cfg(windows)]
#[repr(C)]
struct SYSTEMTIME {
    year: u16, month: u16, day_of_week: u16, day: u16,
    hour: u16, minute: u16, second: u16, milliseconds: u16,
}

#[cfg(windows)]
#[allow(clashing_extern_declarations)]
#[link(name = "kernel32")]
extern "system" {
    // textio.rs의 같은 이름 선언과 시그니처가 겹치지 않게 다른 이름으로 둔다.
    #[link_name = "GetLocalTime"]
    fn GetLocalTimeM(t: *mut SYSTEMTIME) -> i32;
}

/// 현재 지역 시각을 "yyyy-mm-dd HH:MM:SS"로 돌려준다.
pub fn now_local() -> String {
    #[cfg(windows)]
    {
        let mut t = SYSTEMTIME { year: 0, month: 0, day_of_week: 0, day: 0, hour: 0, minute: 0, second: 0, milliseconds: 0 };
        unsafe { GetLocalTimeM(&mut t) };
        format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", t.year, t.month, t.day, t.hour, t.minute, t.second)
    }
    #[cfg(not(windows))]
    {
        // 비윈도우는 UTC를 그대로 쓴다. 이식본은 Windows 전용이라 드물다.
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let days = secs / 86400;
        let tod = secs % 86400;
        // 1970-01-01 기준 일수를 연월일로 되돌린다(그레고리력).
        let z = days + 719468;
        let era = z / 146097;
        let doe = z - era * 146097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        let y = if m <= 2 { y + 1 } else { y };
        format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", y, m, d, tod / 3600, (tod / 60) % 60, tod % 60)
    }
}

fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        if c == '\\' { out.push_str("\\\\"); }
        else if c == '"' { out.push_str("\\\""); }
        else { out.push(c); }
    }
    out.push('"');
    out
}

fn unesc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev = false;
    for c in s.chars() {
        if prev {
            out.push(if c == 'n' { '\n' } else { c });
            prev = false;
        } else if c == '\\' {
            prev = true;
        } else {
            out.push(c);
        }
    }
    out
}

/// 매니페스트 경로를 돌려준다. dir는 매니페스트를 담을 폴더다.
pub fn manifest_path(dir: &str) -> PathBuf {
    Path::new(dir).join("maxent_manifest.json")
}

/// 폴더 하나의 매니페스트를 읽어 온다. 없거나 깨졌으면 None.
pub fn read(dir: &str) -> Option<Manifest> {
    let text = std::fs::read_to_string(manifest_path(dir)).ok()?;
    parse(&text)
}

/// 매니페스트 전체. 한 폴더분이다. JSON은 직접 조립하고 직접 읽는다(크레이트 추가 없이).
#[derive(Clone)]
pub struct Manifest {
    pub species: String,
    pub lambdas_sha256: String,
    pub replicates: usize,
    pub replicate_lambdas: Vec<String>,
    pub trained_at: String,
    pub layers: String,
    pub outputformat: String,
    pub folder_replicates: Vec<usize>,
    pub done_at: String,
    pub files: Vec<(String, String)>,
}

impl Manifest {
    fn empty() -> Manifest {
        Manifest {
            species: String::new(),
            lambdas_sha256: String::new(),
            replicates: 0,
            replicate_lambdas: vec![],
            trained_at: String::new(),
            layers: String::new(),
            outputformat: String::new(),
            folder_replicates: vec![],
            done_at: String::new(),
            files: vec![],
        }
    }
}

/// 매니페스트를 쓴다. JSON은 줄 단위 파서가 읽을 수 있는 고정 형식이다.
pub fn write(dir: &str, m: &Manifest) {
    let mut s = String::new();
    s.push_str("{\n");
    s.push_str(&format!("  \"species\": {},\n", esc(&m.species)));
    s.push_str(&format!("  \"lambdas_sha256\": {},\n", esc(&m.lambdas_sha256)));
    s.push_str(&format!("  \"replicates\": {},\n", m.replicates));
    s.push_str("  \"replicate_lambdas\": [");
    for (i, h) in m.replicate_lambdas.iter().enumerate() {
        if i > 0 { s.push_str(", "); }
        s.push_str(&esc(h));
    }
    s.push_str("],\n");
    s.push_str(&format!("  \"trained_at\": {},\n", esc(&m.trained_at)));
    s.push_str(&format!("  \"layers\": {},\n", esc(&m.layers)));
    s.push_str(&format!("  \"outputformat\": {},\n", esc(&m.outputformat)));
    let reps: Vec<String> = m.folder_replicates.iter().map(|x| x.to_string()).collect();
    s.push_str(&format!("  \"folder_replicates\": [{}],\n", reps.join(", ")));
    s.push_str(&format!("  \"done_at\": {},\n", esc(&m.done_at)));
    s.push_str("  \"files\": [\n");
    for (j, (n, h)) in m.files.iter().enumerate() {
        s.push_str(&format!("    [{}, {}]{}\n", esc(n), esc(h),
            if j + 1 < m.files.len() { "," } else { "" }));
    }
    s.push_str("  ]\n}\n");
    std::fs::write(manifest_path(dir), s).ok();
}

/// 줄에서 "key": "값" 필드의 값(따옴표 벗긴 것)을 꺼낸다.
fn str_field(line: &str, key: &str) -> Option<String> {
    let prefix = format!("\"{}\":", key);
    let rest = line.strip_prefix(&prefix)?;
    let rest = rest.trim();
    let rest = rest.strip_prefix('"')?;
    let end = rest.rfind('"')?;
    Some(unesc(&rest[..end]))
}

/// 줄에서 "key": 숫자 필드의 값을 꺼낸다.
fn num_field(line: &str, key: &str) -> Option<usize> {
    let prefix = format!("\"{}\":", key);
    let rest = line.strip_prefix(&prefix)?;
    let rest = rest.trim().trim_end_matches(',').trim();
    rest.parse::<usize>().ok()
}

/// "replicate_lambdas": ["a", "b"] 형식의 문자열 배열을 꺼낸다.
fn str_array(line: &str, key: &str) -> Option<Vec<String>> {
    let prefix = format!("\"{}\":", key);
    let rest = line.strip_prefix(&prefix)?;
    let rest = rest.trim().trim_end_matches(',').trim();
    let rest = rest.strip_prefix('[')?.strip_suffix(']')?;
    if rest.trim().is_empty() { return Some(vec![]); }
    let mut out = vec![];
    for part in rest.split(',') {
        let part = part.trim().trim_end_matches('"');
        if let Some(v) = part.strip_prefix('"') { out.push(unesc(v)); }
    }
    Some(out)
}

/// "folder_replicates": [0, 1] 형식의 숫자 배열을 꺼낸다.
fn num_array(line: &str, key: &str) -> Option<Vec<usize>> {
    let prefix = format!("\"{}\":", key);
    let rest = line.strip_prefix(&prefix)?;
    let rest = rest.trim().trim_end_matches(',').trim();
    let rest = rest.strip_prefix('[')?.strip_suffix(']')?;
    if rest.trim().is_empty() { return Some(vec![]); }
    Some(rest.split(',').filter_map(|x| x.trim().parse::<usize>().ok()).collect())
}

/// ["이름", "해시"] 한 쌍을 꺼낸다. 줄 끝 쉼표는 벗긴다.
fn pair(line: &str) -> Option<(String, String)> {
    let rest = line.trim().trim_end_matches(',').trim();
    let rest = rest.strip_prefix('[')?.trim();
    let rest = rest.strip_suffix(']')?;
    let mut it = rest.splitn(2, ',');
    let a = it.next()?.trim();
    let b = it.next()?.trim();
    let a = a.strip_prefix('"')?.strip_suffix('"')?;
    let b = b.strip_prefix('"')?.strip_suffix('"')?;
    Some((unesc(a), unesc(b)))
}

/// 고정 형식 JSON을 줄 단위로 읽어 매니페스트로 되돌린다.
fn parse(t: &str) -> Option<Manifest> {
    let mut m = Manifest::empty();
    let mut in_files = false;
    for line in t.lines() {
        let l = line.trim();
        if in_files {
            if let Some((n, h)) = pair(l) { m.files.push((n, h)); }
            if l.starts_with(']') { in_files = false; }
            continue;
        }
        if l.starts_with("\"files\"") { in_files = true; continue; }
        if let Some(v) = str_field(l, "species") { m.species = v; }
        if let Some(v) = str_field(l, "lambdas_sha256") { m.lambdas_sha256 = v; }
        if let Some(v) = num_field(l, "replicates") { m.replicates = v; }
        if let Some(v) = str_array(l, "replicate_lambdas") { m.replicate_lambdas = v; }
        if let Some(v) = str_field(l, "trained_at") { m.trained_at = v; }
        if let Some(v) = str_field(l, "layers") { m.layers = v; }
        if let Some(v) = str_field(l, "outputformat") { m.outputformat = v; }
        if let Some(v) = num_array(l, "folder_replicates") { m.folder_replicates = v; }
        if let Some(v) = str_field(l, "done_at") { m.done_at = v; }
    }
    Some(m)
}

/// 폴더 아래에서 종 접두 .asc 파일들의 (이름, 해시) 목록을 모은다.
fn scan_asc(sub: &Path, species: &str) -> Vec<(String, String)> {
    let mut out = vec![];
    let Ok(rd) = std::fs::read_dir(sub) else { return out };
    let mut paths: Vec<PathBuf> = rd.filter_map(|e| e.ok()).map(|e| e.path())
        .filter(|p| p.extension().map(|x| x == "asc").unwrap_or(false))
        .filter(|p| p.file_stem().unwrap().to_string_lossy().starts_with(&format!("{}_", species)))
        .collect();
    paths.sort();
    for p in paths {
        if let Some(h) = sha256_file(&p) {
            out.push((p.file_name().unwrap().to_string_lossy().into_owned(), h));
        }
    }
    out
}

fn sub_path(out_dir: &str, rel: &str) -> PathBuf {
    if rel.is_empty() { PathBuf::from(out_dir) } else { Path::new(out_dir).join(rel) }
}

/// 학습이 끝난 뒤 출력 루트(학습 폴더)에 현재 상태 기록을 쓴다. 모델 파트만
/// 담고 폴더 파트는 비어 있다. 이 기록이 이후 폴더 사본의 원본이 된다.
pub fn record_model(out_dir: &str, species: &str, layers: &str, outputformat: &str, replicates: usize) {
    let _guard = WRITE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut m = read(out_dir).unwrap_or_else(Manifest::empty);
    m.species = species.to_string();
    m.lambdas_sha256 = sha256_file(&Path::new(out_dir).join(format!("{species}.lambdas"))).unwrap_or_default();
    m.replicates = replicates;
    m.replicate_lambdas = (0..replicates)
        .filter_map(|i| sha256_file(&Path::new(out_dir).join(format!("{species}_{i}.lambdas"))))
        .collect();
    m.trained_at = now_local();
    m.layers = layers.to_string();
    m.outputformat = outputformat.to_string();
    write(out_dir, &m);
}

/// 투영 폴더 하나가 끝난 뒤 루트 기록을 복사해 그 폴더 안에 남긴다. 루트
/// 기록이 없으면(투영만 한 경우) 람다스 파일에서 모델 파트를 계산한다.
/// 같은 폴더에 이미 사본이 있으면 해시와 완료 시각을 갱신한다.
pub fn record_projection(out_dir: &str, species: &str, rel: &str, replicates: &[usize]) {
    let dir = sub_path(out_dir, rel);
    let _guard = WRITE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut m = read(out_dir).unwrap_or_else(|| {
        // 루트 기록이 없으면 현재 람다스 파일로 모델 파트를 메운다.
        let stamp = ModelStamp::new(out_dir, species, replicates.len(), "", "");
        let mut m = Manifest::empty();
        m.species = stamp.species;
        m.lambdas_sha256 = stamp.lambdas_sha256;
        m.replicates = stamp.replicates;
        m.replicate_lambdas = stamp.replicate_lambdas;
        m.trained_at = stamp.trained_at;
        m.layers = stamp.layers;
        m.outputformat = stamp.outputformat;
        m
    });
    m.folder_replicates = replicates.to_vec();
    m.files = scan_asc(&dir, species);
    m.done_at = now_local();
    write(&dir.to_string_lossy(), &m);
}

/// 선택한 폴더들의 정합성을 검사한다. 루트 기록과 폴더 사본, 현재 파일을
/// 서로 비교한다. 루트 기록이 없으면(처음 실행) None이다. 폴더 사본이
/// 없거나 사본의 모델 해시가 루트 기록과 다르거나 파일 해시가 다르면 그
/// 폴더를 어긴 것으로 돌려준다.
pub fn check(out_dir: &str, species: &str, selected: &[String]) -> Option<Mismatch> {
    let root = read(out_dir)?;
    let cur_base = sha256_file(&Path::new(out_dir).join(format!("{species}.lambdas"))).unwrap_or_default();
    let mut model_changed = root.species != species || root.lambdas_sha256 != cur_base;
    if !model_changed {
        let cur_reps: Vec<String> = (0..root.replicates)
            .filter_map(|i| sha256_file(&Path::new(out_dir).join(format!("{species}_{i}.lambdas"))))
            .collect();
        if cur_reps != root.replicate_lambdas { model_changed = true; }
    }
    let mut folders = vec![];
    for rel in selected {
        let dir = sub_path(out_dir, rel);
        let Some(f) = read(&dir.to_string_lossy()) else {
            folders.push(rel.clone());
            continue;
        };
        // 두 데이터 비교: 폴더 사본의 모델 해시가 루트 기록과 같은지.
        if f.lambdas_sha256 != root.lambdas_sha256 || f.replicate_lambdas != root.replicate_lambdas {
            folders.push(rel.clone());
            continue;
        }
        let cur = scan_asc(&dir, species);
        let same = f.files.len() == cur.len()
            && f.files.iter().all(|(n, h)| cur.iter().any(|(n2, h2)| n == n2 && h == h2));
        if !same { folders.push(rel.clone()); }
    }
    if model_changed || !folders.is_empty() { Some(Mismatch { model_changed, folders }) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 매니페스트_왕복() {
        let dir = std::env::temp_dir().join("maxent_manifest_test1");
        std::fs::create_dir_all(&dir).ok();
        let mut m = Manifest::empty();
        m.species = "종".into();
        m.lambdas_sha256 = "abc123".into();
        m.replicates = 2;
        m.replicate_lambdas = vec!["h0".into(), "h1".into()];
        m.trained_at = now_local();
        m.layers = "레이어".into();
        m.outputformat = "asc".into();
        m.folder_replicates = vec![0, 1];
        m.files = vec![("종_0.asc".into(), "h0".into()), ("종_폴더_avg.asc".into(), "havg".into())];
        m.done_at = now_local();
        write(dir.to_string_lossy().as_ref(), &m);
        let r = read(dir.to_string_lossy().as_ref()).unwrap();
        assert_eq!(r.species, "종");
        assert_eq!(r.lambdas_sha256, "abc123");
        assert_eq!(r.replicate_lambdas, vec!["h0".to_string(), "h1".to_string()]);
        assert_eq!(r.folder_replicates, vec![0, 1]);
        assert_eq!(r.files.len(), 2);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn 루트기록이_폴더사본에_복사된다() {
        let dir = std::env::temp_dir().join("maxent_manifest_test3");
        std::fs::create_dir_all(dir.join("하위/폴더")).ok();
        std::fs::write(dir.join("종.lambdas"), b"lam").ok();
        std::fs::write(dir.join("하위/폴더/종_0.asc"), b"asc").ok();
        record_model(dir.to_string_lossy().as_ref(), "종", "레이어", "asc", 1);
        record_projection(dir.to_string_lossy().as_ref(), "종", "하위/폴더", &[0]);
        let root = read(dir.to_string_lossy().as_ref()).unwrap();
        let fold = read(dir.join("하위/폴더").to_string_lossy().as_ref()).unwrap();
        assert!(!root.lambdas_sha256.is_empty());
        assert_eq!(fold.lambdas_sha256, root.lambdas_sha256);
        assert_eq!(fold.layers, root.layers);
        assert_eq!(fold.trained_at, root.trained_at);
        assert_eq!(fold.folder_replicates, vec![0]);
        assert_eq!(fold.files.len(), 1);
        // 사본의 모델 해시가 루트와 다르면 check가 그 폴더를 어긴 것으로 본다.
        let mut bad = fold.clone();
        bad.lambdas_sha256 = "다름".into();
        write(dir.join("하위/폴더").to_string_lossy().as_ref(), &bad);
        let sel = vec!["하위/폴더".to_string()];
        assert!(check(dir.to_string_lossy().as_ref(), "종", &sel).is_some());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn 해시_파일이_바꾸면_다르다() {
        let dir = std::env::temp_dir().join("maxent_manifest_test2");
        std::fs::create_dir_all(&dir).ok();
        let f = dir.join("x.asc");
        std::fs::write(&f, b"a").ok();
        let h1 = sha256_file(&f).unwrap();
        std::fs::write(&f, b"b").ok();
        let h2 = sha256_file(&f).unwrap();
        assert_ne!(h1, h2);
        std::fs::remove_dir_all(&dir).ok();
    }
}