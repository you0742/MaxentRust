// Windows 실행 파일에 프로그램 아이콘을 심는다.
// 아이콘 자산은 ../../assets/icon.ico 를 쓴다.
fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() == "windows" {
        let icon = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/icon.ico");
        if icon.exists() {
            let mut res = winres::WindowsResource::new();
            res.set_icon(icon.to_str().unwrap());
            res.compile().expect("아이콘 리소스 컴파일 실패");
        }
    }
}