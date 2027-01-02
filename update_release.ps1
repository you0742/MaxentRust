# v1.0.3 태그를 현재 커밋으로 옮기고, 릴리즈 본문과 에셋을 갱신한다.
$Repo = "you0742/MaxentRust"
$Tag = "v1.0.3"
$Root = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $Root

git tag -f $Tag 2>$null
git push -f origin $Tag 2>$null

$cred = ("protocol=https`nhost=github.com`n" | git credential fill) -join "`n"
$user = (($cred -split "`n") | Where-Object { $_ -like "username=*" }) -replace "^username=", ""
$pass = (($cred -split "`n") | Where-Object { $_ -like "password=*" }) -replace "^password=", ""
$head = @{ Authorization = "Basic " + [Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes("${user}:${pass}")) }

$body = @"
MaxentRust 1.0.3: Java MaxEnt 3.4.4를 Windows 네이티브 Rust로 포팅한 릴리즈.

추가: 정합성 매니페스트(출력 루트 maxent_manifest.json, 학습 모델 해시와 폴더별 투영 기록, 재실행 시 재투영 질문), 빌드 번호(Build:yyMMddHHmm).
상세: CHANGELOG.md
"@

# 실행 중인 GUI가 exe를 잠그므로 업로드 전에 끝낸다.
Stop-Process -Name maxentrust-gui -Force -ErrorAction SilentlyContinue

$rel = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/tags/$Tag" -Headers $head
$json = @{ body = $body } | ConvertTo-Json
Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/$($rel.id)" -Method Patch -Headers $head -ContentType "application/json; charset=utf-8" -Body ([Text.Encoding]::UTF8.GetBytes($json)) | Out-Null

foreach ($a in $rel.assets) {
    Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/assets/$($a.id)" -Method Delete -Headers $head | Out-Null
}
foreach ($f in @("maxentrust-cli.exe", "maxentrust-gui.exe")) {
    Invoke-RestMethod -Uri "https://uploads.github.com/repos/$Repo/releases/$($rel.id)/assets?name=$f" -Method Post -Headers $head -ContentType "application/octet-stream" -InFile "target/release/$f" | Out-Null
}
Write-Host "릴리즈 $Tag 갱신 완료"