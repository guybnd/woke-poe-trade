; Setup and its uninstaller: a first page that waits for a click, a progress bar
; and what goes wrong in words. An update never shows the first page. The work is done by the starter it carries (crates/install), so setup
; and updates go one way. Never asks for an administrator.
; build.sh gives NAME, ENTRY (its key in Windows' list of apps), OVER (yes when it
; takes the place of the app before it), FOLDER, DATA, PUBLISHER, VERSION, FROM, ICON and OUT.
Unicode true
!include LogicLib.nsh
!include WinVer.nsh
!include x64.nsh
!include FileFunc.nsh
!include WordFunc.nsh
!include MUI2.nsh
!include nsDialogs.nsh

Name "${NAME}"
OutFile "${OUT}"
RequestExecutionLevel user
ManifestDPIAware true
; The pack is squeezed already.
SetCompress off
CRCCheck on
BrandingText "${NAME} ${VERSION}"
AutoCloseWindow true
ShowInstDetails nevershow
ShowUninstDetails nevershow
VIProductVersion "${VERSION}.0"
VIAddVersionKey ProductName "${NAME}"
VIAddVersionKey CompanyName "${PUBLISHER}"
VIAddVersionKey FileDescription "${NAME} setup"
VIAddVersionKey FileVersion "${VERSION}"
VIAddVersionKey ProductVersion "${VERSION}"
VIAddVersionKey LegalCopyright "${PUBLISHER}"

!define MUI_ICON "${ICON}"
!define MUI_UNICON "${ICON}"
Page custom First
!define MUI_PAGE_CUSTOMFUNCTION_SHOW NoBack
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Var Open
Var Updated
Var Had
Var Line

Function .onInit
  SetShellVarContext current
  StrCpy $INSTDIR "$LOCALAPPDATA\Programs\${FOLDER}"
  ${IfNot} ${AtLeastWin10}
  ${OrIfNot} ${RunningX64}
    MessageBox MB_OK|MB_ICONSTOP "${NAME} needs a 64-bit Windows 10 or 11." /SD IDOK
    SetErrorLevel 2
    Abort
  ${EndIf}
  ; Today's app runs a new setup as /S --updated --force-run.
  StrCpy $Open 1
  StrCpy $Updated ""
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "--updated" $1
  ${IfNot} ${Errors}
    StrCpy $Updated " --updated"
  ${EndIf}
  ${If} ${Silent}
    StrCpy $Open 0
    ${GetParameters} $0
    ClearErrors
    ${GetOptions} $0 "--force-run" $1
    ${IfNot} ${Errors}
      StrCpy $Open 1
    ${EndIf}
  ${EndIf}
FunctionEnd

; There is nothing to go back to.
Function NoBack
  GetDlgItem $0 $HWNDPARENT 3
  ShowWindow $0 ${SW_HIDE}
FunctionEnd

; One line of the first page, below the one before it.
!macro Say high words
  IntFmt $3 "%du" $Line
  ${NSD_CreateLabel} 0 $3 100% ${high}u "${words}"
  Pop $0
  IntOp $Line $Line + ${high}
  IntOp $Line $Line + 5
!macroend
!define Say "!insertmacro Say"

; What this is, or what it does to the one that is there. Silent setups never come here.
Function First
  ; Nor does an update, also one that shows its window: nobody may be there to click.
  ${If} $Updated != ""
    Abort
  ${EndIf}
  Call NoBack
  StrCpy $Line 8
  StrCpy $Had ""
  ; Its entry alone may be left over from one that is gone.
  ${If} ${FileExists} "$INSTDIR\${NAME}.exe"
    ReadRegStr $Had HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${ENTRY}" "DisplayVersion"
  ${EndIf}
  nsDialogs::Create 1018
  Pop $0
  ${If} $Had == ""
    !insertmacro MUI_HEADER_TEXT "Install ${NAME}" "An overlay for Path of Exile 1 and 2."
    StrCpy $1 "Install"
    ${Say} 9 "It installs for your Windows account only. No administrator needed."
    ${Say} 9 "Folder: $INSTDIR"
    ; SS_PATHELLIPSIS: a very long one is shortened in its middle.
    ${NSD_AddStyle} $0 0x8000
    ${Say} 9 "When it's done, the app opens and asks for your game, league and tools."
  ${Else}
    ${VersionCompare} "$Had" "${VERSION}" $2
    ${If} $2 == 0
      !insertmacro MUI_HEADER_TEXT "Repair ${NAME}" "Version $Had is installed."
      StrCpy $1 "Repair"
      ${Say} 9 "Its files are checked and put right. Your settings and saved files stay."
      ${Say} 9 "The app closes while it repairs, then opens again."
    ${ElseIf} $2 == 1
      !insertmacro MUI_HEADER_TEXT "Install an older ${NAME}" "Version $Had is installed."
      StrCpy $1 "Install"
      ${Say} 9 "Version ${VERSION} is older and takes its place. Your settings and saved files stay."
      ${Say} 9 "The app closes while it installs, then opens again."
    ${Else}
      !insertmacro MUI_HEADER_TEXT "Update ${NAME}" "Version $Had is installed."
      StrCpy $1 "Update"
      StrCpy $4 ""
      !if "${OVER}" == "yes"
        ; The app before this one has no state.json (crates/install/src/before.rs).
        ${IfNot} ${FileExists} "$INSTDIR\state.json"
          StrCpy $4 "today"
        ${EndIf}
      !endif
      ${If} $4 == "today"
        ${Say} 9 "Version ${VERSION} takes its place. Your settings come along."
        ${Say} 9 "You need to sign in to pathofexile.com again."
        ${Say} 18 "The old version is kept for 14 days. To go back: Settings, Install && updates."
      ${Else}
        ${Say} 9 "Version ${VERSION} takes its place. Your settings and saved files stay."
        ${Say} 9 "The app closes while it updates, then opens again."
      ${EndIf}
    ${EndIf}
  ${EndIf}
  GetDlgItem $0 $HWNDPARENT 1
  SendMessage $0 ${WM_SETTEXT} 0 "STR:$1"
  nsDialogs::Show
