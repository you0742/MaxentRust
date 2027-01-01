//! 자바 density.Utils의 정적 로그(echoln/echo/reportMemory/reportDoing)에 대응한다.
//! 자바는 logOut(PrintStream)에 줄을 찍고, 1초 간격으로 "Time since start"를 추가한다.
//! 러스트는 실행 중 줄을 전역 버퍼에 모으고, 출력 쓰기 단계에서 maxent.log로 내보낸다.
//! 시간·메모리 의존 줄(시작 후 경과, JVM 힙)은 자바와 값이 다를 수 있어 형식만 맞춘다.

use std::sync::Mutex;
use std::time::Instant;

struct LogState {
    lines: Vec<String>,
    /// 아직 개행으로 끝나지 않은 줄. echo가 이어서 붙이고 echoln이 마감한다.
    cur: String,
    start: Instant,
    last_report: Instant,
    last_mem: u64,
    enabled: bool,
}

static LOG: Mutex<Option<LogState>> = Mutex::new(None);

/// 로그를 켠다. 자바 Utils.openLog에 대응하며, 같은 실행에서 두 번 열리지 않는다.
pub fn begin() {
    let mut g = LOG.lock().unwrap();
    if g.is_none() {
        let now = Instant::now();
        *g = Some(LogState { lines: vec![], cur: String::new(), start: now, last_report: now, last_mem: 0, enabled: true });
    }
}

/// 로그를 끈다. 자바 Utils.closeLog에 대응한다.
#[allow(dead_code)]
fn end() {
    let mut g = LOG.lock().unwrap();
    *g = None;
}

/// 한 줄을 찍는다. 자바 Utils.echoln에 대응하며, 1초 간격이면 경과 초를 먼저 넣는다.
/// 열려 있는 줄이 있으면 그 줄에 이어 붙인 뒤 개행으로 마감한다.
pub fn echoln(s: &str) {
    let mut g = LOG.lock().unwrap();
    if let Some(st) = g.as_mut() {
        if !st.enabled { return; }
        let now = Instant::now();
        if now.duration_since(st.last_report).as_secs_f64() > 1.0 {
            // 자바는 (millis)/1000.0이라 소수 3자리다. 러스트도 밀리초로 자른다.
            let secs = now.duration_since(st.start).as_millis() as f64 / 1000.0;
            st.lines.push(format!("Time since start: {}", secs));
            st.last_report = now;
        }
        st.cur.push_str(s);
        st.lines.push(std::mem::take(&mut st.cur));
    }
}

/// 줄바꿈 없이 찍는다. 자바 Utils.echo에 대응한다. 열려 있는 줄에 이어 붙인다.
pub fn echo(s: &str) {
    let mut g = LOG.lock().unwrap();
    if let Some(st) = g.as_mut() {
        if !st.enabled { return; }
        st.cur.push_str(s);
    }
}

/// 마지막 줄의 개행을 끝낸다. 자바 Utils.echoln()의 빈 줄 찍기에 대응한다.
pub fn echoln_end() {
    echoln("");
}

/// 힙 사용량을 찍는다. 자바 Utils.reportMemory에 대응한다. JVM 힙 수치는 러스트에서
/// 재현할 수 없어 형식만 맞치고used/increment는 현재 사용량으로 채운다.
pub fn report_memory(s: &str) {
    let mut g = LOG.lock().unwrap();
    if let Some(st) = g.as_mut() {
        if !st.enabled { return; }
        // 자바는 totalMemory/freeMemory/maxMemory를 찍는다. 러스트는 가용 RAM을 써도
        // 자바 힙과 값이 다르므로 형식만 맞춘다(max는 자바와 같은 22869442560으로 두지 않고
        // 현재 프로세스 가용량으로 둔다).
        let used = crate::engine::avail_ram();
        let tot = used;
        let increment = tot.saturating_sub(st.last_mem);
        st.last_mem = tot;
        st.lines.push(format!("{}: max memory {}, total allocated {}, free 0, used {}, increment {}",
            s, 0u64, tot, tot, increment));
    }
}

/// 수행 중 메시지를 찍는다. 자바 Utils.reportDoing에 대응한다.
pub fn report_doing(s: &str) {
    echoln(s);
}

/// 경고 줄을 찍는다. 자바 Utils.warn에 대응하며 "Warning: " 접두부를 붙인다.
pub fn warn(s: &str) {
    echoln(&format!("Warning: {}", s));
}

/// 로그 시작 이후 경과 초. 자바 Sequential.getTime의 시간 기준에 쓴다.
/// 자바는 실행 시작 시각을 기준으로 하지만 러스트는 로그 시작 시각을 쓴다.
/// 값은 벽시계라 자바와 다를 수 있어 형식만 맞춘다.
pub fn elapsed_secs() -> f64 {
    let g = LOG.lock().unwrap();
    g.as_ref().map(|st| st.start.elapsed().as_secs_f64()).unwrap_or(0.0)
}

/// 모은 줄을 dir/name에 CRLF로 쓴다. 자바는 PrintStream이 줄마다 플랫폼 개행을
/// 찍으므로 Windows에서는 CRLF다.
pub fn write_log(dir: &str, name: &str) {
    let g = LOG.lock().unwrap();
    if let Some(st) = g.as_ref() {
        let mut out = String::new();
        for l in &st.lines {
            out.push_str(l);
            out.push('\n');
        }
        // 마지막이 echo로 열린 줄이면 개행 없이 그대로 마지막 줄로 남긴다.
        if !st.cur.is_empty() {
            out.push_str(&st.cur);
            out.push('\n');
        }
        crate::textio::write_crlf(std::path::Path::new(dir).join(name), &out).ok();
    }
}

/// 로그를 비운다(테스트용).
#[cfg(test)]
pub fn reset() { end(); }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn echoln_줄_수집() {
        begin();
        echoln("가");
        echoln("나");
        {
            let g = LOG.lock().unwrap();
            let st = g.as_ref().unwrap();
            assert_eq!(st.lines, vec!["가".to_string(), "나".to_string()]);
        }
        end();
    }

    #[test]
    fn echo_이어붙임() {
        begin();
        echo("앞");
        echoln("뒤");
        {
            let g = LOG.lock().unwrap();
            let st = g.as_ref().unwrap();
            assert_eq!(st.lines, vec!["앞뒤".to_string()]);
        }
        end();
    }
}