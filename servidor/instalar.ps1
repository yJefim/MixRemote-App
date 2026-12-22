# Instala neste computador, que precisa ficar sempre ligado, o servidor gratuito do RustDesk (hbbs e hbbr)
# e o painel administrativo do MixRemote (mixremote-painel.exe, que vem na mesma pasta deste arquivo).
# Uso: dois cliques em instalar.bat. Rodar de novo atualiza ou troca o endereço, sem mudar a chave.
param(
  # Endereço que os programas vão usar para achar este computador (IP ou nome).
  [string]$Endereco,
  [switch]$Remover
)
$ErrorActionPreference = 'Stop'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$ProgressPreference = 'SilentlyContinue'

$Versao = '1.1.16'
$Soma = 'B865A3A62FC8755B45480C508F1C4871C3338590408DDA8C58C7E9C373B7ADB0'
$Origem = "https://github.com/rustdesk/rustdesk-server/releases/download/$Versao/rustdesk-server-windows-x86_64-unsigned.zip"
$Pasta = Join-Path $env:ProgramFiles 'MixRemote Servidor'
$Dados = Join-Path $env:ProgramData 'MixRemote Servidor'
$Nome = 'MixRemote Servidor'
$Partes = 'hbbs', 'hbbr', 'mixremote-painel'
$Painel = Join-Path $PSScriptRoot 'mixremote-painel.exe'
$Atalhos = 'CommonDesktopDirectory', 'CommonPrograms' | ForEach-Object { Join-Path ([Environment]::GetFolderPath($_)) 'MixRemote Painel.url' }

$eu = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
if (-not $eu.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
  throw 'Abra pelo instalar.bat e aceite o pedido de administrador do Windows.'
}

function Parar {
  foreach ($p in $Partes) {
    Get-ScheduledTask -TaskName "$Nome $p" -ErrorAction SilentlyContinue | Unregister-ScheduledTask -Confirm:$false
    Get-Process $p -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$Pasta\*" } | Stop-Process -Force
  }
  Get-NetFirewallRule -DisplayName "$Nome*" -ErrorAction SilentlyContinue | Remove-NetFirewallRule
  Start-Sleep -Seconds 1
}

if ($Remover) {
  Parar
  if (Test-Path $Pasta) { Remove-Item $Pasta -Recurse -Force }
  Remove-Item $Atalhos -Force -ErrorAction SilentlyContinue
  Write-Host 'Servidor removido.'
  Write-Host "A chave e o cadastro do painel continuam em $Dados. Sem a chave, os programas já instalados deixam de reconhecer um servidor novo."
  return
}
if (-not (Test-Path $Painel)) { throw 'Falta o arquivo mixremote-painel.exe. Deixe-o na mesma pasta do instalar.bat.' }

# Primeiro endereço de uma placa ligada que tem saída para a rede.
# (Get-NetIPConfiguration falha quando duas placas têm o mesmo índice.)
$rede = Get-NetRoute -DestinationPrefix '0.0.0.0/0' -ErrorAction SilentlyContinue | Sort-Object { $_.RouteMetric + $_.InterfaceMetric } | Select-Object -First 1
$local = if ($rede) { Get-NetIPAddress -InterfaceIndex $rede.InterfaceIndex -AddressFamily IPv4 -ErrorAction SilentlyContinue | Select-Object -First 1 -ExpandProperty IPAddress }
if (-not $Endereco) {
  Write-Host ''
  Write-Host "Endereço deste computador na rede: $local"
  $Endereco = Read-Host 'Aperte Enter para usar esse, ou digite outro endereço'
  if (-not $Endereco) { $Endereco = $local }
}
$Endereco = "$Endereco".Trim()
if ($Endereco -notmatch '^[A-Za-z0-9.-]+$') { throw 'Endereço inválido. Use só o IP ou o nome, sem https:// e sem porta.' }

