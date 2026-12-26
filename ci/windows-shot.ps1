# Startet die installierte App und fotografiert den Bildschirm.
param([string]$Name, [string]$Tab, [string]$Settings = '{}', [switch]$Play)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @"
using System; using System.Runtime.InteropServices;
public static class Win {
  [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h,int x,int y,int w,int he,bool r);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
}
"@
$data = "$env:APPDATA\bigtimefm\bigtimefm\data"
New-Item -ItemType Directory -Force $data | Out-Null
[IO.File]::WriteAllText("$data\daten.json", $Settings)
$env:BTFM_TAB = $Tab
$p = Start-Process "$env:LOCALAPPDATA\Programs\BigTimeFM\bigtimefm.exe" -PassThru
Start-Sleep 9
$p.Refresh()
if ($p.HasExited) { throw "App beendet mit Code $($p.ExitCode)" }
$h = $p.MainWindowHandle
[Win]::MoveWindow($h, 0, 0, 1000, 720, $true) | Out-Null
[Win]::SetForegroundWindow($h) | Out-Null
if ($Play) { Start-Sleep 1; [System.Windows.Forms.SendKeys]::SendWait(' '); Start-Sleep 5 } else { Start-Sleep 2 }
$r = New-Object Win+RECT
[Win]::GetWindowRect($h, [ref]$r) | Out-Null
$bmp = New-Object System.Drawing.Bitmap ($r.R - $r.L), ($r.B - $r.T)
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.CopyFromScreen($r.L, $r.T, 0, 0, $bmp.Size)
New-Item -ItemType Directory -Force out\shots | Out-Null
$bmp.Save("$PWD\out\shots\$Name.png")
Stop-Process $p -Force
Start-Sleep 1
