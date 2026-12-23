// Runs a program on a Windows desktop of its own, which nobody sees: its windows
// can't cover anything and keys can't reach it. For game-test.mjs --hidden.
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class Hidden {
  [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] struct STARTUPINFO {
    public int cb; public string reserved, desktop, title; public int x, y, w, h, cw, ch, fill, flags; public short show, r2; public IntPtr r3, i, o, e;
  }
  [StructLayout(LayoutKind.Sequential)] struct PI { public IntPtr p, t; public int pid, tid; }
  [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)] static extern IntPtr CreateDesktop (string n, IntPtr d, IntPtr m, int f, uint access, IntPtr s);
  [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)] static extern bool CreateProcess (string a, StringBuilder c, IntPtr p, IntPtr t, bool inherit, uint f, IntPtr env, string dir, ref STARTUPINFO s, out PI pi);
  [DllImport("kernel32.dll")] static extern uint WaitForSingleObject (IntPtr h, uint ms);
  [DllImport("kernel32.dll")] static extern bool GetExitCodeProcess (IntPtr h, out int code);
  [DllImport("kernel32.dll")] static extern IntPtr GetStdHandle (int n);
  public static int Main () {
    string cmd = Environment.GetEnvironmentVariable("WOKE_HIDDEN_RUN");
    if (CreateDesktop("woke-test", IntPtr.Zero, IntPtr.Zero, 0, 0x10000000, IntPtr.Zero) == IntPtr.Zero) { Console.Error.WriteLine("no desktop: " + Marshal.GetLastWin32Error()); return 9; }
    var s = new STARTUPINFO(); s.cb = Marshal.SizeOf(typeof(STARTUPINFO)); s.desktop = "woke-test"; s.flags = 0x100;
    s.i = GetStdHandle(-10); s.o = GetStdHandle(-11); s.e = GetStdHandle(-12);
    PI pi;
    if (!CreateProcess(null, new StringBuilder(cmd), IntPtr.Zero, IntPtr.Zero, true, 0, IntPtr.Zero, null, ref s, out pi)) { Console.Error.WriteLine("not started: " + Marshal.GetLastWin32Error()); return 9; }
    if (WaitForSingleObject(pi.p, 180000) != 0) { Console.Error.WriteLine("still running after 3 minutes"); return 9; } int code; GetExitCodeProcess(pi.p, out code); return code;
  }
}
