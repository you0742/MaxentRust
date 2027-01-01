# maxent-rust를 깃허브에 바로 올리는 스크립트.
# 사용법: 상단의 $Remote에 저장소 주소를 넣고 이 파일에서 실행한다.
# 첫 실행이면 저장소를 초기화하고(main 브랜치) 전체를 커밋한 뒤 푸시한다.
# 이후 실행이면 변경분만 커밋하고 푸시한다. 빌드 산출물 target/은 올리지 않는다.
param([string]$Message = "업데이트")

$Remote = "https://github.com/you0742/MaxentRust.git"

$Root = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $Root

if ($Remote -like "*사용자명*") {
    Write-Error "상단의 `$Remote에 깃허브 저장소 주소를 넣은 뒤 실행하세요."
    exit 1
}

if (-not (Test-Path ".git")) {
    git init -b main | Out-Null
    git remote add origin $Remote
}

# target/은 빌드 산출물이라 커밋하지 않는다.
if (-not (Test-Path ".gitignore")) {
    Set-Content -Path ".gitignore" -Value "target/" -Encoding UTF8
}

git add -A
if ((git status --porcelain | Measure-Object -Line).Lines -gt 0) {
    git commit -m $Message | Out-Null
}
# 원격에 커밋이 더 있으면 리베이스로 합친 뒤 푸시한다.
if (git rev-parse --verify --quiet origin/main) {
    git pull --rebase origin main | Out-Null
}
git push -u origin main