# A window that stands in for the game, for crates/app/src/game_actions.rs and
# touch.rs. It answers keys as PoE does: Ctrl+C puts the item text on the
# clipboard, Ctrl+V reads it. Every key, click and paste it gets is a line in the
# console, with the ms since the last one; the title of the list says what is
# still held. Never run it with the real game open.
#   powershell -ExecutionPolicy Bypass -File stand-in.ps1 [-Title "..."] [-Item item.txt]
param([string]$Title = 'Woke key test 1', [string]$Item = '')
if (Get-Process 'PathOfExile*' -ErrorAction SilentlyContinue) { throw 'Path of Exile is running: close it first.' }
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$script:text = if ($Item) { Get-Content -Raw -Encoding UTF8 $Item } else { '' }
$script:clock = [Diagnostics.Stopwatch]::StartNew()
$script:held = New-Object System.Collections.Generic.HashSet[string]
$form = New-Object System.Windows.Forms.Form -Property @{ Text = $Title; FormBorderStyle = 'None'; Bounds = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds; BackColor = 'DarkSlateGray'; KeyPreview = $true }
$label = New-Object System.Windows.Forms.Label -Property @{ Dock = 'Bottom'; Height = 60; ForeColor = 'White'; Font = 'Consolas,14'; Text = 'held: none   (close: Alt+F4)' }
$form.Controls.Add($label)
function say($what) {
  Write-Host ('{0,6} ms  {1}' -f $script:clock.ElapsedMilliseconds, $what); $script:clock.Restart()
  $label.Text = 'held: ' + $(if ($script:held.Count) { $script:held -join ' ' } else { 'none' }) + '   (close: Alt+F4)'
}
$form.Add_KeyDown({
  $k = $_.KeyCode.ToString(); $new = $script:held.Add($k); say "down $k$(if (!$new) { ' (repeat)' })"
  if ($_.Control -and $k -eq 'C' -and $script:text) { [System.Windows.Forms.Clipboard]::SetText($script:text); say 'copied the item' }
  if ($_.Control -and $k -eq 'V') { say ('PASTED: ' + [System.Windows.Forms.Clipboard]::GetText().Split("`n")[0]) }
  if (!($_.Alt -and $k -eq 'F4')) { $_.Handled = $true; $_.SuppressKeyPress = $true }
})
$form.Add_KeyUp({ $k = $_.KeyCode.ToString(); [void]$script:held.Remove($k); say "up   $k"; $_.Handled = $true })
$form.Add_MouseDown({ say "press $($_.Button) at $($_.X),$($_.Y)" })
$form.Add_MouseUp({ say "let go $($_.Button)" })
$form.Add_Activated({ say 'IN FRONT' })
$form.Add_Deactivate({ $script:held.Clear(); say 'NOT IN FRONT' })
[void]$form.ShowDialog()
