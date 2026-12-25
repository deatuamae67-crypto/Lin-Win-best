@echo off
setlocal
set FAIL=0
for %%P in (behavior storage network graphics audio device system_info opengl d3d memory performance desktop hardware_inventory volume_inventory power display_modes filesystem threading loopback) do call :probe %%P
echo TEST=restricted_native_launch
"%~dp0nt-limited-launch.exe" "%~dp0token.exe"
if errorlevel 1 set /a FAIL+=1
echo LINWIN_SUITE_FAILURES=%FAIL%
if %FAIL% EQU 0 echo LINWIN_SUITE_PASS
exit /b %FAIL%
:probe
echo TEST=%1
"%~dp0%1.exe"
if errorlevel 1 set /a FAIL+=1
exit /b 0
