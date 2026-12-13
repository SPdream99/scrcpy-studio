param([Parameter(ValueFromRemainingArguments = $true)][string[]]$CargoArgs)
$ErrorActionPreference = 'Continue'
$env:RUSTUP_TOOLCHAIN = 'stable-x86_64-pc-windows-gnu'

$msys = $env:MSYS2_ROOT
if (-not $msys) { $msys = 'C:\msys64' }
$ucrt = Join-Path $msys 'ucrt64\bin'
if (Test-Path $ucrt) {
    $env:PATH = "$ucrt;" + $env:PATH
} else {
    Write-Warning "MSYS2 UCRT64 not found at $ucrt. Set MSYS2_ROOT or install msys2 (pacman -S mingw-w64-ucrt-x86_64-gcc)."
}

Set-Location $PSScriptRoot
if ($CargoArgs.Count -eq 0) { $CargoArgs = @('build') }
& cargo @CargoArgs
exit $LASTEXITCODE
