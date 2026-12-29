$ErrorActionPreference="Stop"
Push-Location $PSScriptRoot
$previousProfile=$env:LLVM_PROFILE_FILE
try {
cargo fmt --check
if ($LASTEXITCODE) { throw "Run cargo fmt" }
cargo clippy --release --locked --all-targets -- -D warnings
if ($LASTEXITCODE) { throw "Clippy failed" }
$bin="$(rustc --print sysroot)/lib/rustlib/$(rustc --print host-tuple)/bin"
$testExe=(cargo rustc --locked --profile release --tests --message-format=json -- -C instrument-coverage -C strip=none | ForEach-Object {$_ | ConvertFrom-Json} | Where-Object {$_.executable -and $_.profile.test} | Select-Object -Last 1).executable
if (!$testExe) {throw "Cannot build coverage tests"}
$env:LLVM_PROFILE_FILE="$PWD/target/neo-$PID.profraw"
& $testExe | Out-Host
if ($LASTEXITCODE) {throw "Tests failed"}
& "$bin/llvm-profdata.exe" merge -sparse $env:LLVM_PROFILE_FILE -o target/neo.profdata
if ($LASTEXITCODE) {throw "Coverage merge failed"}
$files = Get-ChildItem src -Recurse -Filter *.rs | Where-Object { $_.Name -notlike "*_tests.rs" } | Select-Object -ExpandProperty FullName
& "$bin/llvm-cov.exe" report $testExe "-instr-profile=target/neo.profdata" $files
& "$bin/llvm-cov.exe" show $testExe "-instr-profile=target/neo.profdata" -format=html -output-dir=target/coverage $files
if ($LASTEXITCODE) {throw "Coverage report failed"}
$report = & "$bin/llvm-cov.exe" export $testExe "-instr-profile=target/neo.profdata" -summary-only $files | ConvertFrom-Json
if ($LASTEXITCODE) {throw "Coverage export failed"}
$data=$report.data[0]
foreach ($file in $data.files) {
    if (($file.filename -match '[\\/](brush|chapters|chart|clock|covers|darlings|darlings_page|editor|export|epub|footnote|goals|document|history|import|jotter|library|manuscript|markup|menu|neo|notes|notes_page|notes_view|options|outline|own|pictures|aside|carry|passage|progress|recovery|removal|session|setup|restore|sidecar|snapshots|stickies|stickies_page|sprint|styles|versions|theme|today|word|zip)\.rs$') -and $file.summary.lines.percent -lt 95) { throw "Line coverage below 95% in $($file.filename)" }
}
if ($data.totals.lines.percent -lt 85) {throw "Overall line coverage below 85%"}
Write-Host "Passed. Open target/coverage/index.html for details."
} finally {
    $env:LLVM_PROFILE_FILE=$previousProfile
    Pop-Location
}
