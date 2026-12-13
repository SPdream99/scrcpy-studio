param(
  [Parameter(Mandatory = $true)][string]$Exe,
  [string]$Arguments = ""
)
# Launch a GUI app without activating it, so the user's keyboard/mouse focus is never stolen.
Add-Type @"
using System;
using System.Text;
using System.Runtime.InteropServices;

public class BgLaunch {
  [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
  public struct STARTUPINFO {
    public int cb;
    public string lpReserved;
    public string lpDesktop;
    public string lpTitle;
    public int dwX, dwY, dwXSize, dwYSize, dwXCountChars, dwYCountChars, dwFillAttribute, dwFlags;
    public short wShowWindow;
    public short cbReserved2;
    public IntPtr lpReserved2;
    public IntPtr hStdInput, hStdOutput, hStdError;
  }
  [StructLayout(LayoutKind.Sequential)]
  public struct PROCESS_INFORMATION {
    public IntPtr hProcess, hThread;
    public int dwProcessId, dwThreadId;
  }
  [DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
  public static extern bool CreateProcessW(
    string lpApplicationName, StringBuilder lpCommandLine, IntPtr lpProcessAttributes, IntPtr lpThreadAttributes,
    bool bInheritHandles, uint dwCreationFlags, IntPtr lpEnvironment, string lpCurrentDirectory,
    ref STARTUPINFO lpStartupInfo, out PROCESS_INFORMATION lpProcessInformation);
  [DllImport("kernel32.dll")] public static extern bool CloseHandle(IntPtr h);
}
"@
$si = New-Object BgLaunch+STARTUPINFO
$si.cb = [System.Runtime.InteropServices.Marshal]::SizeOf($si)
$si.dwFlags = 0x00000001      # STARTF_USESHOWWINDOW
$si.wShowWindow = 4           # SW_SHOWNOACTIVATE: show, do not activate
$pi = New-Object BgLaunch+PROCESS_INFORMATION
$cmd = New-Object System.Text.StringBuilder ('"' + $Exe + '" ' + $Arguments)
$cwd = Split-Path -Parent $Exe
$ok = [BgLaunch]::CreateProcessW($Exe, $cmd, [IntPtr]::Zero, [IntPtr]::Zero, $false, 0, [IntPtr]::Zero, $cwd, [ref]$si, [ref]$pi)
if (-not $ok) {
  $err = [System.Runtime.InteropServices.Marshal]::GetLastWin32Error()
  Write-Output "LAUNCH_FAILED $err"
  exit 1
}
[void][BgLaunch]::CloseHandle($pi.hProcess)
[void][BgLaunch]::CloseHandle($pi.hThread)
Write-Output "pid=$($pi.dwProcessId)"
