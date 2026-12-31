# Installs the MSI and starts both programs on a Windows that has nothing
# else installed. Run inside a container of the bare Windows image:
# the checks that install on the CI runner cannot show a missing runtime
# library, because the runner has them all.
param([Parameter(Mandatory)][string]$Msi)

$ErrorActionPreference = "Stop"
function Expect($condition, $message) { if (-not $condition) { throw $message } }

# Without this the loader would wait on a dialog nobody can see.
Add-Type -Namespace Native -Name Kernel -MemberDefinition '[DllImport("kernel32.dll")] public static extern uint SetErrorMode(uint mode);'
[void][Native.Kernel]::SetErrorMode(0x8003)

# The test means nothing on a machine that already has the runtime.
Expect (-not (Test-Path "$env:WINDIR\System32\vcruntime140.dll")) "this Windows has the Visual C++ runtime, so it is not a clean machine"

$p = Start-Process msiexec -ArgumentList "/i `"$Msi`" /qn /norestart" -Wait -PassThru
Expect ($p.ExitCode -eq 0) "msiexec failed: $($p.ExitCode)"
$dir = "$env:LOCALAPPDATA\Programs\mosaico"

# Runs a program for up to ten seconds, as a package validation does.
# Returns its exit code and output, or no exit code if it kept running.
function Launch($name, $arguments) {
  $start = New-Object Diagnostics.ProcessStartInfo
  $start.FileName = "$dir\$name"
  $start.Arguments = $arguments
  $start.UseShellExecute = $false
  $start.RedirectStandardOutput = $true
  $process = [Diagnostics.Process]::Start($start)
  if (-not $process.WaitForExit(10000)) {
    $process.Kill()
    return @{ Code = $null; Output = "" }
  }
  @{ Code = $process.ExitCode; Output = $process.StandardOutput.ReadToEnd().Trim() }
}

# What Windows returns when a program's libraries cannot be loaded.
$cannotLoad = @(-1073741515, -1073741511, -1073741701)

$cli = Launch "mosaico.exe" "--version"
Expect ($cli.Code -eq 0) ("mosaico.exe --version exited with 0x{0:X8}" -f $cli.Code)
Expect ($cli.Output -like "mosaico *") "mosaico.exe --version printed: $($cli.Output)"

# The settings app draws a window, which takes libraries a desktop
# Windows has and the Server Core image does not. There it cannot load
# whatever it was built with, so it is only started where they exist;
# `cargo xtask imports` covers its runtime libraries everywhere.
$desktop = "opengl32.dll", "uiautomationcore.dll", "dwmapi.dll", "uxtheme.dll", "imm32.dll"
$absent = @($desktop | Where-Object { -not (Test-Path "$env:WINDIR\System32\$_") })
if ($absent.Count -gt 0) {
  Write-Host "mosaico.exe starts on a clean Windows: $($cli.Output)"
  Write-Host "mosaico-settings.exe was not started: this Windows has no $($absent -join ', ')"
  exit 0
}

# It has no reason to exit, but it must get as far as running.
$settings = Launch "mosaico-settings.exe" ""
Expect ($settings.Code -notin $cannotLoad) ("mosaico-settings.exe could not load: 0x{0:X8}" -f $settings.Code)

Write-Host "Both programs start on a clean Windows: $($cli.Output)"
