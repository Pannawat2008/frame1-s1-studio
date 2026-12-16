@echo off
setlocal
set SRC=C:\Users\Panna\.gemini\antigravity\scratch\Frame1-S1-Studio
set DST=G:\My Drive\Frame1-S1-Studio
if not exist "G:\My Drive" (
  echo Google Drive mount G:\My Drive not found.
  exit /b 1
)
if not exist "%DST%" mkdir "%DST%"
robocopy "%SRC%" "%DST%" /MIR /R:2 /W:2 /NP /NFL /NDL /XD target node_modules dist .git pkg wasm __pycache__ /XF *.tmp *.log *.FCBak *.FCStd1
if %ERRORLEVEL% GEQ 8 exit /b %ERRORLEVEL%
echo Google Drive mirror complete: %DST%
exit /b 0
