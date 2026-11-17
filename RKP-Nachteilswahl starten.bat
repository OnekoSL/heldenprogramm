@echo off
setlocal
set "APP_EXE=%~dp0target\release\heldenprogramm.exe"
for %%I in ("%~dp0..\regelwerk\generated\dsa-4.1-wdh3-0.2.0-alpha.15.rulepack.json") do set "HELDENPROGRAMM_RULEPACK=%%~fI"
if not exist "%APP_EXE%" goto :missing
if not exist "%HELDENPROGRAMM_RULEPACK%" goto :missing
start "" "%APP_EXE%"
exit /b 0
:missing
echo Die Programmdatei oder das Arbeitsregelpaket fuer die automatische Nachteilswahl fehlt.
echo Bitte zuerst den Programm- und Regelpaketbau ausfuehren.
pause
exit /b 1
