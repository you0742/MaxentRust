//! 정합성 매니페스트: 출력 루트의 maxent_manifest.json.
//!
//! 자바 원본에는 없는 이식본 전용 기능이다. 학습이 끝날 때 모델 파트를 쓰고,
//! 투영 폴더 하나가 끝날 때마다 그 폴더의 기록을 추가한다. 다시 실행할 때
//! check가 현재 파일과 기록을 비교해 어긴 폴더 목록을 돌려주고, GUI가 그
//! 목록으로 재투영 여부를 묻는 dialog를 띄운다.
//!
//! 해시는 SHA-256 hex다. 모델 파트는 기준 람다스 파일과 반복 람다스 파일의
//! 해시를, 폴더 파트는 그 폴더에 쓰인 종 접두 .asc 파일들의 해시를 담는다.

use std::path::{Path, PathBuf};
use sha2::{Sha256, Digest};

/// 파일 하나를 읽어 SHA-256 hex 문자열을 돌려준다. 없으면 None.
pub fn sha256_file(path: &Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    let mut h = Sha256::new();
    h.update(&bytes);
    Some(h.finalize().iter().map(|b| format!("{:02x}", b)).collect())
}

/// 폴더 하나분의 투영 기록. folder는 출력 루트 기준 상대 경로(루트면 빈 문자열).
#[derive(Clone)]
pub struct FoldRecord {
    pub folder: String,
    pub replicates: Vec<usize>,
    pub files: Vec<(String, String)>,
    pub done_at: String,
}

/// 매니페스트 전체. JSON은 직접 조립하고 직접 읽는다(크레이트 추가 없이).
#[derive(Clone)]
pub struct Manifest {
    pub species: String,
    pub lambdas_sha256: String,
    pub replicates: usize,
    pub replicate_lambdas: Vec<String>,
    pub trained_at: String,
    pub layers: String,
    pub outputformat: String,
    pub projections: Vec<FoldRecord>,
}

/// 검증 결과. 모델이 바뀌었는지와 어긴 폴더 상대 경로 목록을 담는다.
#[derive(Clone)]
pub struct Mismatch {
    pub model_changed: bool,
    pub folders: Vec<String>,
}

