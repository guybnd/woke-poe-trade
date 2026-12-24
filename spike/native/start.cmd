@echo off
rem Starts the native app from this checkout, as a player would: no flags, its own data.
rem Quit today's app first: both want the same hotkeys.
setlocal
set "HERE=%~dp0"
set "WOKE_NATIVE_DATA=%HERE%..\..\renderer\public"
set "WOKE_NATIVE_PAGE=%HERE%..\..\renderer\dist"
set "WOKE_NATIVE_ASSETS=%HERE%out\assets"
if not defined WOKE_NATIVE_KEPT set "WOKE_NATIVE_KEPT=C:\GitHub\woke\native-data"
if not defined CARGO_TARGET_DIR set "CARGO_TARGET_DIR=%HERE%target"
set "APP=%CARGO_TARGET_DIR%\release\woke-app.exe"
for %%F in ("%APP%" "%WOKE_NATIVE_PAGE%\index.html" "%WOKE_NATIVE_ASSETS%\fonts") do if not exist %%F (echo Missing: %%F & pause & exit /b 1)
start "" "%APP%"
