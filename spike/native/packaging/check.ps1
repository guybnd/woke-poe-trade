# .\check.ps1 before   then, at the end,   .\check.ps1 after
# It finds writes only: that something was read leaves no trace. Only reads: every file and Windows entry that must stay as it is while the
# test app is tried out. Close today's app, the native one and both games first.
param([Parameter(Mandatory)][ValidateSet('before','after')][string]$When, [string]$NativeData = 'C:\GitHub\woke\native-data')
$docs = [Environment]::GetFolderPath('MyDocuments')
# Both apps' settings and sign-in, and the settings and filters of PoE 1 and PoE 2.
$dirs = @("$env:APPDATA\woke-poe-trade", "$env:LOCALAPPDATA\Programs\woke-poe-trade", "$env:LOCALAPPDATA\woke-native-spike", $NativeData)
if ($env:WOKE_NATIVE_KEPT) { $dirs += $env:WOKE_NATIVE_KEPT }
foreach ($d in @($docs, "$env:USERPROFILE\Documents", "$env:USERPROFILE\OneDrive\Documents")) { foreach ($g in 'My Games\Path of Exile', 'My Games\Path of Exile 2', 'Path of Building', 'Path of Building (PoE2)') { $dirs += "$d\$g" } }
# A filter folder of the player's own, as the settings name it.
foreach ($s in "$env:APPDATA\woke-poe-trade\apt-data\config.json", "$env:LOCALAPPDATA\woke-native-spike\loot\poe1\settings.json", "$env:LOCALAPPDATA\woke-native-spike\loot\poe2\settings.json", "$NativeData\loot\poe1\settings.json", "$NativeData\loot\poe2\settings.json") {
  if (Test-Path -LiteralPath $s) { foreach ($m in [regex]::Matches((Get-Content -Raw -Encoding UTF8 -LiteralPath $s), '"folder"\s*:\s*"((?:[^"\\]|\\.)+)"')) { $dirs += ('"' + $m.Groups[1].Value + '"' | ConvertFrom-Json) } }
}
# The games' logs, where the installers say.
foreach ($g in 'Path of Exile', 'Path of Exile 2') {
  $at = (Get-ItemProperty "HKCU:\Software\GrindingGearGames\$g" -ErrorAction SilentlyContinue).InstallLocation
  foreach ($d in @($at, "${env:ProgramFiles(x86)}\Grinding Gear Games\$g", "${env:ProgramFiles(x86)}\Steam\steamapps\common\$g")) { if ($d) { $dirs += "$($d.TrimEnd('\'))\logs" } }
}
$dirs = @($dirs | ForEach-Object { $_.TrimEnd('\') } | Sort-Object -Unique)
$lines = @(foreach ($d in $dirs) {
  if (!(Test-Path -LiteralPath $d)) { "no folder  $d"; continue }
  $all = @(Get-ChildItem -LiteralPath $d -Recurse -File -Force | Sort-Object FullName)
  "folder     $d, $($all.Count) files"
  Get-ChildItem -LiteralPath $d -Recurse -Directory -Force | Sort-Object FullName | ForEach-Object { "in it      $($_.FullName)" }
  foreach ($f in $all) {
    $h = (Get-FileHash -LiteralPath $f.FullName -ErrorAction SilentlyContinue).Hash
    if (!$h) { $h = 'IN USE: close the program that has it open' }
    "$h  $($f.LastWriteTimeUtc.ToString('o'))  $($f.FullName)"
  }
})
$folders = @($lines -match '^(no )?folder ')
$mine = 'woke-native-test|native-test'
$run = Get-Item 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$lines += @($run.GetValueNames() | Where-Object { $_ -notmatch $mine } | Sort-Object | ForEach-Object { "Run  $_ = $($run.GetValue($_))" })
$on = Get-Item 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run' -ErrorAction SilentlyContinue
if ($on) { $lines += @($on.GetValueNames() | Where-Object { $_ -notmatch $mine } | Sort-Object | ForEach-Object { "Startup  $_ = $($on.GetValue($_) -join ' ')" }) }
$lines += @(Get-ChildItem 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall' | Where-Object { $_.PSChildName -notmatch $mine } | Sort-Object PSChildName | ForEach-Object { "App  $($_.PSChildName) $($_.GetValue('DisplayVersion'))" })
$lines += @(Get-ChildItem "$env:APPDATA\Microsoft\Windows\Start Menu\Programs", ([Environment]::GetFolderPath('Desktop')) -Recurse -Filter *.lnk | Where-Object { $_.Name -notmatch 'Woke Native Test' } | Sort-Object FullName | ForEach-Object { "$((Get-FileHash -LiteralPath $_.FullName).Hash)  $($_.FullName)" })
$lines | Set-Content -Encoding utf8 "$PSScriptRoot\$When.txt"
$folders
$busy = @($lines -match '^IN USE')
"$($lines.Count) lines in $When.txt; $($busy.Count) files in use"
$busy | Select-Object -First 10
if ($busy) { 'NOT DONE: those files could not be read. Close the programs that use them and run this again.' }
if ($When -eq 'before') { foreach ($d in "$env:LOCALAPPDATA\Programs\woke-native-test", "$env:LOCALAPPDATA\woke-native-test", "$env:LOCALAPPDATA\woke-native-test-pc") { if (Test-Path -LiteralPath $d) { "STOP: $d is there from an earlier try. Uninstall Woke Native Test and move this folder away first." } } }
if ($When -eq 'after') {
  # What the test app itself says: every folder it would use.
  $own = "$env:LOCALAPPDATA\woke-native-test\test-build.txt"
  if (Test-Path -LiteralPath $own) { Get-Content -Encoding UTF8 -LiteralPath $own } else { "No $own (part 1 has none)" }
  $d = Compare-Object (Get-Content "$PSScriptRoot\before.txt") (Get-Content "$PSScriptRoot\after.txt")
  if ($d) { 'CHANGED:'; $d | Format-Table -AutoSize -Wrap } elseif ($busy) { 'No change seen, but some files could not be compared' } else { 'SAME: nothing outside the test app changed' }
}
