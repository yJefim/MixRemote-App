# Instala o servidor gratuito do RustDesk (hbbs e hbbr) neste computador, que precisa ficar sempre ligado.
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
$Partes = 'hbbs', 'hbbr'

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
  Write-Host 'Servidor removido.'
  Write-Host "A chave continua em $Dados. Sem ela, os programas já instalados deixam de reconhecer um servidor novo."
  return
}

# Primeiro endereço de uma placa ligada que tem saída para a rede.
$rede = Get-NetIPConfiguration | Where-Object { $_.IPv4DefaultGateway -and $_.NetAdapter.Status -eq 'Up' } | Select-Object -First 1
$local = $rede.IPv4Address | Select-Object -First 1 -ExpandProperty IPAddress
if (-not $Endereco) {
  Write-Host ''
  Write-Host "Endereço deste computador na rede: $local"
  $Endereco = Read-Host 'Aperte Enter para usar esse, ou digite o endereço de internet'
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
  foreach ($p in $Partes) { Copy-Item (Join-Path $temp "x86_64\$p.exe") $Pasta -Force }
} finally { Remove-Item $temp -Recurse -Force -ErrorAction SilentlyContinue }

# A pasta guarda a chave privada: só o sistema, os administradores e a conta do servidor entram.
icacls $Dados /inheritance:r /grant:r '*S-1-5-18:(OI)(CI)F' '*S-1-5-32-544:(OI)(CI)F' '*S-1-5-19:(OI)(CI)M' | Out-Null
if ($LASTEXITCODE -ne 0) { throw 'Não foi possível proteger a pasta da chave.' }

# Portas: 21115 a 21117 TCP e 21116 UDP. As de navegador (21118 e 21119) ficam fechadas.
$perfis = 'Domain', 'Private'
New-NetFirewallRule -DisplayName "$Nome hbbs TCP" -Program "$Pasta\hbbs.exe" -Direction Inbound -Action Allow -Protocol TCP -LocalPort 21115, 21116 -Profile $perfis | Out-Null
New-NetFirewallRule -DisplayName "$Nome hbbs UDP" -Program "$Pasta\hbbs.exe" -Direction Inbound -Action Allow -Protocol UDP -LocalPort 21116 -Profile $perfis | Out-Null
New-NetFirewallRule -DisplayName "$Nome hbbr TCP" -Program "$Pasta\hbbr.exe" -Direction Inbound -Action Allow -Protocol TCP -LocalPort 21117 -Profile $perfis | Out-Null

# Liga com o Windows, antes do login, em uma conta com poucos poderes. A repetição religa se parar.
$conta = New-ScheduledTaskPrincipal -UserId 'S-1-5-19' -LogonType ServiceAccount
$ajustes = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -StartWhenAvailable -MultipleInstances IgnoreNew -ExecutionTimeLimit ([TimeSpan]::Zero)
foreach ($p in $Partes) {
  # "-k _": só atende programas que tenham a chave pública deste servidor.
  $acao = New-ScheduledTaskAction -Execute "$Pasta\$p.exe" -Argument '-k _' -WorkingDirectory $Dados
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
foreach ($porta in 21115, 21116, 21117) {
  $limite = (Get-Date).AddSeconds(30)
  while (-not (Get-NetTCPConnection -State Listen -LocalPort $porta -ErrorAction SilentlyContinue)) {
    if ((Get-Date) -gt $limite) { throw "A porta $porta não abriu. Outro programa pode estar usando." }
    Start-Sleep -Milliseconds 500
  }
}

# Texto que o RustDesk entende em Configurações > Rede > importar configuração do servidor.
$chave = (Get-Content "$Dados\id_ed25519.pub" -Raw).Trim()
$json = [ordered]@{ host = $Endereco; relay = ''; api = ''; key = $chave } | ConvertTo-Json -Compress
$letras = [Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes($json)).Replace('+', '-').Replace('/', '_').ToCharArray()
[array]::Reverse($letras)
$config = -join $letras
$arquivo = Join-Path $PSScriptRoot 'configuracao-dos-programas.txt'
@("Servidor ID: $Endereco", "Chave (Key): $chave", '', 'Para importar de uma vez, copie a linha abaixo:', $config) | Set-Content $arquivo -Encoding UTF8
try { Set-Clipboard $config; $copiado = $true } catch { $copiado = $false }

Write-Host ''
Write-Host 'Servidor ligado.' -ForegroundColor Green
Write-Host "Servidor ID: $Endereco"
Write-Host "Chave (Key): $chave"
Write-Host "Os dados para os programas estão em $arquivo"
if ($copiado) { Write-Host 'A configuração já foi copiada: nos programas, abra Configurações > Rede > Servidor ID/Relay e use o botão de importar.' }
if ($rede -and (Get-NetConnectionProfile -InterfaceIndex $rede.InterfaceIndex -ErrorAction SilentlyContinue).NetworkCategory -eq 'Public') {
  Write-Warning 'Esta rede está marcada como Pública no Windows, e por isso o firewall bloqueia os outros computadores. Se for a rede da empresa, mude para Particular em Configurações > Rede e Internet.'
}
