using System; using System.Threading; using System.Windows.Forms;
// Copies an item after each line it is sent, at a random moment, and says when the copy was done.
// Answers Windows meanwhile, as a game does: whoever empties the clipboard waits for its owner's answer.
class Copy { [STAThread] static void Main(string[] a) {
  var text = System.IO.File.ReadAllText(a[0]); var r = new Random(7);
  var here = new Control(); var made = here.Handle;
  var reader = new Thread(() => { while (Console.ReadLine() != null) { 
    // Sleep ends on a tick of Windows, as the app's timer does: the rest is waited out exactly.
    var w = System.Diagnostics.Stopwatch.StartNew(); double ms = 40 + r.NextDouble() * 48; while (w.Elapsed.TotalMilliseconds < ms) Thread.SpinWait(200);
    here.Invoke((Action)(() => Clipboard.SetDataObject(text, true, 20, 5)));
    Console.WriteLine((System.Diagnostics.Stopwatch.GetTimestamp() * 1000.0 / System.Diagnostics.Stopwatch.Frequency).ToString("F3", System.Globalization.CultureInfo.InvariantCulture)); Console.Out.Flush(); }
    Environment.Exit(0); });
  reader.IsBackground = true; reader.Start(); Application.Run(); } }
