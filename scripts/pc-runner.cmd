@echo off
rem GitHub Actions runners on this PC for the Tests workflow. See pc-runner.ps1.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0pc-runner.ps1" %*
exit /b %ERRORLEVEL%
