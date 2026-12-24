; Setup and its uninstaller: a window, a progress bar and what goes wrong in
; words. The work is done by the starter it carries (crates/install), so setup
; and updates go one way. Never asks for an administrator.
; build.sh gives NAME, ID, FOLDER, DATA, PUBLISHER, VERSION, FROM, ICON and OUT.
Unicode true
!include LogicLib.nsh
!include WinVer.nsh
!include x64.nsh
!include FileFunc.nsh
!include MUI2.nsh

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
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Var Open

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

; $0: how it ended, $1: its words.
!macro Starter exe words
  nsExec::ExecToStack '"${exe}" ${words}'
  Pop $0
  Pop $1
!macroend

Section
  InitPluginsDir
  SetOutPath "$PLUGINSDIR\new"
  DetailPrint "Unpacking"
  File "${FROM}\*.*"
  SetOutPath "$PLUGINSDIR"
  DetailPrint "Installing"
  !insertmacro Starter "$PLUGINSDIR\new\woke-start.exe" '--woke-install "$PLUGINSDIR\new"'
  ${If} $0 != 0
    MessageBox MB_OK|MB_ICONSTOP "${NAME} couldn't be installed.$\r$\n$\r$\n$1$\r$\nNothing that was there before has changed." /SD IDOK
    SetErrorLevel 1
    Abort
  ${EndIf}
  WriteUninstaller "$INSTDIR\Uninstall.exe"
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
  SetOutPath "$TEMP"
  ${If} ${FileExists} "$INSTDIR\${NAME}.exe"
  ${AndIf} ${FileExists} "$INSTDIR\install.json"
    !insertmacro Starter "$INSTDIR\${NAME}.exe" "--woke-remove"
    ${If} $0 != 0
      MessageBox MB_OK|MB_ICONSTOP "${NAME} couldn't be removed.$\r$\n$\r$\n$1" /SD IDOK
      SetErrorLevel 1
      Abort
    ${EndIf}
  ${Else}
    ; The starter is gone (a cleaner, antivirus): only what setup made, by name.
    RMDir /r "$INSTDIR\versions"
    RMDir /r "$INSTDIR\incoming"
    Delete "$INSTDIR\install.json"
    Delete "$INSTDIR\state.json"
    Delete "$INSTDIR\starter.json"
    Delete "$INSTDIR\state.lock"
    Delete "$INSTDIR\files.lock"
    Delete "$SMPROGRAMS\${NAME}.lnk"
    Delete "$DESKTOP\${NAME}.lnk"
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${ID}"
    DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${ID}"
  ${EndIf}
  Delete "$INSTDIR\${NAME}.exe"
  Delete "$INSTDIR\${NAME}.old"
  Delete "$INSTDIR\${NAME}.new"
  Delete "$INSTDIR\Uninstall.exe"
  ; Only when nothing else is in it.
  RMDir "$INSTDIR"
SectionEnd
