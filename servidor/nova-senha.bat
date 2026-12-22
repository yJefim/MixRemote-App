@echo off
rem Troca a senha do administrador do painel. Pede permissao de administrador.
net session >nul 2>&1
if errorlevel 1 (
  powershell -NoProfile -Command "Start-Process -FilePath '%~f0' -Verb RunAs"
  exit /b
)
chcp 65001 >nul
"%ProgramFiles%\MixRemote Servidor\mixremote-painel.exe" "%ProgramData%\MixRemote Servidor\painel.db" nova-senha
rem Religa o painel, para tirar o bloqueio de quem errou a senha varias vezes.
schtasks /end /tn "MixRemote Servidor mixremote-painel" >nul
schtasks /run /tn "MixRemote Servidor mixremote-painel" >nul
echo.
pause
