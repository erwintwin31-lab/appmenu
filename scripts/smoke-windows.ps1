# Starts the packed Windows app the way a user gets it and checks that it works:
#   1. the portable exe runs `--check`
#   2. the setup installs silently for the current user (no admin rights);
#      the installed app runs `--check` with the appmenu-cli.exe next to it
#   3. the installed app opens its window; a screenshot is saved to
#      <Out>\screenshot-windows.png
#   4. the uninstaller removes the folder again
# Usage: pwsh scripts/smoke-windows.ps1 [-Dist dist] [-Out dist]
param([string]$Dist = "dist", [string]$Out = "")
$ErrorActionPreference = "Stop"
if (-not $Out) { $Out = $Dist }
New-Item -ItemType Directory -Force -Path $Out | Out-Null
$Out = (Resolve-Path $Out).Path

# The app is a GUI program: run it with redirected output and wait for it.
function Invoke-Check([string]$exe) {
  $log = Join-Path $env:TEMP ("appmenu-check-" + [guid]::NewGuid() + ".txt")
  $p = Start-Process -FilePath $exe -ArgumentList "--check" -Wait -PassThru -NoNewWindow -RedirectStandardOutput $log
  $text = Get-Content -Raw $log
  Write-Host $text
  if ($p.ExitCode -ne 0) { throw "$exe --check failed with exit code $($p.ExitCode)" }
  return $text
}

$portable = Get-ChildItem (Join-Path $Dist "*_portable.exe") | Select-Object -First 1
$setup = Get-ChildItem (Join-Path $Dist "*-setup.exe") | Select-Object -First 1
if (-not $portable -or -not $setup) { throw "missing portable exe or setup in $Dist" }

Write-Host "== portable: $($portable.Name)"
Invoke-Check $portable.FullName | Out-Null

Write-Host "== setup: $($setup.Name)"
$dir = Join-Path $env:LOCALAPPDATA "Appmenu"
$p = Start-Process -FilePath $setup.FullName -ArgumentList "/S" -Wait -PassThru
if ($p.ExitCode -ne 0) { throw "setup failed with exit code $($p.ExitCode)" }
foreach ($f in "appmenu.exe", "appmenu-cli.exe", "uninstall.exe") {
  if (-not (Test-Path (Join-Path $dir $f))) { throw "setup did not install $f" }
}
$exe = Join-Path $dir "appmenu.exe"
Invoke-Check $exe | Out-Null

Write-Host "== window"
$app = Start-Process -FilePath $exe -PassThru
$deadline = (Get-Date).AddSeconds(60)
while ($app.MainWindowHandle -eq 0 -and -not $app.HasExited -and (Get-Date) -lt $deadline) {
  Start-Sleep -Milliseconds 500
  $app.Refresh()
}
if ($app.HasExited) { throw "Appmenu stopped with exit code $($app.ExitCode)" }
if ($app.MainWindowHandle -eq 0) { throw "no Appmenu window after 60 s" }
Start-Sleep -Seconds 6 # store data and the first animation
if ($app.HasExited) { throw "Appmenu stopped after opening (exit code $($app.ExitCode))" }
try {
  Add-Type -AssemblyName System.Windows.Forms, System.Drawing
  $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  $bmp = New-Object System.Drawing.Bitmap $b.Width, $b.Height
  [System.Drawing.Graphics]::FromImage($bmp).CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
  $bmp.Save((Join-Path $Out "screenshot-windows.png"), [System.Drawing.Imaging.ImageFormat]::Png)
} catch {
  Write-Warning "no screenshot: $_"
}
Stop-Process -Id $app.Id

Write-Host "== uninstall"
Start-Process -FilePath (Join-Path $dir "uninstall.exe") -ArgumentList "/S" -Wait | Out-Null
# The uninstaller copies itself to TEMP and returns at once; wait for it.
$deadline = (Get-Date).AddSeconds(60)
while ((Test-Path $dir) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 500 }
if (Test-Path $dir) { throw "uninstall left $dir behind" }
Write-Host "start test passed"
