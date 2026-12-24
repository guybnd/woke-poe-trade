using System; using System.Threading; using System.Windows.Forms;
// Copies an item after each line it is sent, at a random moment, and says when the copy was done.
class Copy { [STAThread] static void Main(string[] a) {
  var text = System.IO.File.ReadAllText(a[0]); var r = new Random(7); string line;
  while ((line = Console.ReadLine()) != null) { Thread.Sleep(30 + r.Next(48));
    Clipboard.SetDataObject(text, true, 20, 5);
    Console.WriteLine((DateTime.UtcNow - new DateTime(1970,1,1)).TotalMilliseconds.ToString("F3", System.Globalization.CultureInfo.InvariantCulture)); Console.Out.Flush(); } } }
