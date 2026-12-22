@echo off
setlocal DisableDelayedExpansion

set "APP_EXE=%~dp0target\release\heldenprogramm.exe"
if not exist "%APP_EXE%" goto :missing_app
if defined HELDENPROGRAMM_RULEPACK goto :start

rem Nur Dateinamen vergleichen. Pro Version gilt alpha < beta < rc < final.
for %%I in ("%~dp0..\regelwerk\generated") do set "PAKETORDNER=%%~fI"
for /f "delims=" %%I in ('powershell.exe -NoProfile -NonInteractive -Command ^
  "Get-ChildItem -LiteralPath $env:PAKETORDNER -File -Filter 'dsa-4.1-wdh3-*.rulepack.json' -ErrorAction SilentlyContinue |" ^
  "ForEach-Object { if ($_.Name -match '^dsa-4\.1-wdh3-([0-9]+\.[0-9]+\.[0-9]+)(?:-(alpha|beta|rc)\.([0-9]+))?\.rulepack\.json$') {" ^
  "[pscustomobject]@{ Name=$_.Name; Version=[version]$Matches[1]; Phase=if ($Matches[2]) { $Matches[2] } else { 'stable' }; Nummer=[long]$Matches[3] } } } |" ^
  "Sort-Object Version,Phase,Nummer -Descending | Select-Object -First 1 -ExpandProperty Name"') do set "HELDENPROGRAMM_RULEPACK=%PAKETORDNER%\%%I"

:start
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
if defined HELDENPROGRAMM_RULEPACK (
  echo Das konfigurierte Regelpaket wurde nicht gefunden: "%HELDENPROGRAMM_RULEPACK%"
) else (
  echo Kein DSA-4.1-WdH3-Regelpaket gefunden in "%PAKETORDNER%".
)
echo.
echo Das Programm startet im eingeschraenkten Altbestandsmodus.
echo Fuer das aktuelle Regelpaket im Regelwerk-Repository ausfuehren:
echo   node scripts/build-rkp-abgleich.mjs
echo Danach diese Startdatei erneut verwenden.
echo.
start "" "%APP_EXE%"
exit /b 0
