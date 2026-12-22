# Assina arquivos com o certificado já importado pelo workflow (impressão digital em $env:DIGITAL).
param([Parameter(Mandatory)] [System.IO.FileInfo[]] $Arquivos)
$ErrorActionPreference = 'Stop'
$ferramenta = Get-ChildItem 'C:\Program Files (x86)\Windows Kits\10\bin\*\x64\signtool.exe' |
  Sort-Object FullName | Select-Object -Last 1
if (-not $ferramenta) { throw 'signtool.exe não encontrado' }
foreach ($a in $Arquivos) {
  & $ferramenta.FullName sign /sha1 $env:DIGITAL /fd SHA256 /tr http://timestamp.digicert.com /td SHA256 /q $a.FullName
  if ($LASTEXITCODE -ne 0) { throw "Falha ao assinar $($a.Name)" }
}
