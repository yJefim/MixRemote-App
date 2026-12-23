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
  try { Foto 'falha' } catch { Write-Host "Sem foto: $_" }
  throw "FALHOU: $nome"
}
# O programa é de janela: a saída só aparece redirecionada para arquivo.
function Cliente([string[]]$argumentos) {
  $s = Join-Path $env:RUNNER_TEMP 'saida.txt'
  $p = Start-Process $exe -ArgumentList $argumentos -RedirectStandardOutput $s -PassThru
  if (-not $p.WaitForExit(60000)) { $p.Kill(); throw "Sem resposta: $($argumentos[0])" }
  "$(Get-Content $s -Raw)".Trim()
}
# Resumo da chave do computador, guardada pelo serviço. O painel e o servidor de IDs reconhecem o computador por ela.
function Identidade {
  $c = Get-Content "$env:windir\ServiceProfiles\LocalService\AppData\Roaming\MixRemoteCliente\config\MixRemoteCliente.toml" -Raw
  if ($c -notmatch '(?s)key_pair\s*=\s*\[.*?\]\s*,\s*\[.*?\]') { throw 'Sem chave na configuração do serviço' }
  $h = [Security.Cryptography.SHA256]::Create().ComputeHash([Text.Encoding]::UTF8.GetBytes(($Matches[0] -replace '\s', '')))
  [BitConverter]::ToString($h, 0, 6)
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

# Código do autenticador, como o aplicativo do celular mostra.
function Codigo($segredo) { node servidor\painel\testes\cofre.mjs codigo $segredo }
# Primeiro acesso: o painel devolve o segredo, e a entrada termina com o código.
function PrimeiroAcesso($usuario, $senha, $r) {
  Conferir "o painel pede o autenticador ($usuario)" ($r.falta -eq 'cadastro' -and $r.segredo)
  Write-Host "::add-mask::$($r.segredo)"
  Painel 'entrar' @{ usuario = $usuario; senha = $senha; codigo = (Codigo $r.segredo) }
}
function Tecnico($chave, $pedido) { ($pedido | ConvertTo-Json -Compress -Depth 4 | node servidor\painel\testes\cofre.mjs $chave | ConvertFrom-Json).v }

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
    $velho = (Get-Process hbbr).Id
    Stop-Process -Id $velho -Force
    # O pedido é repetido: o Windows ignora o primeiro se ainda não percebeu que a tarefa parou.
    Esperar 'hbbr volta a ligar' 30 {
      Start-ScheduledTask -TaskName 'MixRemote Servidor hbbr' -ErrorAction SilentlyContinue
      Get-Process hbbr -ErrorAction SilentlyContinue | Where-Object Id -ne $velho
    } | Out-Null
  }
  'cliente' {
    $inst = (Get-Item 'servidor\prontos para instalar\MixRemoteCliente--*.exe').FullName
    Start-Process $inst -ArgumentList '--silent-install'
    Esperar 'Cliente instalado' 120 { (Test-Path $exe) -and (Get-Service MixRemoteCliente -ErrorAction SilentlyContinue).Status -eq 'Running' } | Out-Null
    Start-Sleep 10
    Conferir 'não instala o RustDesk oficial' (-not (Test-Path "$env:ProgramFiles\RustDesk"))
    $chave = (Get-Content "$dados\id_ed25519.pub" -Raw).Trim()
    Conferir 'servidor lido do nome do arquivo' ((Cliente '--option', 'key') -eq $chave)
    Conferir 'chave do servidor gravada na instalação' (@(Get-ItemProperty 'HKLM:\Software\MixRemoteCliente\InstallState\*', 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\MixRemoteCliente' -ErrorAction SilentlyContinue).ChaveServidor -contains $chave)
    $senha = 'T' + [guid]::NewGuid().ToString('N').Substring(0, 15)
    Write-Host "::add-mask::$senha"
    Conferir 'senha permanente aceita' ((Cliente '--password', $senha) -match 'Done')
    $id = Esperar 'Cliente tem ID' 40 { $i = Cliente '--get-id'; if ($i -match '^\d{6,}$') { $i } }
    Conferir 'gravação de tela desligada' ((Cliente '--option', 'enable-record-session') -eq 'N')
    # Atualizar por cima, como na empresa: a pessoa abre o arquivo novo, que cria a configuração do usuário dela, e instala.
    $antes = Identidade
    Start-Process $inst; Start-Sleep 25
    Foto 'arquivo'
    Get-Process | Where-Object { $_.ProcessName -like 'MixRemoteCliente*' -and $_.MainWindowHandle -ne 0 } | ForEach-Object { $_.CloseMainWindow() | Out-Null }
    Start-Sleep 5
    Conferir 'o arquivo aberto criou a configuração do usuário' (Test-Path "$env:APPDATA\MixRemoteCliente\config\MixRemoteCliente.toml")
    $servico = (Get-CimInstance Win32_Service -Filter "Name='MixRemoteCliente'").ProcessId
    # A versão nova é sempre mais recente que a configuração criada pela anterior.
    (Get-Item $inst).LastWriteTime = Get-Date
    Start-Process $inst -ArgumentList '--silent-install'
    Esperar 'instalado de novo por cima' 120 { $p = (Get-CimInstance Win32_Service -Filter "Name='MixRemoteCliente'").ProcessId; $p -and $p -ne $servico } | Out-Null
    Start-Sleep 20
    Conferir 'atualizar mantém o ID' ((Cliente '--get-id') -eq $id)
    Conferir 'atualizar mantém a chave do computador' ((Identidade) -eq $antes)
    Restart-Service MixRemoteCliente -Force; Start-Sleep 15
    Conferir 'fechar e abrir mantém o ID e a chave' ((Cliente '--get-id') -eq $id -and (Identidade) -eq $antes)
    Start-Process $exe; Start-Sleep 12
    Foto 'cliente'
    # O Cliente se cadastra sozinho; a empresa é escolhida no painel e chega ao técnico.
    $senhaPainel = [guid]::NewGuid().ToString('N')
    Write-Host "::add-mask::$senhaPainel"
    $r = Painel 'criar' @{ nome = 'Administrador de teste'; usuario = 'teste'; senha = $senhaPainel }
    PrimeiroAcesso 'teste' $senhaPainel $r | Out-Null
    # Confirma este computador até a madrugada, para as próximas etapas.
    $aparelho = $sessao.Cookies.GetCookies('http://localhost:21114/adm')['mix-aparelho'].Value
    Conferir 'entrada confirmada com o código' $aparelho
    Write-Host "::add-mask::$aparelho"
    Esperar 'Cliente apareceu sozinho no painel' 60 { (Painel 'tudo').computadores | Where-Object { $_.id -eq $id -and $_.ligado } } | Out-Null
    # O hbbs, nesta mesma máquina, também usa a 21118: vale só o que o Cliente abriu.
    $portas = Get-NetTCPConnection -State Listen -ErrorAction SilentlyContinue | Where-Object { $_.LocalAddress -notin '127.0.0.1', '::1' -and $_.OwningProcess -in (Get-Process MixRemoteCliente).Id }
    Conferir "Cliente não abre porta para a rede ($($portas.LocalPort -join ', '))" (-not $portas)
    $medida = Esperar 'desempenho do computador no painel' 60 { ((Painel 'tudo').computadores | Where-Object { $_.id -eq $id -and $null -ne $_.desempenho.cpu.uso }).desempenho }
    $medida | ConvertTo-Json -Depth 6
    Conferir 'avisos do Cliente chegam cifrados e assinados' ((Painel 'tudo').computadores | Where-Object id -eq $id).cifrado
    Conferir 'processador, memória e disco informados' ($medida.cpu.modelo -and $medida.memoria.total -gt 0 -and ($medida.discos.volumes | Where-Object letra -eq 'C'))
    foreach ($n in 'Padaria Exemplo', 'Clinica Modelo', 'Mercado Teste') { Painel 'empresa' @{ nome = $n } | Out-Null }
    $empresa = ((Painel 'tudo').empresas | Where-Object nome -eq 'Padaria Exemplo').id
    Painel 'computador' @{ id = $id; apelido = 'Caixa 02'; empresa = $empresa } | Out-Null
    # Trocar o ID pelo painel. O primeiro número já é de outro computador no servidor de IDs, que recusa.
    function Pc($n) { (Painel 'tudo').computadores | Where-Object id -eq $n }
    node servidor\painel\testes\ocupar-id.mjs 450000701
    Painel 'computador-id' @{ id = $id; novo = '450000701' } | Out-Null
    $motivo = Esperar 'ID de outro computador é recusado' 120 { (Pc $id).troca.erro }
    Conferir "o painel diz o motivo ($motivo)" ($motivo -match 'pertence a outro')
    Conferir 'e o ID anterior continua' ((Cliente '--get-id') -eq $id)
    Esperar 'Cliente ligado antes da troca' 60 { (Pc $id).ligado } | Out-Null
    Painel 'computador-id' @{ id = $id; novo = '450000702' } | Out-Null
    $trocado = Esperar 'ID trocado pelo painel' 120 { Pc '450000702' }
    Conferir 'a troca chegou ao computador' ((Cliente '--get-id') -eq '450000702')
    Conferir 'nome e empresa continuam depois da troca' ($trocado.apelido -eq 'Caixa 02' -and $trocado.empresa -eq $empresa -and -not (Pc $id))
    $id = '450000702'
    Restart-Service MixRemoteCliente -Force; Start-Sleep 15
    Conferir 'reiniciar mantém o ID trocado' ((Cliente '--get-id') -eq $id)
    $perfil = ((Painel 'tudo').perfis | Where-Object conectar | Select-Object -First 1).id
    Painel 'usuario' @{ nome = 'Lucas Teste'; usuario = 'lucas'; senha = $senhaPainel; perfil = $perfil } | Out-Null
    $rede = ((Get-Content servidor\configuracao-dos-programas.txt)[0] -split ': ')[1]
    $fora = try { (Invoke-WebRequest "http://${rede}:21114/" -UseBasicParsing).StatusCode } catch { [int]$_.Exception.Response.StatusCode }
    Conferir 'administração não abre pelo endereço da rede' ($fora -eq 403)
    @{ id = $id; senha = $senha; chave = $chave; painel = $senhaPainel; aparelho = $aparelho } | ConvertTo-Json | Set-Content $estado
  }
  'tecnico' {
    $e = Get-Content $estado -Raw | ConvertFrom-Json
    Get-Process MixRemoteCliente | Where-Object MainWindowHandle -ne 0 | ForEach-Object { $_.CloseMainWindow() | Out-Null }
    Conferir 'cópia diária do cadastro' (Test-Path "$dados\copias\painel-*.db")
    $c = "$env:APPDATA\MixRemoteTecnico\config"
    New-Item -ItemType Directory $c -Force | Out-Null
    # O pedido vai cifrado com a chave do servidor, como o programa faz.
    $e2 = Tecnico $e.chave @{ acao = 'entrar'; corpo = @{ usuario = 'lucas'; senha = $e.painel } }
    Conferir 'só a senha não basta para o técnico' (-not $e2.token -and $e2.falta -eq 'cadastro')
    Write-Host "::add-mask::$($e2.segredo)"
    $e2 = Tecnico $e.chave @{ acao = 'entrar'; corpo = @{ usuario = 'lucas'; senha = $e.painel; codigo = (Codigo $e2.segredo) } }
    Conferir 'técnico entra com o código, em pedido cifrado' $e2.token
    Write-Host "::add-mask::$($e2.token)"
    $sessao.Cookies.Add((New-Object Net.Cookie 'mix-aparelho', $e.aparelho, '/adm', 'localhost'))
    Conferir 'computador confirmado entra sem código' ((Painel 'entrar' @{ usuario = 'teste'; senha = $e.painel }).nome)
    # O que o técnico cadastra chega ao painel. Excluir não existe para ele.
    $nova = Tecnico $e.chave @{ acao = 'empresa'; corpo = @{ nome = 'Farmacia do Tecnico' }; token = $e2.token }
    Conferir 'empresa cadastrada pelo técnico aparece no painel' ((Painel 'tudo').empresas | Where-Object id -eq $nova.id)
    Conferir 'técnico não exclui empresa' ((Tecnico $e.chave @{ acao = 'empresa-apagar'; corpo = @{ id = $nova.id }; token = $e2.token }).erro -and ((Painel 'tudo').empresas | Where-Object id -eq $nova.id))
    [IO.File]::WriteAllText("$c\MixRemoteTecnico_local.toml", "[options]`nmix-token = '$($e2.token)'`nuser_info = '{`"name`":`"lucas`",`"display_name`":`"Lucas Teste`"}'`n")
    # Sem nenhuma configuração: o servidor vem do nome do arquivo.
    $inst = (Get-Item 'servidor\prontos para instalar\MixRemoteTecnico--*.exe').FullName
    Start-Process $inst; Start-Sleep 30
    Foto 'tecnico'
    Conferir 'Técnico recebeu a lista do painel' ((Get-Content "$c\MixRemoteTecnico_local.toml" -Raw) -match 'mix-lista.*Padaria Exemplo')
    Start-Process $inst -ArgumentList '--connect', $e.id, '--password', $e.senha
    Start-Sleep 25
    Foto 'conectado'
    $cm = Esperar 'aviso de conexão aberto no Cliente' 30 { Get-CimInstance Win32_Process -Filter "Name='MixRemoteCliente.exe'" | Where-Object CommandLine -match '--cm' }
    function Computador { (Painel 'tudo').computadores | Where-Object id -eq $e.id }
    Esperar 'painel mostra o técnico conectado' 30 { (Computador).tecnico -eq 'Lucas Teste' } | Out-Null
    # Tira o Técnico da frente e reabre a janela de aviso do Cliente, que se minimiza sozinha em 3 segundos.
    $janela = Add-Type -Name Janela -PassThru -MemberDefinition '[DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int n); [DllImport("user32.dll")] public static extern bool EnumWindows(P p, IntPtr l); public delegate bool P(IntPtr h, IntPtr l); [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint id); [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h); public static void Mudar(uint q, int n) { EnumWindows((h, l) => { uint id; GetWindowThreadProcessId(h, out id); if (id == q && IsWindowVisible(h)) ShowWindow(h, n); return true; }, IntPtr.Zero); }' | Where-Object Name -eq 'Janela'
    Get-Process MixRemoteTecnico -ErrorAction SilentlyContinue | ForEach-Object { $janela::Mudar($_.Id, 6) }
    $cm | ForEach-Object { $janela::Mudar($_.ProcessId, 9) }
    Start-Sleep 4
    Foto 'aviso'
    # O serviço reinicia no meio do atendimento. O Técnico é fechado com ele parado: a janela aberta
    # tentaria voltar sozinha e se misturaria com a conexão nova.
    function FecharTecnico { Get-Process MixRemoteTecnico -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue; Start-Sleep 3 }
    Stop-Service MixRemoteCliente -Force
    FecharTecnico
    Start-Service MixRemoteCliente
    # "Ligado" ainda vale por 50 segundos depois do último aviso: só conta um aviso novo.
    $volta = (Painel 'tudo').agora
    Esperar 'Cliente volta ligado ao painel depois de reiniciar o serviço' 90 { $p = Computador; $p.ligado -and $p.visto -gt $volta -and -not $p.tecnico } | Out-Null
    Start-Process $inst -ArgumentList '--connect', $e.id, '--password', $e.senha
    Esperar 'Técnico conecta de novo com a mesma senha fixa' 90 { (Computador).tecnico -eq 'Lucas Teste' } | Out-Null
    # Serviços: o pedido sai do painel, o Cliente busca cifrado e executa.
    Start-Service Spooler
    $lista = Esperar 'painel recebe a lista de serviços' 60 { $r = Painel 'servicos' @{ id = $e.id }; if ($r.lista) { $r.lista } }
    Conferir 'serviço essencial marcado' (($lista | Where-Object nome -eq 'RpcSs').essencial)
    $antigo = (Get-CimInstance Win32_Service -Filter "Name='Spooler'").ProcessId
    Painel 'servico' @{ id = $e.id; servico = 'Spooler'; fazer = 'reiniciar' } | Out-Null
    $u = Esperar 'resultado do serviço no painel' 90 { $r = Painel 'servicos' @{ id = $e.id }; if ($r.ultima) { $r.ultima } }
    $novo = (Get-CimInstance Win32_Service -Filter "Name='Spooler'").ProcessId
    Conferir "Spooler reiniciado de verdade ($antigo para $novo): $($u.resultado)" ($u.certo -and $novo -and $novo -ne $antigo)
    $negado = try { Painel 'servico' @{ id = $e.id; servico = 'RpcSs'; fazer = 'parar' }; $false } catch { $true }
    Conferir 'serviço essencial recusado' $negado
    Conferir 'histórico guarda quem mudou o serviço' ((Painel 'acoes')[0].quem -eq 'Administrador de teste')
    Painel 'encerrar' @{ id = $e.id } | Out-Null
    Esperar 'painel encerra a sessão' 40 { $null -eq (Computador).tecnico } | Out-Null
    Foto 'encerrado'
    # Tipo 1 no histórico: sessão de arquivos, registrada pelo Cliente só depois de aceitar a senha.
    FecharTecnico
    Start-Process $inst -ArgumentList '--file-transfer', $e.id, '--password', $e.senha
    $arquivos = { (Painel 'historico') | Where-Object { $_.computador -eq $e.id -and $_.tipo -eq 1 -and $_.tecnico -eq 'Lucas Teste' -and -not $_.fim } }
    Esperar 'sessão de arquivos abre (nenhum arquivo é copiado neste teste)' 90 $arquivos | Out-Null
    Start-Sleep 15
    Foto 'arquivos'
    Conferir 'sessão de arquivos continua aberta (nenhum arquivo é copiado neste teste)' (& $arquivos)
    FecharTecnico
    $abertas = { @((Painel 'historico') | Where-Object { $_.computador -eq $e.id -and $_.tecnico -eq 'Lucas Teste' -and -not $_.fim }).Count }
    Esperar 'nenhuma sessão aberta' 60 { (& $abertas) -eq 0 } | Out-Null
    # Quem tem o ID e a senha certa, mas não passa pelo servidor: o Técnico de uma versão anterior à autorização.
    $antes = @(Painel 'historico').Count
    $antigo = Join-Path $env:RUNNER_TEMP 'antigo'
    gh release download beta-0.8.0 -R $env:GITHUB_REPOSITORY -p 'MixRemoteTecnico-*.exe' -D $antigo
    $velho = Join-Path $antigo (Split-Path $inst -Leaf)
    Get-ChildItem $antigo -Filter *.exe | Move-Item -Destination $velho
    Start-Process $velho -ArgumentList '--connect', $e.id, '--password', $e.senha
    Start-Sleep 30
    Foto 'recusado'
    Conferir 'ID e senha certos, sem autorização, não entram' (@(Painel 'historico').Count -eq $antes)
    FecharTecnico
    # Dez sessões do mesmo técnico ao mesmo tempo. Só há um Cliente nesta máquina: cada endereço local conta como outro computador para o Técnico.
    Start-Process $inst; Start-Sleep 12
    1..10 | ForEach-Object { Start-Process $inst -ArgumentList '--connect', "$($e.id)@127.0.0.$($_):21116?key=$([uri]::EscapeDataString($e.chave))&password=$($e.senha)"; Start-Sleep 4 }
    Esperar 'dez conexões ao mesmo tempo' 120 { (& $abertas) -eq 10 } | Out-Null
    Start-Sleep 60
    Foto 'dez'
    Conferir "dez conexões continuam abertas depois de um minuto ($(& $abertas))" ((& $abertas) -eq 10)
    # Corte: tudo cai sem ninguém mexer no computador do técnico.
    $lucas = ((Painel 'tudo').usuarios | Where-Object usuario -eq 'lucas').id
    Painel 'usuario-cortar' @{ id = $lucas } | Out-Null
    Esperar 'cortar o acesso derruba as dez conexões' 30 { (& $abertas) -eq 0 } | Out-Null
    Start-Sleep 20
    Conferir 'e nenhuma volta' ((& $abertas) -eq 0)
    Foto 'cortado'
  }
  'remover' {
    $antes = (Get-Content "$dados\id_ed25519.pub" -Raw)
    ./servidor/instalar.ps1 -Endereco 'servidor.exemplo.invalid' | Out-Null
    Conferir 'reinstalar mantém a chave' ((Get-Content "$dados\id_ed25519.pub" -Raw) -eq $antes)
    $nova = & "$env:ProgramFiles\MixRemote Servidor\mixremote-painel.exe" "$dados\painel.db" nova-senha | Out-String
    $nova = [regex]::Match($nova, 'senha: (\w{14})').Groups[1].Value
    Write-Host "::add-mask::$nova"
    Conferir 'senha esquecida do administrador trocada' ((Painel 'entrar' @{ usuario = 'teste'; senha = $nova }).falta -eq 'cadastro')
    ./servidor/instalar.ps1 -Remover
    Conferir 'servidor removido' (-not (Get-Process hbbs, hbbr, mixremote-painel -ErrorAction SilentlyContinue) -and -not (Get-ScheduledTask 'MixRemote Servidor*' -ErrorAction SilentlyContinue))
  }
  'registros' {
    Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'MixRemote|hbb' } | ForEach-Object { "$($_.Name) $($_.CommandLine)" -replace '(--password\s+|password=)\S+', '$1***' }
    Get-ChildItem "$env:APPDATA\MixRemoteTecnico\log", "$env:APPDATA\MixRemoteCliente\log", "$env:SystemRoot\ServiceProfiles\LocalService\AppData\Roaming\MixRemoteCliente\log" -Recurse -Filter *.log -ErrorAction SilentlyContinue |
      ForEach-Object { "== $($_.FullName)"; Get-Content $_.FullName -Tail 40 }
  }
}
