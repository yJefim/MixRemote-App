# Usado só pelo workflow "Teste em Windows". Não rode no computador de ninguém: instala e remove programas.
param([ValidateSet('servidor', 'cliente', 'tecnico', 'remover', 'registros')][string]$Etapa)
$ErrorActionPreference = 'Stop'
if (-not $env:GITHUB_ACTIONS) { throw 'Este teste só roda no GitHub.' }
$exe = "$env:ProgramFiles\MixRemoteCliente\MixRemoteCliente.exe"
$dados = "$env:ProgramData\MixRemote Servidor"
$estado = Join-Path $env:RUNNER_TEMP 'estado.json'

function Conferir($nome, $certo) { if ($certo) { Write-Host "OK    $nome" } else { throw "FALHOU: $nome" } }
function Esperar($nome, $segundos, [scriptblock]$teste) {
  $fim = (Get-Date).AddSeconds($segundos)
  while ((Get-Date) -lt $fim) { $r = & $teste; if ($r) { Write-Host "OK    $nome"; return $r }; Start-Sleep 2 }
  throw "FALHOU: $nome"
}
# O programa é de janela: a saída só aparece redirecionada para arquivo.
function Cliente([string[]]$argumentos) {
  $s = Join-Path $env:RUNNER_TEMP 'saida.txt'
  $p = Start-Process $exe -ArgumentList $argumentos -RedirectStandardOutput $s -PassThru
  if (-not $p.WaitForExit(60000)) { $p.Kill(); throw "Sem resposta: $($argumentos[0])" }
  "$(Get-Content $s -Raw)".Trim()
}
function Foto($nome) {
  Add-Type -AssemblyName System.Windows.Forms, System.Drawing
  $t = [Windows.Forms.SystemInformation]::VirtualScreen
  $b = New-Object Drawing.Bitmap $t.Width, $t.Height
  $g = [Drawing.Graphics]::FromImage($b); $g.CopyFromScreen($t.Location, [Drawing.Point]::Empty, $t.Size)
  $m = New-Object IO.MemoryStream
  $b.Save($m, [Drawing.Imaging.ImageFormat]::Png)
  Write-Host "FOTO $nome $($t.Width)x$($t.Height)"
  $x = [Convert]::ToBase64String($m.ToArray())
  for ($i = 0; $i -lt $x.Length; $i += 4000) { Write-Host "F64 $nome $($x.Substring($i, [Math]::Min(4000, $x.Length - $i)))" }
  Write-Host "FIMFOTO $nome"
}

# Painel administrativo, como o navegador deste computador faz.
$sessao = New-Object Microsoft.PowerShell.Commands.WebRequestSession
function Painel($acao, $dados = @{}) {
  $c = [Text.Encoding]::UTF8.GetBytes(($dados | ConvertTo-Json -Compress))
  Invoke-RestMethod "http://localhost:21114/adm/$acao" -Method Post -Body $c -Headers @{ 'x-mixremote' = '1' } -WebSession $sessao
}