Write-Host "Baixando o servidor oficial do RustDesk $Versao..."
$temp = Join-Path $env:TEMP ('mixremote-' + [guid]::NewGuid())
New-Item -ItemType Directory $temp | Out-Null
try {
  $zip = Join-Path $temp 'servidor.zip'
  Invoke-WebRequest $Origem -OutFile $zip -UseBasicParsing
  if ((Get-FileHash $zip -Algorithm SHA256).Hash -ne $Soma) { throw 'O arquivo baixado não é o esperado. Nada foi instalado.' }
  Expand-Archive $zip $temp
  Parar
  New-Item -ItemType Directory $Pasta, $Dados -Force | Out-Null
  Copy-Item (Join-Path $temp 'x86_64\hbbs.exe'), (Join-Path $temp 'x86_64\hbbr.exe'), $Painel $Pasta -Force
} finally { Remove-Item $temp -Recurse -Force -ErrorAction SilentlyContinue }

# A pasta guarda a chave privada: só o sistema, os administradores e a conta do servidor entram.
# Troca o dono e todas as permissões, para não herdar as de quem tenha criado a pasta antes.
icacls $Dados /setowner '*S-1-5-32-544' /T /Q | Out-Null
if ($LASTEXITCODE -ne 0) { throw 'Não foi possível proteger a pasta da chave.' }
$acl = New-Object Security.AccessControl.DirectorySecurity
$acl.SetSecurityDescriptorSddlForm('O:BAG:BAD:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;0x1301bf;;;LS)')
Set-Acl $Dados $acl
if (Get-ChildItem $Dados -Force) {
  icacls "$Dados\*" /reset /T /Q | Out-Null
  if ($LASTEXITCODE -ne 0) { throw 'Não foi possível proteger a pasta da chave.' }
}

# Portas: 21115 a 21117 TCP e 21116 UDP. As de navegador (21118 e 21119) ficam fechadas.
# O painel (21114) não usa criptografia: só atende a rede local, e a administração só abre neste computador.
$perfis = 'Domain', 'Private'
New-NetFirewallRule -DisplayName "$Nome hbbs TCP" -Program "$Pasta\hbbs.exe" -Direction Inbound -Action Allow -Protocol TCP -LocalPort 21115, 21116 -Profile $perfis | Out-Null
New-NetFirewallRule -DisplayName "$Nome hbbs UDP" -Program "$Pasta\hbbs.exe" -Direction Inbound -Action Allow -Protocol UDP -LocalPort 21116 -Profile $perfis | Out-Null
New-NetFirewallRule -DisplayName "$Nome hbbr TCP" -Program "$Pasta\hbbr.exe" -Direction Inbound -Action Allow -Protocol TCP -LocalPort 21117 -Profile $perfis | Out-Null

New-NetFirewallRule -DisplayName "$Nome painel" -Program "$Pasta\mixremote-painel.exe" -Direction Inbound -Action Allow -Protocol TCP -LocalPort 21114 -RemoteAddress LocalSubnet -Profile $perfis | Out-Null

# Liga com o Windows, antes do login, em uma conta com poucos poderes. A repetição religa se parar.
$conta = New-ScheduledTaskPrincipal -UserId 'S-1-5-19' -LogonType ServiceAccount
$ajustes = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -StartWhenAvailable -MultipleInstances IgnoreNew -ExecutionTimeLimit ([TimeSpan]::Zero)
foreach ($p in $Partes) {
  # "-k _": só atende programas que tenham a chave pública deste servidor.
  $argumentos = if ($p -eq 'mixremote-painel') { 'painel.db 21114' } else { '-k _' }
  $acao = New-ScheduledTaskAction -Execute "$Pasta\$p.exe" -Argument $argumentos -WorkingDirectory $Dados
  $quando = (New-ScheduledTaskTrigger -AtStartup), (New-ScheduledTaskTrigger -Once -At (Get-Date) -RepetitionInterval (New-TimeSpan -Minutes 5))
  Register-ScheduledTask -TaskName "$Nome $p" -Action $acao -Trigger $quando -Principal $conta -Settings $ajustes -Force | Out-Null
  Start-ScheduledTask -TaskName "$Nome $p"
  # O hbbs cria a chave; o hbbr só começa depois dela.
  $limite = (Get-Date).AddSeconds(40)
  while (-not (Test-Path "$Dados\id_ed25519.pub")) {
    if ((Get-Date) -gt $limite) { throw "O $p não iniciou. Veja se o antivírus bloqueou $Pasta\$p.exe e mande a mensagem ao suporte." }
    Start-Sleep -Milliseconds 500
  }
}
foreach ($porta in 21114, 21115, 21116, 21117) {
  $limite = (Get-Date).AddSeconds(30)
  while (-not (Get-NetTCPConnection -State Listen -LocalPort $porta -ErrorAction SilentlyContinue)) {
    if ((Get-Date) -gt $limite) { throw "A porta $porta não abriu. Outro programa pode estar usando." }
    Start-Sleep -Milliseconds 500
  }
}

