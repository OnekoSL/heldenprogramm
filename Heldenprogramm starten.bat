@echo off
setlocal

set "APP_EXE=%~dp0target\release\heldenprogramm.exe"
if not defined HELDENPROGRAMM_RULEPACK (
  for %%I in ("%~dp0..\regelwerk\generated\dsa-4.1-wdh3-0.1.0-alpha.1.rulepack.json") do set "HELDENPROGRAMM_RULEPACK=%%~fI"
)

if not exist "%APP_EXE%" goto :missing_app
if not exist "%HELDENPROGRAMM_RULEPACK%" goto :missing_rulepack

start "" "%APP_EXE%"
exit /b 0

:missing_app
echo Das Heldenprogramm wurde noch nicht gebaut.
echo.
echo Fuehre im Projektverzeichnis zuerst diesen Befehl aus:
echo   pnpm build:desktop
echo.
pause
exit /b 1

:missing_rulepack
echo Das private Regelpaket wurde nicht gefunden:
echo   %HELDENPROGRAMM_RULEPACK%
echo.
echo Fuehre im Regelwerk-Repository zuerst diesen Befehl aus:
echo   pnpm rules:package:build
echo.
echo Alternativ kannst du HELDENPROGRAMM_RULEPACK auf ein vorhandenes Paket setzen.
echo.
pause
exit /b 1
