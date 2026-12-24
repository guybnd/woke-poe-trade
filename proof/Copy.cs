using System; using System.Diagnostics; using System.Runtime.InteropServices; using System.Threading; using System.Windows.Forms;
// Copies an item after each line it is sent, at a random moment, and says when the copy was done.
// Answers Windows meanwhile, as a game does: whoever empties the clipboard waits for its owner's answer.
class Copy {
  [DllImport("user32.dll")] static extern bool OpenClipboard(IntPtr h);
  [DllImport("user32.dll")] static extern bool EmptyClipboard();
  [DllImport("user32.dll")] static extern bool CloseClipboard();
  [DllImport("user32.dll")] static extern IntPtr SetClipboardData(uint f, IntPtr m);
  static void Put(IntPtr h, string text) {
    while (!OpenClipboard(h)) Thread.Sleep(1);
    EmptyClipboard(); SetClipboardData(13, Marshal.StringToHGlobalUni(text)); CloseClipboard();
  }
  [STAThread] static void Main(string[] a) {
    var text = System.IO.File.ReadAllText(a[0]); var r = new Random(7);
    var here = new Control(); var h = here.Handle;
    var reader = new Thread(() => { while (Console.ReadLine() != null) {
      // Sleep ends on a tick of Windows, as the app's timer does: this is waited out exactly.
      var w = Stopwatch.StartNew(); double ms = 40 + r.NextDouble() * 48; while (w.Elapsed.TotalMilliseconds < ms) Thread.SpinWait(200);
      here.Invoke((Action)(() => Put(h, text)));
      Console.WriteLine((Stopwatch.GetTimestamp() * 1000.0 / Stopwatch.Frequency).ToString("F3", System.Globalization.CultureInfo.InvariantCulture)); Console.Out.Flush(); }
      Environment.Exit(0); });
    reader.IsBackground = true; reader.Start(); Application.Run(); } }