impl Manifest {
    fn empty(species: &str) -> Manifest {
        Manifest {
            species: species.to_string(),
            lambdas_sha256: String::new(),
            replicates: 0,
            replicate_lambdas: vec![],
            trained_at: String::new(),
            layers: String::new(),
            outputformat: String::new(),
            projections: vec![],
        }
    }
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

/// 매니페스트 경로를 돌려준다.
pub fn manifest_path(out_dir: &str) -> PathBuf {
    Path::new(out_dir).join("maxent_manifest.json")
}

/// 매니페스트를 읽어 온다. 없거나 깨졌으면 None.
pub fn read(out_dir: &str) -> Option<Manifest> {
    let text = std::fs::read_to_string(manifest_path(out_dir)).ok()?;
    parse(&text)
}

/// 매니페스트를 쓴다. JSON은 줄 단위 파서가 읽을 수 있는 고정 형식이다.
pub fn write(out_dir: &str, m: &Manifest) {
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
    s.push_str("  \"projections\": [\n");
    for (i, f) in m.projections.iter().enumerate() {
        s.push_str("    {\n");
        s.push_str(&format!("      \"folder\": {},\n", esc(&f.folder)));
        let reps: Vec<String> = f.replicates.iter().map(|x| x.to_string()).collect();
        s.push_str(&format!("      \"replicates\": [{}],\n", reps.join(", ")));
        s.push_str(&format!("      \"done_at\": {},\n", esc(&f.done_at)));
        s.push_str("      \"files\": [\n");
        for (j, (n, h)) in f.files.iter().enumerate() {
            s.push_str(&format!("        [{}, {}]{}\n", esc(n), esc(h),
                if j + 1 < f.files.len() { "," } else { "" }));
        }
        s.push_str("      ]\n");
        s.push_str(&format!("    }}{}\n", if i + 1 < m.projections.len() { "," } else { "" }));
    }
    s.push_str("  ]\n}\n");
    std::fs::write(manifest_path(out_dir), s).ok();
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

/// "replicates": [0, 1] 형식의 숫자 배열을 꺼낸다.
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
    let mut m = Manifest::empty("");
    let mut in_proj = false;
    let mut cur: Option<FoldRecord> = None;
    let mut in_files = false;
    for line in t.lines() {
        let l = line.trim();
        if !in_proj {
            if l.starts_with("\"projections\"") { in_proj = true; continue; }
            if let Some(v) = str_field(l, "species") { m.species = v; }
            if let Some(v) = str_field(l, "lambdas_sha256") { m.lambdas_sha256 = v; }
            if let Some(v) = num_field(l, "replicates") { m.replicates = v; }
            if let Some(v) = str_array(l, "replicate_lambdas") { m.replicate_lambdas = v; }
            if let Some(v) = str_field(l, "trained_at") { m.trained_at = v; }
            if let Some(v) = str_field(l, "layers") { m.layers = v; }
            if let Some(v) = str_field(l, "outputformat") { m.outputformat = v; }
            continue;
        }
        // projections 배열 안이다.
        if l.starts_with('{') {
            cur = Some(FoldRecord { folder: String::new(), replicates: vec![], files: vec![], done_at: String::new() });
            in_files = false;
            continue;
        }
        if l.starts_with('}') {
            if let Some(f) = cur.take() { m.projections.push(f); }
            continue;
        }
        let Some(f) = cur.as_mut() else { continue };
        if in_files {
            if let Some((n, h)) = pair(l) { f.files.push((n, h)); }
            if l.starts_with(']') { in_files = false; }
            continue;
        }
        if let Some(v) = str_field(l, "folder") { f.folder = v; }
        if let Some(v) = num_array(l, "replicates") { f.replicates = v; }
        if let Some(v) = str_field(l, "done_at") { f.done_at = v; }
        if l.starts_with("\"files\"") { in_files = true; }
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

/// 학습이 끝난 뒤 모델 파트를 기록한다. 기존 매니페스트의 투영 파트는 보존한다.
pub fn record_model(out_dir: &str, species: &str, layers: &str, outputformat: &str, replicates: usize) {
    let mut m = read(out_dir).unwrap_or_else(|| Manifest::empty(species));
    m.species = species.to_string();
    m.lambdas_sha256 = sha256_file(&Path::new(out_dir).join(format!("{}.lambdas", species))).unwrap_or_default();
    m.replicates = replicates;
    m.replicate_lambdas = (0..replicates)
        .filter_map(|i| sha256_file(&Path::new(out_dir).join(format!("{}_{}.lambdas", species, i))))
        .collect();
    m.trained_at = now_local();
    m.layers = layers.to_string();
    m.outputformat = outputformat.to_string();
    write(out_dir, &m);
}

/// 투영 폴더 하나가 끝난 뒤 그 폴더의 기록을 추가하거나 갱신한다.
pub fn record_projection(out_dir: &str, species: &str, rel: &str, replicates: &[usize]) {
    let mut m = read(out_dir).unwrap_or_else(|| Manifest::empty(species));
    if m.species.is_empty() { m.species = species.to_string(); }
    let files = scan_asc(&sub_path(out_dir, rel), species);
    match m.projections.iter().position(|f| f.folder == rel) {
        Some(i) => {
            m.projections[i].replicates = replicates.to_vec();
            m.projections[i].files = files;
            m.projections[i].done_at = now_local();
        }
        None => m.projections.push(FoldRecord {
            folder: rel.to_string(),
            replicates: replicates.to_vec(),
            files,
            done_at: now_local(),
        }),
    }
    write(out_dir, &m);
}

/// 선택한 폴더들의 정합성을 검사한다. 매니페스트가 없으면 None(물을 것이 없다).
/// 모델 해시가 어기거나 폴더 기록이 없거나 파일 해시가 다르면 그 폴더를 돌려준다.
pub fn check(out_dir: &str, species: &str, selected: &[String]) -> Option<Mismatch> {
    let m = read(out_dir)?;
    let mut model_changed = m.species != species;
    if !model_changed {
        let cur = sha256_file(&Path::new(out_dir).join(format!("{}.lambdas", species))).unwrap_or_default();
        if cur != m.lambdas_sha256 { model_changed = true; }
    }
    if !model_changed && m.replicate_lambdas.len() != m.replicates { model_changed = true; }
    if !model_changed {
        for (i, h) in m.replicate_lambdas.iter().enumerate() {
            let cur = sha256_file(&Path::new(out_dir).join(format!("{}_{}.lambdas", species, i))).unwrap_or_default();
            if &cur != h { model_changed = true; break; }
        }
    }
    let mut folders = vec![];
    for rel in selected {
        let Some(rec) = m.projections.iter().find(|f| &f.folder == rel) else {
            folders.push(rel.clone());
            continue;
        };
        let cur = scan_asc(&sub_path(out_dir, rel), species);
        let same = rec.files.len() == cur.len()
            && rec.files.iter().all(|(n, h)| cur.iter().any(|(n2, h2)| n == n2 && h == h2));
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
        let mut m = Manifest::empty("종");
        m.lambdas_sha256 = "abc123".into();
        m.replicates = 2;
        m.replicate_lambdas = vec!["h0".into(), "h1".into()];
        m.trained_at = now_local();
        m.layers = "레이어".into();
        m.outputformat = "asc".into();
        m.projections.push(FoldRecord {
            folder: "하위/폴더".into(),
            replicates: vec![0, 1],
            files: vec![("종_0.asc".into(), "h0".into()), ("종_폴더_avg.asc".into(), "havg".into())],
            done_at: now_local(),
        });
        write(dir.to_string_lossy().as_ref(), &m);
        let r = read(dir.to_string_lossy().as_ref()).unwrap();
        assert_eq!(r.species, "종");
        assert_eq!(r.lambdas_sha256, "abc123");
        assert_eq!(r.replicate_lambdas, vec!["h0".to_string(), "h1".to_string()]);
        assert_eq!(r.projections.len(), 1);
        assert_eq!(r.projections[0].folder, "하위/폴더");
        assert_eq!(r.projections[0].files.len(), 2);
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