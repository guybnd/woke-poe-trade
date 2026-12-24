# A window that stands in for the game, for the checks in stand-in.md that need
# hands. It answers keys as PoE does: Ctrl+C puts the item text on the clipboard,
# Ctrl+V reads it. Every key, click and paste it gets is a line in the console,
# with the ms since the last one. Never run it with the real game open.
#
# The line at its foot has two lists that both have to be empty with your hands
# off the keys:
#   game thinks   went down here and never came up here. This is how a key sticks
#                 in the game, also when another window had the front meanwhile.
#   Windows says  the real state of every key, read five times a second.
#
#   powershell -ExecutionPolicy Bypass -File stand-in.ps1 [-Title "..."] [-Item item.txt]
param([string]$Title = 'Woke key test 1', [string]$Item = '')
if (Get-Process 'PathOfExile*' -ErrorAction SilentlyContinue) { throw 'Path of Exile is running: close it first.' }
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -Namespace Woke -Name Keys -MemberDefinition '[DllImport("user32.dll")] public static extern short GetAsyncKeyState(int vk);'
$script:text = if ($Item) { Get-Content -Raw -Encoding UTF8 $Item } else { '' }
$script:clock = [Diagnostics.Stopwatch]::StartNew()
$script:down = New-Object System.Collections.Generic.HashSet[string]
$script:shown = ''
$form = New-Object System.Windows.Forms.Form -Property @{ Text = $Title; FormBorderStyle = 'None'; Bounds = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds; BackColor = 'DarkSlateGray'; KeyPreview = $true }
$label = New-Object System.Windows.Forms.Label -Property @{ Dock = 'Bottom'; Height = 60; ForeColor = 'White'; Font = 'Consolas,14' }
$form.Controls.Add($label)
function state {
  $real = foreach ($vk in 8..254) { if ([Woke.Keys]::GetAsyncKeyState($vk) -lt 0) { [System.Windows.Forms.Keys]$vk } }
  $thinks = if ($script:down.Count) { $script:down -join ' ' } else { 'none' }
  $says = if ($real) { $real -join ' ' } else { 'none' }
  "game thinks: $thinks   Windows says: $says"
}
function say($what) { Write-Host ('{0,6} ms  {1}' -f $script:clock.ElapsedMilliseconds, $what); $script:clock.Restart() }
$form.Add_KeyDown({
  $k = $_.KeyCode.ToString(); $new = $script:down.Add($k); say "down $k$(if (!$new) { ' (again)' })"
  if ($_.Control -and $k -eq 'C' -and $script:text) { [System.Windows.Forms.Clipboard]::SetText($script:text); say 'copied the item' }
  if ($_.Control -and $k -eq 'V') { say ('PASTED: ' + [System.Windows.Forms.Clipboard]::GetText().Split("`n")[0]) }
  if (!($_.Alt -and $k -eq 'F4')) { $_.Handled = $true; $_.SuppressKeyPress = $true }
})
$form.Add_KeyUp({ $k = $_.KeyCode.ToString(); [void]$script:down.Remove($k); say "up   $k"; $_.Handled = $true })
$form.Add_MouseDown({ say "press $($_.Button) at $($_.X),$($_.Y)" })
$form.Add_MouseUp({ say "let go $($_.Button)" })
$form.Add_Activated({ say "IN FRONT      $(state)" })
$form.Add_Deactivate({ say "NOT IN FRONT  $(state)" })
$timer = New-Object System.Windows.Forms.Timer -Property @{ Interval = 200 }
$timer.Add_Tick({ $now = state; if ($now -ne $script:shown) { $script:shown = $now; $label.Text = "$now   (close: Alt+F4)" } })
$timer.Start()
[void]$form.ShowDialog()
