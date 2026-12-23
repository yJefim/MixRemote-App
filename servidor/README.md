# Servidor e painel do MixRemote

Instala em um computador Windows, que precisa ficar sempre ligado:

| Parte | Porta | Para quê |
|---|---|---|
| hbbs e hbbr (RustDesk oficial 1.1.16) | 21115 a 21117 TCP, 21116 UDP | Achar os computadores e ligar um ao outro |
| Painel administrativo (`painel/`) | 21114 TCP, só rede local | Empresas, computadores, técnicos e histórico |

## Instalar ou atualizar

Deixe `instalar.bat`, `instalar.ps1` e `mixremote-painel.exe` na mesma pasta e abra o `instalar.bat`. Repetir a instalação mantém a chave e o cadastro.

Se os programas (`MixRemoteCliente-….exe` e `MixRemoteTecnico-….exe`) estiverem nessa pasta ou em `..\programas`, a instalação cria a pasta `prontos para instalar` com cópias que já levam o endereço e a chave pública do servidor no nome do arquivo. Não troque o nome dessas cópias.

O painel abre em `http://localhost:21114`, no próprio computador. O primeiro acesso cria o administrador.

## Cópia de segurança e senha esquecida

- Todo dia o painel guarda uma cópia do cadastro em `C:\ProgramData\MixRemote Servidor\copias` e mantém as 14 mais novas. Elas ficam no mesmo disco: copie a pasta para outro lugar de vez em quando.
- As cópias têm dados dos clientes e as senhas embaralhadas do administrador e dos técnicos. Quem foi desativado depois da cópia volta ativo: confira os técnicos. Guarde em um local protegido, de preferência com criptografia, e não mande por e-mail nem por mensagem. As entradas abertas não vão na cópia: depois de voltar uma, todos entram de novo.
- Para voltar uma cópia: em um terminal aberto como administrador, `instalar.bat -Remover`; troque o `painel.db` pela cópia (apague também `painel.db-wal` e `painel.db-shm`) e instale de novo.
- Esqueceu a senha do administrador: abra `nova-senha.bat` no computador do servidor. Ele mostra uma senha nova e pede para cadastrar o autenticador de novo.

## Como o painel recebe os dados

O Cliente já procura um painel na porta 21114 do servidor. Nenhum endereço a mais é configurado.

- `POST /api/cliente`: conversa cifrada e assinada do Cliente. `sinal` (está ligado e o desempenho; a cada 15 segundos, ou 3 durante uma conexão), `dados` (nome do computador, usuário, Windows, memória e versão), `conexao` (início e fim, até 20 abertas e 500 por dia em cada computador, ou 50 sem empresa), `buscar` e `resultado` (serviços do Windows).
- `POST /api/heartbeat`, `/api/sysinfo` e `/api/audit/conn`: os mesmos avisos, sem cifra, dos Clientes até a beta 0.8.0.
- `POST /tec/pedido`: pedidos do MixRemote Técnico (entrar, lista, computador, sair), cifrados dos dois lados.
- `/adm/*`: usados pela página do painel. Respondem só a este computador.

## Segurança

- Senhas guardadas com Argon2id; os códigos de entrada ficam no banco só como resumo.
- Todos digitam um código do autenticador (TOTP) no primeiro acesso e uma vez por dia, em cada computador. Vale até as 4 horas da manhã, no horário de Brasília. O mesmo código não vale duas vezes. A hora do servidor precisa estar certa. O segredo fica no `painel.db` e não vai para as cópias diárias: depois de voltar uma cópia, todos cadastram o aplicativo de novo.
- Cinco erros de senha ou de código bloqueiam por 15 minutos. O painel confere no máximo duas senhas ao mesmo tempo.
- O primeiro aviso de um computador fixa o identificador dele: outro programa não assume o lugar. Se o ID foi cadastrado à mão, vale quem avisar primeiro: confira o nome no Windows e, se for outro, remova e cadastre de novo.
- Cada aparelho da rede mantém no máximo 64 conexões com o painel, e a que fica 60 segundos parada é fechada.
- No histórico, os computadores sem empresa ocupam no máximo 100 das 500 linhas.
- Desativar um técnico corta o painel, mas não as senhas fixas que ele já sabe: troque as dos clientes que ele atendia.
- Computador novo fica sem empresa e não aparece para os técnicos até o administrador escolher.
- Os perfis de acesso são conferidos no servidor a cada pedido. Quem souber o ID e a senha fixa ainda conecta sem o painel, porque a ligação não passa por ele.
- Os pedidos do Técnico vão cifrados com a chave pública do servidor, que o programa já tem. Senha e lista não passam abertas na rede, e a resposta de um servidor falso é recusada. O Técnico anterior à beta 0.6.0 não entra mais.
- Mexer em serviços exige a permissão no perfil. O Cliente só aceita iniciar, parar e reiniciar, recusa parar os essenciais (Windows, rede, proteção e ele mesmo) e só obedece a quem tem a chave privada do servidor. Pedido não buscado em 60 segundos é cancelado. Tudo fica no histórico por um ano.
- Os avisos do Cliente vão cifrados para a chave do servidor e assinados com a chave do computador, a mesma do registro no hbbs. Depois do primeiro aviso assinado, o painel recusa os abertos, os de outra chave e os repetidos. Se um computador perder a configuração e continuar com o mesmo ID, ele aparece desligado: remova-o do painel para cadastrar de novo.
- Um pedido gravado na rede e mandado de novo é recusado, mesmo depois de reiniciar o painel. Isso vale para entrar, mudar o computador e mexer em serviços.
- A instalação com o programa pronto (nome com endereço e chave) grava a chave do servidor onde só um administrador do Windows muda. Se alguém trocar o servidor nas configurações do Cliente, ele para de obedecer a pedidos de serviço até ser instalado de novo. Sem o nome pronto, essa proteção não existe.
- Quem sabe a senha de um técnico que ainda não cadastrou o autenticador pode cadastrar o próprio celular. Faça o primeiro acesso logo depois de criar o técnico ou de refazer o autenticador.
- **Limite atual:** Clientes até a beta 0.8.0 ainda avisam sem cifra. O painel mostra quais são. A página do painel não usa HTTPS, mas só abre neste computador. O firewall continua liberando a porta 21114 só na rede local.
- Guarde uma cópia protegida de `id_ed25519` fora deste computador. Quem tiver essa chave se passa pelo servidor; quem a perder precisa reconfigurar todos os programas.
- O cadastro fica em `C:\ProgramData\MixRemote Servidor\painel.db`, protegido para administradores. Ele não vai para o GitHub.

## Desenvolver

```
cd servidor/painel
cargo build && node --test testes/painel.test.mjs
estilo/gerar.sh   # depois de mudar classes ou ícones da página
```

## Atualizar para a beta 0.10.0

Servidor primeiro, depois os Técnicos e por último os Clientes. O Cliente novo não funciona com o servidor antigo e recusa o Técnico antigo.
