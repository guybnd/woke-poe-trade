# Was anything of the player's touched? It only reads, and needs nothing of the test program:
#   .\check.ps1 names    the names, folders and entries the test uses: STOP when one is there or is a real one
#   .\check.ps1 before   the same, and writes down everything that must stay as it is, into before.txt beside this file
#   .\check.ps1 after    writes it down again, and says SAME or names each difference
# What other programs change by themselves meanwhile (their own versions, start-up entries and shortcuts, also what
# they do to the taskbar's list) is named too, under OTHER PROGRAMS: those lines begin with "Other".
# It finds writes only: that something was read leaves no trace.
# Close today's app, the native one and both games first.
param([Parameter(Mandatory)][ValidateSet('names','before','after')][string]$When, [string]$NativeData = 'C:\GitHub\woke\native-data')
$local = $env:LOCALAPPDATA; $cv = 'HKCU:\Software\Microsoft\Windows\CurrentVersion'
$desk = [Environment]::GetFolderPath('Desktop'); $menu = "$env:APPDATA\Microsoft\Windows\Start Menu\Programs"
$docs = [Environment]::GetFolderPath('MyDocuments')

# ---------- Not inside another app's private copy ----------
# Windows gives what an app from its store starts (a terminal inside such an app too) copies of AppData and the
# registry of its own: a check there would look at those, not at the PC's.
$kernel = Add-Type -PassThru -Namespace WokeCheck -Name Kernel -MemberDefinition '[DllImport("kernel32.dll", CharSet = CharSet.Unicode)] public static extern int GetCurrentPackageFullName(ref int length, System.Text.StringBuilder name);'
$long = 0; $answer = $kernel::GetCurrentPackageFullName([ref]$long, $null)
if ($answer -ne 15700) {
  $in = New-Object Text.StringBuilder ([Math]::Max($long, 1)); [void]$kernel::GetCurrentPackageFullName([ref]$long, $in)
  "STOP: this runs inside the app $in, which has copies of AppData and the registry of its own. Start it from a PowerShell of the Start menu"; exit 1
}

# ---------- Today's real app, as Windows' list of apps has it ----------
$todaysKey = '800d5147-2814-58fe-a1a2-25d40c5ddaf2'; $todaysId = 'io.github.guybnd.woke-poe-trade'
$mine = '^(io\.github\.guybnd\.woke-poe-trade\.native-test|woke-native-test-today)$'
$real = @(Get-ChildItem "$cv\Uninstall", 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall', 'HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall' -ErrorAction SilentlyContinue |
  Where-Object { $_.PSChildName -notmatch $mine -and ($_.PSChildName -eq $todaysKey -or "$($_.GetValue('DisplayName'))" -like 'Woke*') })
