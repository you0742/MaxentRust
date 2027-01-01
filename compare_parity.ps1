# 자바·Rust·C# 결과 대조
# 사용: pwsh compare_parity.ps1
# 각 프로그램의 출력 폴더에서 AUC와 계수를 읽어 비교한다.

param(
    [string]$JavaDir = "..\_jarout",
    [string]$RustDir = ".\_rustout",
    [string]$CSDir = "..\maxentnet\Result"
)

function Get-Auc($dir) {
    $f = Join-Path $dir "maxentResults.csv"
    if (-not (Test-Path $f)) { return $null }
    $line = Get-Content $f | Select-Object -Last 1
    return ($line -split ",")[1]
}

function Get-Lambdas($dir, $species) {
    $f = Join-Path $dir "$species.lambdas"
    if (-not (Test-Path $f)) { return $null }
    return Get-Content $f
}

$species = "Kaloula_borealis"
$j = Get-Auc $JavaDir
$r = Get-Auc $RustDir
$c = Get-Auc $CSDir
"자바 AUC: $j"
"러스트 AUC: $r"
"C# AUC: $c"