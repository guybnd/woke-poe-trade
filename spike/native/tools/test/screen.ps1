# Gives a GitHub machine a screen the parts can be played on: it starts with 1024x768, and they need 1280x800.
#   powershell -File tools/test/screen.ps1 [width] [height]
# Only for a machine nobody sits at: it changes the size of the screen until the machine ends.
param([int]$Width = 1920, [int]$Height = 1080)
$ErrorActionPreference = 'Stop'
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted') { Write-Output 'Only on a machine of GitHub''s own.'; exit 2 }
Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class Screen {
  [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
  public struct Mode {
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string Device;
    public short Spec, Driver, Size, Extra;
    public int Fields, X, Y, Turned, Fixed;
    public short Color, Duplex, YResolution, TrueType, Collate;
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string Form;
    public short LogPixels;
    public int Bits, Width, Height, Flags, Hertz, A, B, C, D, E, F, G, H;
  }
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern bool EnumDisplaySettingsW(string device, int n, ref Mode mode);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int ChangeDisplaySettingsW(ref Mode mode, int flags);
  static Mode New() { var m = new Mode(); m.Size = (short)Marshal.SizeOf(typeof(Mode)); return m; }
  public static string Now() { var m = New(); return EnumDisplaySettingsW(null, -1, ref m) ? m.Width + "x" + m.Height : "none"; }
  public static string All() { var all = new List<string>(); for (int n = 0; ; n++) { var m = New(); if (!EnumDisplaySettingsW(null, n, ref m)) break; var s = m.Width + "x" + m.Height; if (!all.Contains(s)) all.Add(s); } return string.Join(" ", all); }
  public static int Set(int width, int height) { var m = New(); if (!EnumDisplaySettingsW(null, -1, ref m)) return -100; m.Width = width; m.Height = height; m.Fields = 0x80000 | 0x100000; return ChangeDisplaySettingsW(ref m, 0); }
}
'@
Write-Output "The screen is $([Screen]::Now()). It can be: $([Screen]::All())"
$said = [Screen]::Set($Width, $Height)
Write-Output "Asked for ${Width}x${Height}: $said (0 is done). It is $([Screen]::Now()) now."
if ([Screen]::Now() -ne "${Width}x${Height}") { exit 1 }
