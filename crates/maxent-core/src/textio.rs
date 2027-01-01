//! 자바는 텍스트를 PrintWriter·PrintStream으로 쓰고 줄 끝을 플랫폼의
//! line.separator로 찍는다. Windows에서는 \r\n이므로 러스트도 텍스트를
//! 파일에 쓰기 직전에 \n을 \r\n으로 바꾼다. 이 모듈을 거치지 않은 쓰기는
//! 자바 출력과 바이트가 다르다. 자바 Date.toString()의 로컬 시각 형식도
//! 여기서 공유한다(.grd의 Created, HTML의 created).

use std::fs;
use std::path::Path;

/// 문자열의 모든 \n을 \r\n으로 바꾼다. 이미 \r\n인 곳의 \n은 건드리지 않는다.
pub fn crlf(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 16);
    let mut prev_cr = false;
    for c in s.chars() {
        if c == '\n' {
            if !prev_cr {
                out.push('\r');
            }
            out.push('\n');
        } else {
            out.push(c);
        }
        prev_cr = c == '\r';
    }
    out
}

/// 텍스트를 CRLF 줄 끝으로 파일에 쓴다.
pub fn write_crlf(path: impl AsRef<Path>, s: &str) -> std::io::Result<()> {
    fs::write(path, crlf(s))
}

#[repr(C)]
#[derive(Default)]
struct SYSTEMTIME {
    year: u16,
    month: u16,
    day_of_week: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    milliseconds: u16,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetLocalTime(lp: *mut SYSTEMTIME);
}

/// 자바 new Date().toString()과 같은 형식: 요일 월 일 시:분:초 지역 연도.
/// 지역 시각은 GetLocalTime으로 얻고, 지역 시각과 UTC의 차이로 시간대
/// 별칭을 고른다(자바는 자기 시간대 표의 짧은 별칭을 찍는다: 이 기계는
/// KST, UTC는 UTC, 그 외는 GMT로 둘 수 있다).
pub fn date_string() -> String {
    let mut st = SYSTEMTIME::default();
    unsafe { GetLocalTime(&mut st) };
    let utc = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0) as i64;
    let (y, m, d) = (st.year as i64, st.month as u32, st.day as u32);
    let days = days_from_civil(y, m, d);
    let local_epoch = days * 86400 + st.hour as i64 * 3600 + st.minute as i64 * 60 + st.second as i64;
    let off_h = ((local_epoch - utc) as f64 / 3600.0).round() as i64;
    let zone = match off_h {
        9 => "KST",
        0 => "UTC",
        _ => "GMT",
    };
    let eee = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"][st.day_of_week as usize % 7];
    let mmm = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"]
        [(st.month as usize).min(12) - 1];
    format!(
        "{} {} {:02} {:02}:{:02}:{:02} {} {}",
        eee, mmm, d, st.hour, st.minute, st.second, zone, y
    )
}

/// 연·월·일을 1970-01-01 기준 일수로 환산한다.
fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = y - if m <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (m as i64 + if m > 2 { -3 } else { 9 }) + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crlf_변환() {
        assert_eq!(crlf("a\nb\n"), "a\r\nb\r\n");
        assert_eq!(crlf("a\r\nb"), "a\r\nb");
        assert_eq!(crlf(""), "");
        assert_eq!(crlf("한글\n테스트"), "한글\r\n테스트");
    }
}