foreach ($a in $Atalhos) { "[InternetShortcut]`r`nURL=http://localhost:21114/`r`nIconFile=$Pasta\mixremote-painel.exe`r`nIconIndex=0" | Set-Content $a -Encoding ASCII }

# Texto que o RustDesk entende em Configurações > Rede > importar configuração do servidor.
$chave = (Get-Content "$Dados\id_ed25519.pub" -Raw).Trim()
$json = [ordered]@{ host = $Endereco; relay = ''; api = ''; key = $chave } | ConvertTo-Json -Compress
# Espaços no fim evitam o sinal de igual, para o texto também servir em nome de arquivo.
while ([Text.Encoding]::UTF8.GetByteCount($json) % 3) { $json += ' ' }
$letras = [Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes($json)).Replace('+', '-').Replace('/', '_').ToCharArray()
[array]::Reverse($letras)
$config = -join $letras
$arquivo = Join-Path $PSScriptRoot 'configuracao-dos-programas.txt'
@("Servidor ID: $Endereco", "Chave (Key): $chave", '', 'Para importar de uma vez, copie a linha abaixo:', $config) | Set-Content $arquivo -Encoding UTF8

# O programa lê o servidor no próprio nome do arquivo: estas cópias já saem configuradas.
$prontos = Join-Path $PSScriptRoot 'prontos para instalar'
$feitos = foreach ($v in 'MixRemoteCliente', 'MixRemoteTecnico') {
  $original = Get-ChildItem $PSScriptRoot, (Join-Path $PSScriptRoot '..\programas') -Filter "$v-*.exe" -ErrorAction SilentlyContinue |
    Where-Object Name -NotLike '*--*' | Sort-Object LastWriteTime | Select-Object -Last 1
  if ($original) {
    New-Item -ItemType Directory $prontos -Force | Out-Null
    Remove-Item (Join-Path $prontos "$v--*.exe") -Force -ErrorAction SilentlyContinue
    try { Copy-Item $original.FullName (Join-Path $prontos "$v--$config.exe") -Force -PassThru }
    catch { Write-Warning "O $v está aberto e não foi trocado. Feche o programa e abra o instalar.bat de novo." }
  }
}
try { Set-Clipboard $config; $copiado = $true } catch { $copiado = $false }

Write-Host ''
Write-Host 'Servidor ligado.' -ForegroundColor Green
Write-Host "Servidor ID: $Endereco"
Write-Host "Chave (Key): $chave"
Write-Host "Os dados para os programas estão em $arquivo"
if ($feitos) { Write-Host "Programas já com este servidor, prontos para instalar: $prontos" -ForegroundColor Green }
if ($copiado) { Write-Host 'A configuração já foi copiada: nos programas, abra Configurações > Rede > Servidor ID/Relay e use o botão de importar.' }
Write-Host ''
Write-Host 'Painel administrativo: http://localhost:21114 (atalho MixRemote Painel na área de trabalho)' -ForegroundColor Green
if ($rede -and (Get-NetConnectionProfile -InterfaceIndex $rede.InterfaceIndex -ErrorAction SilentlyContinue).NetworkCategory -eq 'Public') {
  Write-Warning 'Esta rede está marcada como Pública no Windows, e por isso o firewall bloqueia os outros computadores. Se for a rede da empresa, mude para Particular em Configurações > Rede e Internet.'
}
# Pelo Explorer, o navegador abre com o usuário comum, e não como administrador.
if (-not $env:GITHUB_ACTIONS) { Start-Process explorer.exe 'http://localhost:21114/' }
