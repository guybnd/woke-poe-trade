@echo off
rem Opens the dev copy. "Woke dev.cmd" back: the version before.
title Woke dev copy
set "NODE=%~dp0..\tools\node22\node.exe"
if not exist "%NODE%" set "NODE=node"
"%NODE%" "%~dp0dev-start.mjs" %* || pause
