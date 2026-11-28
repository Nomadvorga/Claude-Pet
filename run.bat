@echo off
rem Double-click to start the pet. The first run sets everything up.
cd /d "%~dp0"
if not exist .venv\Scripts\pythonw.exe (
  py -m venv .venv || goto :failed
  .venv\Scripts\python -m pip install -r requirements.txt || goto :failed
)
start "" .venv\Scripts\pythonw.exe -m clawdpet %*
exit /b 0
:failed
echo Setup failed. Is Python installed from python.org?
pause
