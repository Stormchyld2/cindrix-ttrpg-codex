# Checks on Windows that the built Codex starts, reports itself ready, closes properly, notices when it was ended by
# force, and says why when it cannot start.
param([Parameter(Mandatory)][string]$Exe)
$ErrorActionPreference = 'Stop'
$Exe = (Resolve-Path $Exe).Path
$data = Join-Path ([IO.Path]::GetTempPath()) "codex-lifecycle-$PID"
$env:CINDRIX_CODEX_DATA_DIR = $data
$env:CINDRIX_CODEX_NO_DIALOGS = '1'
$log = Join-Path $data 'logs/codex.log'

function Wait-For([string]$What, [scriptblock]$Test) {
  for ($i = 0; $i -lt 300; $i++) { if (& $Test) { Write-Host "  ok  $What"; return }; Start-Sleep -Milliseconds 100 }
  if (Test-Path $log) { Get-Content $log | Write-Host }
  throw "Waited 30 seconds for: $What"
}
function Get-Count([string]$Text) { if (Test-Path $log) { @(Select-String -Path $log -SimpleMatch $Text).Count } else { 0 } }
function Start-Codex([int]$Nth) {
  $p = Start-Process -FilePath $Exe -PassThru
  Wait-For "start $Nth reaches a working interface" { $p.Refresh(); if ($p.HasExited) { throw "Exited with $($p.ExitCode)" }; (Get-Count 'interface ready') -ge $Nth }
  Wait-For 'its window is open' { $p.Refresh(); $p.MainWindowHandle -ne 0 }
  $p
}

$p = Start-Codex 1
if (!$p.CloseMainWindow()) { throw 'The window did not accept a close request.' }
Wait-For 'closing the window ends the program' { $p.HasExited }
if ($p.ExitCode -ne 0) { throw "Exit code $($p.ExitCode) after a normal close." }
if ((Get-Count ' closed') -ne 1) { throw 'The log does not record the close.' }

$p = Start-Codex 2
if ((Get-Count 'last-end=Clean') -ne 1) { throw 'The second start should know the first closed properly.' }
Stop-Process -Id $p.Id -Force
Wait-For 'forced end' { $p.HasExited }

$p = Start-Codex 3
if ((Get-Count 'last-end=Unexpected') -ne 1) { throw 'The third start should know the second was ended by force.' }
Write-Host '  ok  an unexpected end is noticed at the next start'
$p.CloseMainWindow() | Out-Null
Wait-For 'closing again' { $p.HasExited }

# A data folder that cannot be used: a file is in the way.
$blocked = Join-Path ([IO.Path]::GetTempPath()) "codex-blocked-$PID"
Set-Content $blocked 'x'
$env:CINDRIX_CODEX_DATA_DIR = $blocked
$p = Start-Process -FilePath $Exe -PassThru
Wait-For 'a start that cannot work ends by itself' { $p.HasExited }
if ($p.ExitCode -ne 1) { throw "Expected exit code 1, got $($p.ExitCode)." }
Remove-Item $blocked
Remove-Item $data -Recurse -Force -ErrorAction SilentlyContinue
Write-Host 'PASSED'
