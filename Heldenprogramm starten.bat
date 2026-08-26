@echo off
setlocal

set "APP_EXE=%~dp0target\release\heldenprogramm.exe"

if not exist "%APP_EXE%" goto :missing

start "" "%APP_EXE%"
exit /b 0

:missing
echo Das Heldenprogramm wurde noch nicht gebaut.
echo.
echo Fuehre im Projektverzeichnis zuerst diesen Befehl aus:
echo   pnpm build:desktop
echo.
pause
exit /b 1