FunctionEnd

; $0: how it ended, $1: its words.
; They come in a file: what a program prints doesn't always arrive here when
; another app opened setup.
!macro Starter exe words from
  Delete "${from}\said.txt"
  nsExec::ExecToStack '"${exe}" ${words}'
  Pop $0
  Pop $1
  StrCpy $1 ""
  ClearErrors
  FileOpen $2 "${from}\said.txt" r
  ${IfNot} ${Errors}
    ; Two bytes a character. FileReadUTF16LE and FileReadWord read nothing with
    ; NSIS 3.04, and it never says that the file is over.
    ${Do}
      ClearErrors
      FileReadByte $2 $3
      ${If} ${Errors}
      ${OrIf} $3 == ""
        ${ExitDo}
      ${EndIf}
      FileReadByte $2 $4
      ${If} ${Errors}
      ${OrIf} $4 == ""
        ${ExitDo}
      ${EndIf}
      IntOp $4 $4 << 8
      IntOp $3 $3 | $4
      IntFmt $3 "%c" $3
      StrCpy $1 "$1$3"
    ${Loop}
    FileClose $2
  ${EndIf}
!macroend

Section
  InitPluginsDir
  SetOutPath "$PLUGINSDIR\new"
  DetailPrint "Unpacking"
  File "${FROM}\*.*"
  WriteUninstaller "$PLUGINSDIR\new\Uninstall.exe"
  SetOutPath "$PLUGINSDIR"
  DetailPrint "Installing"
  !insertmacro Starter "$PLUGINSDIR\new\woke-start.exe" '--woke-install "$PLUGINSDIR\new"$Updated' "$PLUGINSDIR\new"
  ${If} $0 != 0
    MessageBox MB_OK|MB_ICONSTOP "${NAME} couldn't be installed.$\r$\n$\r$\n$1" /SD IDOK
    ; An app that started its own update has closed for it: it comes back.
    ${If} $Updated != ""
    ${AndIf} $Open == 1
    ${AndIf} ${FileExists} "$INSTDIR\${NAME}.exe"
      SetOutPath "$INSTDIR"
      Exec '"$INSTDIR\${NAME}.exe"'
    ${EndIf}
    SetErrorLevel 1
    ; It has been said: no window that waits for a click.
    Quit
  ${EndIf}
  ; Microsoft's web view, when it's missing. The app doesn't wait for it.
  Exec '"$INSTDIR\${NAME}.exe" --woke-web-view --quiet'
  ${If} $Open == 1
    Exec '"$INSTDIR\${NAME}.exe"'
  ${EndIf}
SectionEnd

Function un.onInit
  SetShellVarContext current
  ; Never another folder, whatever the uninstaller was copied to.
  StrCpy $INSTDIR "$LOCALAPPDATA\Programs\${FOLDER}"
  MessageBox MB_YESNO|MB_ICONQUESTION "Remove ${NAME}?$\r$\n$\r$\nYour settings and saved files stay in$\r$\n$LOCALAPPDATA\${DATA}" /SD IDYES IDYES +2
    Abort
FunctionEnd

Section Uninstall
  ; The uninstaller brings its own starter and description: those in the
  ; app's folder may be gone (a cleaner, antivirus).
  InitPluginsDir
  SetOutPath "$PLUGINSDIR"
  File "${FROM}\woke-start.exe"
  File "${FROM}\install.json"
  ; The setup of the app before this one asks for room this way (before.rs).
  ${un.GetParameters} $0
  ClearErrors
  ${un.GetOptions} $0 "--updated" $1
  StrCpy $0 ""
  ${IfNot} ${Errors}
    StrCpy $0 " --updated"
  ${EndIf}
  !insertmacro Starter "$PLUGINSDIR\woke-start.exe" '--woke-remove "$PLUGINSDIR"$0' "$PLUGINSDIR"
  ${If} $0 != 0
    MessageBox MB_OK|MB_ICONSTOP "${NAME} couldn't be removed.$\r$\n$\r$\n$1" /SD IDOK
    SetErrorLevel 1
    Abort
  ${EndIf}
  Delete "$INSTDIR\${NAME}.exe"
  Delete "$INSTDIR\${NAME}.old"
  Delete "$INSTDIR\${NAME}.new"
  Delete "$INSTDIR\Uninstall.exe"
  ; Only when nothing else is in it.
  RMDir "$INSTDIR"
SectionEnd
