// The hands and the stand-in game of game-test.mjs: one plain window with the
// game's title, one "other program", real key presses, and what Windows says
// about windows, focus and held keys. Reads one command a line, answers one.
// Compiled by Windows' own C# 5 compiler (game-test.mjs), so no newer syntax.
using System;
using System.Collections.Generic;
using System.Drawing;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using System.Windows.Forms;

public class Win : Form {
  public readonly List<string> Got = new List<string>();
  public string Item;
  public Win (string title, Color color, Rectangle at) {
    Text = title; BackColor = color; KeyPreview = true;
    StartPosition = FormStartPosition.Manual; Bounds = at; ShowInTaskbar = true;
  }
  protected override bool ProcessCmdKey (ref Message m, Keys k) {
    Got.Add(k.ToString().Replace(", ", "+"));
    // What Path of Exile does with an item under the mouse.
    if (Item != null && (k & Keys.KeyCode) == Keys.C && (k & Keys.Control) != 0) {
      try { Clipboard.SetDataObject(Item, true, 5, 20); } catch (Exception) { Got.Add("clipboard busy"); }
    }
    return true;
  }
}

public static class Desk {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
  [StructLayout(LayoutKind.Sequential)] struct KEYBDINPUT { public ushort vk, scan; public uint flags, time; public IntPtr extra; }
  [StructLayout(LayoutKind.Explicit, Size = 40)] struct INPUT { [FieldOffset(0)] public uint type; [FieldOffset(8)] public KEYBDINPUT ki; }
  delegate bool EnumProc (IntPtr h, IntPtr l);
  [DllImport("user32.dll")] static extern bool SetProcessDpiAwarenessContext (IntPtr v);
  [DllImport("user32.dll", SetLastError = true)] static extern uint SendInput (uint n, INPUT[] i, int size);
  [DllImport("user32.dll")] static extern uint MapVirtualKey (uint vk, uint type);
  [DllImport("user32.dll")] static extern short GetAsyncKeyState (int vk);
  [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow ();
  [DllImport("user32.dll")] static extern bool SetForegroundWindow (IntPtr h);
  [DllImport("user32.dll")] static extern bool BringWindowToTop (IntPtr h);
  [DllImport("user32.dll")] static extern bool ShowWindow (IntPtr h, int cmd);
  [DllImport("user32.dll")] static extern bool IsWindow (IntPtr h);
  [DllImport("user32.dll")] static extern bool IsWindowVisible (IntPtr h);
  [DllImport("user32.dll")] static extern bool AttachThreadInput (uint a, uint b, bool on);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId (IntPtr h, out uint pid);
  [DllImport("kernel32.dll")] static extern uint GetCurrentThreadId ();
  [DllImport("user32.dll")] static extern bool GetWindowRect (IntPtr h, out RECT r);
  [DllImport("user32.dll")] static extern bool GetClientRect (IntPtr h, out RECT r);
  [DllImport("user32.dll")] static extern bool ClientToScreen (IntPtr h, ref POINT p);
  [DllImport("user32.dll", EntryPoint = "GetWindowLongPtrW")] static extern IntPtr GetWindowLongPtr (IntPtr h, int i);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText (IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] static extern bool EnumWindows (EnumProc f, IntPtr l);

  // DIAG
  [StructLayout(LayoutKind.Sequential)] struct GUI { public int size; public uint flags; public IntPtr active, focus, capture, menu, move, caret; public RECT r; }
  [DllImport("user32.dll")] static extern bool GetGUIThreadInfo (uint t, ref GUI g);
  [DllImport("user32.dll")] static extern bool IsHungAppWindow (IntPtr h);
  static string Name (IntPtr h) { return h == IntPtr.Zero ? "none" : h.ToInt64().ToString("x") + "/" + PidOf(h) + "/" + TitleOfSafe(h); }
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int InternalGetWindowText (IntPtr h, StringBuilder s, int n);
  static string TitleOfSafe (IntPtr h) { if (!Ours(h)) return "not ours"; var s = new StringBuilder(64); InternalGetWindowText(h, s, 64); return s.ToString(); }
  static long Now () { return (long)(DateTime.UtcNow - new DateTime(1970, 1, 1)).TotalMilliseconds; }
  static void Watch () {
    string last = "";
    while (true) {
      IntPtr f = GetForegroundWindow(); string now = "front=" + Name(f) + " hung=" + IsHungAppWindow(f);
      if (appPid != 0) EnumWindows(delegate (IntPtr h, IntPtr l) {
        if (PidOf(h) != appPid || (GetWindowLongPtr(h, -20).ToInt64() & 8) == 0 || TitleOfSafe(h) != "Woke PoE Trade") return true;
        uint pid; var g = new GUI(); g.size = Marshal.SizeOf(typeof(GUI)); GetGUIThreadInfo(GetWindowThreadProcessId(h, out pid), ref g);
        now += " | overlay " + h.ToInt64().ToString("x") + " vis=" + IsWindowVisible(h) + " active=" + Name(g.active) + " focus=" + Name(g.focus); return true;
      }, IntPtr.Zero);
      if (now != last) { Console.Error.WriteLine("@" + Now() + " WIN " + now); last = now; }
      Thread.Sleep(2);
    }
  }
  static readonly Dictionary<string, Win> wins = new Dictionary<string, Win>();
  static Form pump;
  static IntPtr frontBefore;
  static IDataObject clipBefore;
  static bool clipKept;
  // Keys go out only while one of these is in front: our own windows, or the app's.
  static uint appPid;

  static uint PidOf (IntPtr h) { uint p; GetWindowThreadProcessId(h, out p); return p; }
  static bool Ours (IntPtr h) { uint p = PidOf(h); return p == (uint)System.Diagnostics.Process.GetCurrentProcess().Id || (appPid != 0 && p == appPid); }
  static string TitleOf (IntPtr h) { var s = new StringBuilder(256); GetWindowText(h, s, 256); return s.ToString(); }
  static string Q (string s) { return "\"" + s.Replace("\\", "\\\\").Replace("\"", "\\\"").Replace("\r", "").Replace("\n", "\\n") + "\""; }
  static string R (int x, int y, int w, int h) { return "{\"x\":" + x + ",\"y\":" + y + ",\"width\":" + w + ",\"height\":" + h + "}"; }

  static readonly Dictionary<string, int> VK = new Dictionary<string, int> {
    { "Ctrl", 0x11 }, { "Shift", 0x10 }, { "Alt", 0x12 }, { "Space", 0x20 }, { "Escape", 0x1B }
  };
  static int Vk (string name) { int v; return VK.TryGetValue(name, out v) ? v : (int)name[0]; }
  static void Send (int vk, bool up) {
    var i = new INPUT[1]; i[0].type = 1; i[0].ki.vk = (ushort)vk; i[0].ki.scan = (ushort)MapVirtualKey((uint)vk, 0); i[0].ki.flags = up ? 2u : 0u;
    if (SendInput(1, i, Marshal.SizeOf(typeof(INPUT))) != 1) throw new Exception("Windows refused the key (" + Marshal.GetLastWin32Error() + ")");
  }
  static readonly int[] Held = { 0x10, 0x11, 0x12, 0x5B, 0x5C, 0x20, (int)'D', (int)'C' };

  static void Front (IntPtr h) {
    uint pid; uint other = GetWindowThreadProcessId(GetForegroundWindow(), out pid), me = GetCurrentThreadId();
    bool joined = other != 0 && other != me && AttachThreadInput(me, other, true);
    try { BringWindowToTop(h); SetForegroundWindow(h); } finally { if (joined) AttachThreadInput(me, other, false); }
  }

  static string Run (string line) {
    string[] a = line.Split('\t');
    switch (a[0]) {
      // The clipboard is shared even with a hidden desktop: touched only when asked.
      case "keepClipboard": {
        IDataObject now = Clipboard.GetDataObject(); clipBefore = Copy(now);
        if (clipBefore == null && now != null && now.GetFormats().Length > 0) throw new Exception("the clipboard holds something this test can't put back: copy some text first");
        clipKept = true; return "true";
      }
      case "app": appPid = uint.Parse(a[1]); return "true";
      case "open": {
        var w = new Win(a[2], a[1] == "game" ? Color.FromArgb(30, 30, 34) : Color.FromArgb(60, 60, 90), new Rectangle(int.Parse(a[3]), int.Parse(a[4]), int.Parse(a[5]), int.Parse(a[6])));
        wins[a[1]] = w; w.Show(); Front(w.Handle); return "true";
      }
      case "item": wins[a[1]].Item = File.ReadAllText(a[2]).Replace("\r\n", "\n").Replace("\n", "\r\n"); return "true";
      case "move": wins[a[1]].Bounds = new Rectangle(int.Parse(a[2]), int.Parse(a[3]), int.Parse(a[4]), int.Parse(a[5])); return "true";
      case "min": ShowWindow(wins[a[1]].Handle, 6); return "true";
      case "restore": ShowWindow(wins[a[1]].Handle, 9); Front(wins[a[1]].Handle); return "true";
      case "front": Front(wins[a[1]].Handle); return "true";
      case "close": wins[a[1]].Close(); wins.Remove(a[1]); return "true";
      case "got": { var w = wins[a[1]]; var s = new List<string>(); foreach (var g in w.Got) s.Add(Q(g)); w.Got.Clear(); return "[" + string.Join(",", s.ToArray()) + "]"; }
      case "picture": { // the game's client area, in screen pixels
        IntPtr h = wins[a[1]].Handle; RECT c; GetClientRect(h, out c); var p = new POINT(); ClientToScreen(h, ref p); return R(p.X, p.Y, c.R, c.B);
      }
      case "windows": { // every visible window of a process
        uint pid = uint.Parse(a[1]); var s = new List<string>();
        EnumWindows(delegate (IntPtr h, IntPtr l) {
          if (PidOf(h) != pid || !IsWindowVisible(h)) return true;
          RECT r; GetWindowRect(h, out r); long ex = GetWindowLongPtr(h, -20).ToInt64();
          s.Add("{\"title\":" + Q(TitleOf(h)) + ",\"topmost\":" + ((ex & 8) != 0 ? "true" : "false") + ",\"clickThrough\":" + ((ex & 0x20) != 0 ? "true" : "false") + ",\"rect\":" + R(r.L, r.T, r.R - r.L, r.B - r.T) + "}");
          return true;
        }, IntPtr.Zero);
        return "[" + string.Join(",", s.ToArray()) + "]";
      }
      case "inFront": {
        IntPtr h = GetForegroundWindow(); string who = "someone else";
        foreach (var w in wins) if (w.Value.Handle == h) who = w.Key;
        if (appPid != 0 && PidOf(h) == appPid) who = "app";
        return Q(who);
      }
      case "held": { var s = new List<string>(); foreach (int k in Held) if ((GetAsyncKeyState(k) & 0x8000) != 0) s.Add(k.ToString()); return "[" + string.Join(",", s.ToArray()) + "]"; }
      case "screen": { var b = Screen.PrimaryScreen.WorkingArea; return R(b.X, b.Y, b.Width, b.Height); }
      default: throw new Exception("unknown command " + a[0]);
    }
  }

  // Off the window thread, so the windows get the keys while they are held.
  static string Press (string combo) {
    string[] keys = combo.Split('+');
    foreach (int k in Held) if ((GetAsyncKeyState(k) & 0x8000) != 0) throw new Exception("someone is holding a key");
    int down = 0;
    try { foreach (string k in keys) {
      IntPtr front = GetForegroundWindow();
      if (!Ours(front)) throw new Exception("not our window in front: " + TitleOf(front));
      Send(Vk(k), false); down++; Thread.Sleep(15);
    } Thread.Sleep(30); }
    finally { while (down > 0) { Send(Vk(keys[--down]), true); Thread.Sleep(10); } }
    return "true";
  }

  [STAThread]
  public static void Main () {
    SetProcessDpiAwarenessContext(new IntPtr(-4));
    Console.OutputEncoding = new UTF8Encoding(false);
    // Ctrl+C ends the test, which then closes our input: tidy up first.
    Console.CancelKeyPress += delegate (object o, ConsoleCancelEventArgs e) { e.Cancel = true; };
    frontBefore = GetForegroundWindow();
    var watch = new Thread(Watch); watch.IsBackground = true; watch.Start();
    pump = new Form(); IntPtr force = pump.Handle; // never shown
    var reader = new Thread(delegate () {
      string line;
      while ((line = Console.In.ReadLine()) != null) {
        if (line == "quit") break;
        string answer;
        try {
          if (line.StartsWith("press\t")) answer = Press(line.Substring(6));
          else answer = (string)pump.Invoke((Func<string>)delegate { return Run(line); });
          answer = "{\"ok\":" + answer + "}";
        } catch (Exception e) { answer = "{\"error\":" + Q((e.InnerException ?? e).Message) + "}"; }
        Console.Out.WriteLine(answer); Console.Out.Flush();
      }
      // Also when the test died: windows closed, clipboard and focus as before.
      pump.Invoke((Action)delegate {
        foreach (var w in new List<Win>(wins.Values)) w.Close();
        if (clipKept) try { if (clipBefore != null) Clipboard.SetDataObject(clipBefore, true, 5, 50); else Clipboard.Clear(); } catch (Exception e) { Console.Error.WriteLine("The clipboard wasn't put back: " + e.Message); }
        if (IsWindow(frontBefore)) Front(frontBefore);
        Application.Exit();
      });
    });
    reader.IsBackground = true; reader.Start();
    Application.Run();
  }

  // Text, files and pictures: what a clipboard mostly holds.
  static IDataObject Copy (IDataObject from) {
    var to = new DataObject(); bool any = false;
    foreach (string f in new[] { DataFormats.UnicodeText, DataFormats.Html, DataFormats.Rtf, DataFormats.FileDrop, DataFormats.Bitmap }) {
      object v = from == null ? null : from.GetData(f);
      if (v != null) { to.SetData(f, v); any = true; }
    }
    return any ? to : null;
  }
}
