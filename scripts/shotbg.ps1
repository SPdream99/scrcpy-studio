param(
  [string]$ProcessName = "ScrcpyStudio",
  [string]$Title = "Scrcpy Studio",
  [string]$Out = (Join-Path $env:TEMP "scrcpy-studio-shot.png"),
  [int]$WaitMs = 2500
)
# Capture a window with PrintWindow only: no activation, no topmost juggling, no simulated input.
# Set -Title "" to pick the largest visible window of the process (e.g. a scrcpy session).
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System;using System.Text;using System.Runtime.InteropServices;
public class BgShot { public delegate bool Proc(IntPtr h, IntPtr l);
[DllImport("user32.dll")] public static extern bool EnumWindows(Proc cb, IntPtr l);
[DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
[DllImport("user32.dll")] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
[DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);
[StructLayout(LayoutKind.Sequential)] public struct RECT { public int L,T,R,B; }
[DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
[DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr v);
[DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
}
"@
try { [BgShot]::SetProcessDpiAwarenessContext([IntPtr](-4)) | Out-Null } catch {}
function Get-AppWindow([string]$name, [string]$title) {
  $procs = Get-Process -Name $name -ErrorAction SilentlyContinue
  if (-not $procs) { return $null }
  $ids = @($procs | ForEach-Object { $_.Id })
  $best = $null; $bestArea = 0
  $cb = [BgShot+Proc]{
    param($h,$l)
    $owner = 0
    [BgShot]::GetWindowThreadProcessId($h,[ref]$owner) | Out-Null
    if ($ids -contains $owner) {
      $sb = New-Object System.Text.StringBuilder 300
      [BgShot]::GetWindowText($h,$sb,300) | Out-Null
      $titleOk = ($title -eq "" -or $sb.ToString() -eq $title)
      if ($titleOk -and [BgShot]::IsWindowVisible($h)) {
        $r = New-Object BgShot+RECT
        [BgShot]::GetWindowRect($h,[ref]$r) | Out-Null
        $area = ($r.R-$r.L) * ($r.B-$r.T)
        if ($area -gt $script:bestArea) { $script:bestArea = $area; $script:best = $h }
      }
    }
    return $true
  }
  [BgShot]::EnumWindows($cb,[IntPtr]::Zero) | Out-Null
  return $script:best
}
Start-Sleep -Milliseconds $WaitMs
$h = Get-AppWindow $ProcessName $Title
if (-not $h) { Write-Output "NO_WINDOW"; exit 1 }
$r = New-Object BgShot+RECT
[BgShot]::GetWindowRect($h, [ref]$r) | Out-Null
$w = $r.R - $r.L; $hgt = $r.B - $r.T
if ($w -le 0 -or $hgt -le 0) { Write-Output "BAD_RECT"; exit 1 }
$bmp = New-Object System.Drawing.Bitmap $w, $hgt
$g = [System.Drawing.Graphics]::FromImage($bmp)
$dc = $g.GetHdc()
$ok = [BgShot]::PrintWindow($h, $dc, 2)
$g.ReleaseHdc($dc)
$bmp.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)
$g.Dispose(); $bmp.Dispose()
Write-Output "$Out $w x $hgt printwindow=$ok"
