@echo off
setlocal

set "APP_EXE=%~dp0target\release\heldenprogramm.exe"
for %%I in ("%~dp0..\regelwerk\generated\dsa-4.1-wdh3-0.2.0-alpha.105.rulepack.json") do set "HELDENPROGRAMM_RULEPACK=%%~fI"

if not exist "%APP_EXE%" goto :missing_app
if not exist "%HELDENPROGRAMM_RULEPACK%" goto :missing_package

start "" "%APP_EXE%"
exit /b 0

:missing_app
echo Die Programmdatei fehlt. Bitte im Repository heldenprogramm ausfuehren:
echo   pnpm build:desktop
pause
exit /b 1

:missing_package
echo Das Arbeitsregelpaket alpha.105 fehlt. Bitte im Repository regelwerk ausfuehren:
echo   node scripts/build-rkp-abgleich.mjs --alpha105
echo Erwartete Datei: %HELDENPROGRAMM_RULEPACK%
pause
exit /b 1
