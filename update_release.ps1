# v1.0.1 태그를 현재 커밋으로 옮기고, 릴리즈 본문과 에셋을 갱신한다.
$Repo = "you0742/MaxentRust"
$Tag = "v1.0.1"
$Root = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $Root

git tag -f $Tag 2>$null
git push -f origin $Tag 2>$null

$cred = ("protocol=https`nhost=github.com`n" | git credential fill) -join "`n"
$user = (($cred -split "`n") | Where-Object { $_ -like "username=*" }) -replace "^username=", ""
$pass = (($cred -split "`n") | Where-Object { $_ -like "password=*" }) -replace "^password=", ""
$head = @{ Authorization = "Basic " + [Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes("${user}:${pass}")) }

$body = @"
MaxentRust 1.0.1: Java MaxEnt 3.4.4를 Windows 네이티브 Rust로 포팅한 릴리즈.

추가: 투영만 실행(테마 행의 Projection only), 투영 폴더 선택 dialog와 출력 하위 폴더 미러, 하단 막대 박스 배치.
수정: 스윕 무한 반복, 색바 언더플로, log 테스트 교착, 투영만일 때 덮어쓰기 확인.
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