$installed = @(foreach ($r in $real) {
  $at = "$($r.GetValue('InstallLocation'))".Trim('"')
  if (!$at -and "$($r.GetValue('UninstallString'))" -match '^\s*"([^"]+)"|^\s*(.+?\.exe)') { $at = Split-Path -Parent "$($Matches[1])$($Matches[2])" }
  if (!$at -and "$($r.GetValue('DisplayIcon'))" -match '^\s*"?(.+?\.exe)') { $at = Split-Path -Parent $Matches[1] }
  if ($at) { $at.TrimEnd('\') }
})
if ($installed) { foreach ($i in $installed) { "today's app is in $i" } } else { "today's app isn't in Windows' list of apps: only its usual folder is looked at" }

# ---------- What the test calls its own ----------
$id = 'io.github.guybnd.woke-poe-trade.native-test'; $name = 'Woke Native Test'
$p = "$local\Programs\woke-native-test"
# Its program (the made-up "today's app" and this app, one after the other), what lies beside it while they change
# places, its data, the made-up PC (Documents, AppData, the games), and the made-up app's updater folder.
$folders = "$p", "$p-before", "$p-new", "$p-left", "$p-moving.json", "$p-mend.exe", "$local\woke-native-test", "$local\woke-native-test-pc", "$local\woke-native-test-updater"
$links = "$menu\$name.lnk", "$desk\$name.lnk"
$keys = "$cv\Uninstall\$id", "$cv\Uninstall\woke-native-test-today", 'HKCU:\Software\woke-native-test-today'
$values = "$cv\Run", "$cv\RunOnce", "$cv\Explorer\StartupApproved\Run"
$realPaths = @($installed) + "$local\Programs\woke-poe-trade", "$env:APPDATA\woke-poe-trade", "$local\woke-poe-trade", "$local\woke-poe-trade-updater", "$local\woke-native-spike", $NativeData
$realNames = @($real | ForEach-Object { $_.PSChildName; "$($_.GetValue('DisplayName'))" }) + $todaysKey, $todaysId, 'Woke PoE Trade'
function Get-Value($key, $n) { $k = Get-Item -LiteralPath $key -ErrorAction SilentlyContinue; if ($k) { $k.GetValue($n) } }
function Test-Names {
  foreach ($f in @($folders) + $links) {
    if ($When -eq 'names') { "own    $f" }
    if (Test-Path -LiteralPath $f) { "STOP: $f is there already" }
    foreach ($r in $realPaths) { if ($f -eq $r -or "$f\" -like "$r\*" -or "$r\" -like "$f\*") { "STOP: $f is, or is in, the real $r" } }
  }
  foreach ($k in $keys) {
    if ($When -eq 'names') { "own    $k" }
    if (Test-Path -LiteralPath $k) { "STOP: $k is there already" }
    if ($realNames -contains (Split-Path -Leaf $k)) { "STOP: $k is a real one" }
  }
  foreach ($k in $values) {
    if ($When -eq 'names') { "own    $k, the value $id" }
    if ($null -ne (Get-Value $k $id)) { "STOP: $k has the value $id already" }
  }
  if ($When -eq 'names') { "own    the app id $id, the name $name, and port 8765 on this PC (127.0.0.1)" }
  if ($realNames -contains $id -or $realNames -contains $name) { "STOP: a real app has the id or the name of the test's" }
}
$stop = @(Test-Names)
$stop
if ($When -eq 'names') { if ($stop -match '^STOP') { exit 1 } else { "GOOD: none of these is there, and none is a real one's"; exit 0 } }

# ---------- What must stay as it is ----------
# Both apps' program, settings, updater and sign-in, and the settings and filters of PoE 1 and PoE 2.
$dirs = $realPaths
if ($env:WOKE_NATIVE_KEPT) { $dirs += $env:WOKE_NATIVE_KEPT }
foreach ($d in @($docs, "$env:USERPROFILE\Documents", "$env:USERPROFILE\OneDrive\Documents")) { foreach ($g in 'My Games\Path of Exile', 'My Games\Path of Exile 2', 'Path of Building', 'Path of Building (PoE2)') { $dirs += "$d\$g" } }
# A filter folder of the player's own, as the settings name it.
foreach ($s in "$env:APPDATA\woke-poe-trade\apt-data\config.json", "$local\woke-native-spike\loot\poe1\settings.json", "$local\woke-native-spike\loot\poe2\settings.json", "$NativeData\loot\poe1\settings.json", "$NativeData\loot\poe2\settings.json") {
  if (Test-Path -LiteralPath $s) { foreach ($m in [regex]::Matches((Get-Content -Raw -Encoding UTF8 -LiteralPath $s), '"folder"\s*:\s*"((?:[^"\\]|\\.)+)"')) { $dirs += ('"' + $m.Groups[1].Value + '"' | ConvertFrom-Json) } }
}
# The games' own folders: where the installers say, and in every Steam library. Only their logs: the app reads nothing else there.
$steam = @((Get-ItemProperty 'HKCU:\Software\Valve\Steam' -ErrorAction SilentlyContinue).SteamPath, "${env:ProgramFiles(x86)}\Steam") | Where-Object { $_ } | ForEach-Object { $_.Replace('/', '\').TrimEnd('\') }
$libraries = @($steam) + @(foreach ($s in $steam) {
  $f = "$s\steamapps\libraryfolders.vdf"
  if (Test-Path -LiteralPath $f) { foreach ($m in [regex]::Matches((Get-Content -Raw -Encoding UTF8 -LiteralPath $f), '"path"\s+"([^"]+)"')) { $m.Groups[1].Value.Replace('\\', '\').TrimEnd('\') } }
}) | Sort-Object -Unique
foreach ($g in 'Path of Exile', 'Path of Exile 2') {
  $at = (Get-ItemProperty "HKCU:\Software\GrindingGearGames\$g" -ErrorAction SilentlyContinue).InstallLocation
  $found = @(@($at, "${env:ProgramFiles(x86)}\Grinding Gear Games\$g") + @($libraries | ForEach-Object { "$_\steamapps\common\$g" }) | Where-Object { $_ -and (Test-Path -LiteralPath $_) } | ForEach-Object { $_.TrimEnd('\') } | Sort-Object -Unique)
  if ($found) { foreach ($d in $found) { "$g is in $d"; $dirs += "$d\logs" } } else { "NOT COVERED: no folder of $g found, its logs aren't compared" }
}
$dirs = @($dirs | Where-Object { $_ } | ForEach-Object { $_.TrimEnd('\') } | Sort-Object -Unique)
function Get-Sum($f) {
  $h = (Get-FileHash -LiteralPath $f.FullName -ErrorAction SilentlyContinue).Hash
  if (!$h) { $h = 'NOT READ: close the program that has it open' }
  "$h  $($f.LastWriteTimeUtc.ToString('o'))  $($f.FullName)"
}
$lines = @(foreach ($d in $dirs) {
  if (!(Test-Path -LiteralPath $d)) { "no folder  $d"; continue }
  $bad = @()
  $all = @(Get-ChildItem -LiteralPath $d -Recurse -Force -ErrorAction SilentlyContinue -ErrorVariable bad | Sort-Object FullName)
  $files = @($all | Where-Object { !$_.PSIsContainer })
  "folder     $d, $($files.Count) files"
  $all | Where-Object { $_.PSIsContainer } | ForEach-Object { "in it      $($_.FullName)" }
  foreach ($f in $files) { Get-Sum $f }
  foreach ($b in $bad) { "NOT READ: $($b.TargetObject) $($b.Exception.Message)" }
})
$said = @($lines -match '^(no )?folder ')
function Get-Text($v) { if ($v -is [byte[]]) { ($v | ForEach-Object { $_.ToString('x2') }) -join '' } else { "$v" } }
# Every value of today's app's own two keys, and what is below them.
foreach ($k in @($real | ForEach-Object { $_.PSPath }) + "HKCU:\Software\$todaysKey") {
  if (!(Test-Path -LiteralPath $k)) { $lines += "no entry   $k"; continue }
  $lines += @(@(Get-Item -LiteralPath $k) + @(Get-ChildItem -LiteralPath $k -Recurse) | ForEach-Object { $i = $_; $i.GetValueNames() | Sort-Object | ForEach-Object { "Entry  $($i.Name), $_ = $(Get-Text ($i.GetValue($_)))" } })
}
# Is it about one of the Woke apps or a game? A shortcut says so in its name or in where it leads.
function Get-Whose($t) { if ($t -match 'woke|poe-trade|path ?of ?exile|github\.guybnd' -or $t -match $todaysKey) { '' } else { 'Other  ' } }
function Get-Words($bytes) { $e = [Text.Encoding]::Unicode; $e.GetString($bytes); if ($bytes.Length -gt 1) { $e.GetString($bytes, 1, $bytes.Length - 1) }; [Text.Encoding]::GetEncoding(28591).GetString($bytes) }
# What starts with Windows, always and once.
foreach ($k in @($values) + "$cv\Explorer\StartupApproved\StartupFolder") {
  $i = Get-Item -LiteralPath $k -ErrorAction SilentlyContinue
  if ($i) { $lines += @($i.GetValueNames() | Where-Object { $_ -ne $id } | Sort-Object | ForEach-Object { $t = "$_ = $(Get-Text ($i.GetValue($_)))"; "$(Get-Whose $t)Start  $(Split-Path -Leaf $k), $t" }) }
}
$lines += @(Get-ChildItem "$cv\Uninstall" | Where-Object { $_.PSChildName -notmatch $mine } | Sort-Object PSChildName | ForEach-Object { "$(Get-Whose "$($_.PSChildName) $($_.GetValue('DisplayName'))")App  $($_.PSChildName) $($_.GetValue('DisplayVersion'))" })
# Shortcuts in the Start menu, on the desktop and in the start-up folder, and what is pinned to the taskbar.
$pins = "$env:APPDATA\Microsoft\Internet Explorer\Quick Launch\User Pinned"
foreach ($d in $menu, $desk, $pins) {
  if (!(Test-Path -LiteralPath $d)) { $lines += "no folder  $d"; continue }
  $bad = @()
  $lines += @(Get-ChildItem -LiteralPath $d -Recurse -Force -Filter *.lnk -ErrorAction SilentlyContinue -ErrorVariable bad | Where-Object { $_.Name -ne "$name.lnk" } | Sort-Object FullName | ForEach-Object {
    try { $b = [IO.File]::ReadAllBytes($_.FullName); "$(Get-Whose "$($_.FullName) $(Get-Words $b)")Link  $((Get-FileHash -LiteralPath $_.FullName -ErrorAction Stop).Hash)  $($_.FullName)" }
    catch { "NOT READ: $($_.Exception.Message)" }
  })
  foreach ($b in $bad) { $lines += "NOT READ: $($b.TargetObject) $($b.Exception.Message)" }
}
$bar = Get-Value "$cv\Explorer\Taskband" 'Favorites'
$lines += "Taskbar's list has a Woke app: $($bar -is [byte[]] -and "$(Get-Words $bar)" -match 'woke')"
$lines += "Other  Taskbar's list  $(Get-Text $bar)"
$lines | Set-Content -Encoding utf8 "$PSScriptRoot\$When.txt"
$said
"today's woke-rollback.json: $(if (Test-Path -LiteralPath "$env:APPDATA\woke-poe-trade\apt-data\woke-rollback.json") { 'is there' } else { "isn't there" })"
$busy = @($lines -match '^NOT READ')
"$($lines.Count) lines in $When.txt; $($busy.Count) files not read"
$busy | Select-Object -First 10
if ($busy) { 'NOT DONE: those files could not be read. Close the programs that use them and run this again.' }
if ($When -eq 'after') {
  if (!(Test-Path -LiteralPath "$PSScriptRoot\before.txt")) { 'NOT DONE: there is no before.txt'; exit 1 }
  $was = @(Get-Content -Encoding utf8 "$PSScriptRoot\before.txt"); $now = @(Get-Content -Encoding utf8 "$PSScriptRoot\after.txt")
  $all = @(Compare-Object $was $now -CaseSensitive)
  $d = @($all | Where-Object { $_.InputObject -notmatch '^Other  ' }); $others = @($all | Where-Object { $_.InputObject -match '^Other  ' })
  if ($d) { 'CHANGED:'; $d | ForEach-Object { "  $(if ($_.SideIndicator -eq '=>') { 'now ' } else { 'was ' })  $($_.InputObject)" } }
  elseif ($busy -or ($was -match '^NOT READ')) { 'No change seen, but some files could not be compared' }
  else { "SAME: nothing of today's app, the native one, their settings and sign-in, or of both games changed" }
  if ($others) { "OTHER PROGRAMS changed $($others.Count) lines of their own:"; $others | ForEach-Object { $t = $_.InputObject; "  $(if ($_.SideIndicator -eq '=>') { 'now ' } else { 'was ' })  $($t.Substring(0, [Math]::Min(300, $t.Length)))" } } else { 'And no other program changed its entries or shortcuts.' }
  if ($stop) { 'LEFT: something of the test is still there, see STOP above' }
}
