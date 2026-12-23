$ErrorActionPreference = 'Stop'
# Native Windows: install official Z3 and set QORA_Z3 or put z3.exe on PATH.
function Invoke-Checked {
    param([string]$Executable, [string[]]$Arguments)
    & $Executable @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Executable failed with exit code $LASTEXITCODE" }
}
Invoke-Checked cargo @('test', '--workspace', '--locked')
Invoke-Checked cargo @('fmt', '--all', '--', '--check')
Invoke-Checked cargo @('clippy', '--workspace', '--all-targets', '--all-features', '--locked', '--', '-D', 'warnings')
Invoke-Checked cargo @('build', '-p', 'qora-cli', '--locked')
$targetDirectory = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
$qoraExecutable = Join-Path $targetDirectory 'debug/qora.exe'
Invoke-Checked $qoraExecutable @('fmt', 'examples/correctness/application-properties.qora', '--check')
foreach ($fixture in Get-ChildItem 'crates/qora-compiler/tests/fixtures/verification/*.qora') {
    Invoke-Checked $qoraExecutable @('fmt', $fixture.FullName, '--check')
}
Invoke-Checked $qoraExecutable @('prove', 'examples/correctness/application-properties.qora', '--out', 'reports/correctness-proof.json')
Invoke-Checked $qoraExecutable @('test', '--property', 'examples/correctness/application-properties.qora', '--cases', '256', '--seed', '42', '--out', 'reports/correctness-property.json')
Invoke-Checked $qoraExecutable @('test', '--fuzz', 'examples/correctness/application-properties.qora', '--cases', '1024', '--seed', '42', '--out', 'reports/correctness-fuzz.json')
& $qoraExecutable prove crates/qora-compiler/tests/fixtures/verification/negative.qora --out reports/correctness-counterexamples.json
if ($LASTEXITCODE -eq 0) { throw 'Negative fixtures unexpectedly succeeded' }
