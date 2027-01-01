// Windows 실행 파일에 프로그램 아이콘을 심는다.
// 아이콘 자산은 ../../assets/icon.ico 를 쓴다.
// 빌드 번호: 컴파일 시각을 Build:yyMMddHHmm 형태로 심는다.
#[cfg(windows)]
#[repr(C)]
struct SYSTEMTIME {
    year: u16, month: u16, day_of_week: u16, day: u16,
    hour: u16, minute: u16, second: u16, milliseconds: u16,
}

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn GetLocalTime(t: *mut SYSTEMTIME) -> i32;
}

fn main() {
    // 빌드 번호는 이번 컴파일의 지역 시각이다.
    let build = {
        #[cfg(windows)]
        {
            let mut t = SYSTEMTIME { year: 0, month: 0, day_of_week: 0, day: 0, hour: 0, minute: 0, second: 0, milliseconds: 0 };
            unsafe { GetLocalTime(&mut t) };
            format!("{:02}{:02}{:02}{:02}{:02}{:02}", t.year % 100, t.month, t.day, t.hour, t.minute, t.second)
        }
        #[cfg(not(windows))]
        {
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs().to_string())
                .unwrap_or_else(|_| "0".into())
        }
    };
    println!("cargo:rustc-env=MAXENT_BUILD={}", build);
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() == "windows" {
        let icon = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/icon.ico");
        if icon.exists() {
            let mut res = winres::WindowsResource::new();
            res.set_icon(icon.to_str().unwrap());
            res.compile().expect("아이콘 리소스 컴파일 실패");
        }
    }
}