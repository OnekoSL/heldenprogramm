@echo off
setlocal

set "APP_EXE=%~dp0target\release\heldenprogramm.exe"
if not defined HELDENPROGRAMM_RULEPACK (
  for %%I in ("%~dp0..\regelwerk\generated\dsa-4.1-wdh3-0.2.0-alpha.4.rulepack.json") do set "HELDENPROGRAMM_RULEPACK=%%~fI"
)

if not exist "%APP_EXE%" goto :missing_app
if not exist "%HELDENPROGRAMM_RULEPACK%" goto :restricted_mode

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

:restricted_mode
echo Das private Regelpaket wurde nicht gefunden:
echo   %HELDENPROGRAMM_RULEPACK%
echo.
echo Das Programm startet im eingeschraenkten Altbestandsmodus.
echo Der Standardstart erwartet Alpha.4 oder den Pfad aus HELDENPROGRAMM_RULEPACK.
echo Fuer das aktuelle Regelpaket im Regelwerk-Repository ausfuehren:
echo   pnpm rules:package:build
echo Danach RKP-Alpha60 starten.bat verwenden.
echo.
start "" "%APP_EXE%"
exit /b 0