switch ($Etapa) {
  'servidor' {
    foreach ($p in 'hbbs', 'hbbr', 'mixremote-painel') {
      Conferir "$p ligado" (Get-Process $p)
      $dono = (Get-CimInstance Win32_Process -Filter "Name='$p.exe'" | Invoke-CimMethod -MethodName GetOwner).User
      Conferir "$p em conta limitada ($dono)" ($dono -eq 'LOCAL SERVICE')
    }
    Conferir 'porta UDP 21116' (Get-NetUDPEndpoint -LocalPort 21116)
    Conferir 'regras do firewall' (@(Get-NetFirewallRule -DisplayName 'MixRemote Servidor*').Count -eq 4)
    $quem = (Get-Acl $dados).Access.IdentityReference.Value | Sort-Object -Unique
    Conferir "chave protegida ($($quem -join ', '))" (-not ($quem -match 'Users|Everyone'))
    Stop-Process -Name hbbr -Force
    Start-ScheduledTask -TaskName 'MixRemote Servidor hbbr'
    Esperar 'hbbr volta a ligar' 20 { Get-Process hbbr -ErrorAction SilentlyContinue } | Out-Null
  }
  'cliente' {
    $inst = (Get-Item 'servidor\prontos para instalar\MixRemoteCliente--*.exe').FullName
    Start-Process $inst -ArgumentList '--silent-install'
    Esperar 'Cliente instalado' 120 { (Test-Path $exe) -and (Get-Service MixRemoteCliente -ErrorAction SilentlyContinue).Status -eq 'Running' } | Out-Null
    Start-Sleep 10
    Conferir 'não instala o RustDesk oficial' (-not (Test-Path "$env:ProgramFiles\RustDesk"))
    $chave = (Get-Content "$dados\id_ed25519.pub" -Raw).Trim()
    Conferir 'servidor lido do nome do arquivo' ((Cliente '--option', 'key') -eq $chave)
    $senha = 'T' + [guid]::NewGuid().ToString('N').Substring(0, 15)
    Write-Host "::add-mask::$senha"
    Conferir 'senha permanente aceita' ((Cliente '--password', $senha) -match 'Done')
    $id = Esperar 'Cliente tem ID' 40 { $i = Cliente '--get-id'; if ($i -match '^\d{6,}$') { $i } }
    Conferir 'gravação de tela desligada' ((Cliente '--option', 'enable-record-session') -eq 'N')
    Start-Process $exe; Start-Sleep 12
    Foto 'cliente'
    # O Cliente se cadastra sozinho; a empresa é escolhida no painel e chega ao técnico.
    $senhaPainel = [guid]::NewGuid().ToString('N')
    Write-Host "::add-mask::$senhaPainel"
    Painel 'criar' @{ nome = 'Administrador de teste'; usuario = 'teste'; senha = $senhaPainel } | Out-Null
    Esperar 'Cliente apareceu sozinho no painel' 60 { (Painel 'tudo').computadores | Where-Object { $_.id -eq $id -and $_.ligado } } | Out-Null
    foreach ($n in 'Padaria Exemplo', 'Clinica Modelo', 'Mercado Teste') { Painel 'empresa' @{ nome = $n } | Out-Null }
    $empresa = ((Painel 'tudo').empresas | Where-Object nome -eq 'Padaria Exemplo').id
    Painel 'computador' @{ id = $id; apelido = 'Caixa 02'; empresa = $empresa } | Out-Null
    Painel 'usuario' @{ nome = 'Lucas Teste'; usuario = 'lucas'; senha = $senhaPainel } | Out-Null
    $rede = (Get-NetIPConfiguration | Where-Object IPv4DefaultGateway | Select-Object -First 1).IPv4Address.IPAddress
    $fora = try { (Invoke-WebRequest "http://${rede}:21114/" -UseBasicParsing).StatusCode } catch { [int]$_.Exception.Response.StatusCode }
    Conferir 'administração não abre pelo endereço da rede' ($fora -eq 403)
    @{ id = $id; senha = $senha; chave = $chave; painel = $senhaPainel } | ConvertTo-Json | Set-Content $estado
  }
  'tecnico' {
    $e = Get-Content $estado -Raw | ConvertFrom-Json
    Get-Process MixRemoteCliente | Where-Object MainWindowHandle -ne 0 | ForEach-Object { $_.CloseMainWindow() | Out-Null }
    # O Cliente precisa voltar sozinho, com a mesma senha, quando o computador reinicia.
    Restart-Service MixRemoteCliente -Force
    Esperar 'Cliente volta depois de reiniciar o serviço' 60 { (Cliente '--get-id') -eq $e.id } | Out-Null
    Conferir 'cópia diária do cadastro' (Test-Path "$dados\copias\painel-*.db")
    $c = "$env:APPDATA\MixRemoteTecnico\config"
    New-Item -ItemType Directory $c -Force | Out-Null
    $e2 = Invoke-RestMethod 'http://localhost:21114/tec/entrar' -Method Post -Body (@{ usuario = 'lucas'; senha = $e.painel } | ConvertTo-Json)
    Write-Host "::add-mask::$($e2.token)"
    [IO.File]::WriteAllText("$c\MixRemoteTecnico_local.toml", "[options]`nmix-token = '$($e2.token)'`nuser_info = '{`"name`":`"lucas`",`"display_name`":`"Lucas Teste`"}'`n")
    # Sem nenhuma configuração: o servidor vem do nome do arquivo.
    $inst = (Get-Item 'servidor\prontos para instalar\MixRemoteTecnico--*.exe').FullName
    Start-Process $inst; Start-Sleep 30
    Foto 'tecnico'
    $antes = Get-Date
    Start-Process $inst -ArgumentList '--connect', $e.id, '--password', $e.senha
    Start-Sleep 25
    Foto 'conectado'
    $log = Get-ChildItem "$env:ProgramData", "$env:APPDATA", "$env:SystemRoot\ServiceProfiles\LocalService\AppData\Roaming" -Recurse -Filter '*.log' -ErrorAction SilentlyContinue |
      Where-Object { $_.FullName -match 'MixRemoteCliente' -and $_.LastWriteTime -gt $antes }
    $cm = Get-CimInstance Win32_Process -Filter "Name='MixRemoteCliente.exe'" | Where-Object CommandLine -match '--cm'
    Conferir 'aviso de conexão aberto no Cliente' $cm
    Painel 'entrar' @{ usuario = 'teste'; senha = $e.painel } | Out-Null
    $pc = (Painel 'tudo').computadores | Where-Object id -eq $e.id
    Conferir "painel mostra o técnico conectado ($($pc.tecnico))" ($pc.tecnico -eq 'Lucas Teste')
    # Tira o Técnico da frente para fotografar a janela de aviso do Cliente.
    $janela = Add-Type -Name Janela -PassThru -MemberDefinition '[DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int n); [DllImport("user32.dll")] public static extern bool EnumWindows(P p, IntPtr l); public delegate bool P(IntPtr h, IntPtr l); [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint id); [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h); public static void Minimizar(uint q) { EnumWindows((h, l) => { uint id; GetWindowThreadProcessId(h, out id); if (id == q && IsWindowVisible(h)) ShowWindow(h, 6); return true; }, IntPtr.Zero); }'
    Get-Process MixRemoteTecnico -ErrorAction SilentlyContinue | ForEach-Object { ($janela | Where-Object Name -eq 'Janela')::Minimizar($_.Id) }
    Start-Sleep 4
    Foto 'aviso'
    Painel 'encerrar' @{ id = $e.id } | Out-Null
    Esperar 'painel encerra a sessão' 40 { $null -eq ((Painel 'tudo').computadores | Where-Object id -eq $e.id).tecnico } | Out-Null
    Foto 'encerrado'
  }
  'remover' {
    $antes = (Get-Content "$dados\id_ed25519.pub" -Raw)
    ./servidor/instalar.ps1 -Endereco 'servidor.exemplo.invalid' | Out-Null
    Conferir 'reinstalar mantém a chave' ((Get-Content "$dados\id_ed25519.pub" -Raw) -eq $antes)
    $nova = & "$env:ProgramFiles\MixRemote Servidor\mixremote-painel.exe" "$dados\painel.db" nova-senha | Out-String
    $nova = [regex]::Match($nova, 'senha: (\w{14})').Groups[1].Value
    Write-Host "::add-mask::$nova"
    Conferir 'senha esquecida do administrador trocada' ((Painel 'entrar' @{ usuario = 'teste'; senha = $nova }) -ne $null)
    ./servidor/instalar.ps1 -Remover
    Conferir 'servidor removido' (-not (Get-Process hbbs, hbbr, mixremote-painel -ErrorAction SilentlyContinue) -and -not (Get-ScheduledTask 'MixRemote Servidor*' -ErrorAction SilentlyContinue))
  }
  'registros' {
    Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'MixRemote|hbb' } | ForEach-Object { "$($_.Name) $($_.CommandLine)" -replace '(--password\s+)\S+', '$1***' }
    Get-ChildItem "$env:APPDATA\MixRemoteTecnico\log", "$env:APPDATA\MixRemoteCliente\log", "$env:SystemRoot\ServiceProfiles\LocalService\AppData\Roaming\MixRemoteCliente\log" -Recurse -Filter *.log -ErrorAction SilentlyContinue |
      ForEach-Object { "== $($_.FullName)"; Get-Content $_.FullName -Tail 40 }
  }
}
