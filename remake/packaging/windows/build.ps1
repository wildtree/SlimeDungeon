# exeを作り、Inno Setup 7 でインストーラーにする。
#   powershell -ExecutionPolicy Bypass -File packaging\windows\build.ps1 [-Iscc <ISCC.exeの場所>] [-NoBuild]
# 出力: dist\SlimeDungeon-<版>-windows-x64-setup.exe   (版は desktop\Cargo.toml の version)
param([string]$Iscc = "", [switch]$NoBuild)
$ErrorActionPreference = "Stop"
$root = (Resolve-Path "$PSScriptRoot\..\..").Path

$m = Select-String -Path "$root\desktop\Cargo.toml" -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1
if (-not $m) { throw "desktop\Cargo.toml に version がありません" }
$version = $m.Matches[0].Groups[1].Value
$triple = "x86_64-pc-windows-msvc"
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "$root\target" }
$exe = "$target\$triple\release\slime_dungeon.exe"

if (-not $NoBuild) {
    # .cargo\config.toml (Cランタイムを含める設定)が効くように、フォルダを移ってから作る
    Push-Location $root
    try {
        cargo build --release -p slime_dungeon --target $triple
        if ($LASTEXITCODE -ne 0) { throw "cargo build が失敗しました" }
    } finally { Pop-Location }
}
if (-not (Test-Path $exe)) { throw "$exe がありません" }

if (-not $Iscc) {
    $Iscc = @("$env:LOCALAPPDATA\Programs\Inno Setup 7\ISCC.exe", "$env:ProgramFiles\Inno Setup 7\ISCC.exe", "${env:ProgramFiles(x86)}\Inno Setup 7\ISCC.exe") |
        Where-Object { Test-Path $_ } | Select-Object -First 1
    if (-not $Iscc) { $Iscc = (Get-Command ISCC.exe -ErrorAction SilentlyContinue).Source }
    if (-not $Iscc) { throw "Inno Setup 7 の ISCC.exe が見つかりません。-Iscc で場所を指定してください" }
}
New-Item -ItemType Directory -Force "$root\dist" | Out-Null
& $Iscc /Qp "/DAppVersion=$version" "/DSourceExe=$exe" "$PSScriptRoot\slimedungeon.iss"
if ($LASTEXITCODE -ne 0) { throw "ISCC が失敗しました" }
Get-Item "$root\dist\SlimeDungeon-$version-windows-x64-setup.exe"
