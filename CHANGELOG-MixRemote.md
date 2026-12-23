# Histórico de versões do MixRemote

Cada commit nosso informa a versão. O histórico anterior é do RustDesk.

## beta 0.13.0 (23/12/2026)

- **CNPJ e servidor da empresa:** campos novos no cadastro, no painel e no Técnico. O CNPJ é conferido (aceita o formato novo, com letras) e não se repete entre empresas.
- **Busca:** a tela Empresas acha pelo nome, CNPJ (com ou sem pontos), servidor, observação e pelos computadores da empresa. Na Visão geral e no Técnico, o CNPJ e o servidor trazem também os computadores daquela empresa.
- Atualize o servidor primeiro e depois os Técnicos. Os Clientes da beta 0.12.0 continuam servindo.

## beta 0.12.0 (23/12/2026)

- **Mudar o ID pelo painel:** botão novo no detalhe do computador. O número muda também no MixRemote Cliente, e o nome, a empresa e o histórico continuam. Um número que já é de outro computador é recusado, e o anterior fica. O computador precisa estar ligado, sem técnico conectado e com o Cliente desta versão.
- **Excluir pelo painel:** o computador sai do painel e da lista dos técnicos e não volta sozinho. Para trazer de volta, use Adicionar pelo ID.
- **ID que muda sem o painel pedir:** o cadastro agora acompanha o computador, que é reconhecido pela chave dele. Antes ele aparecia como novo, sem empresa.
- **Técnico em cartões:** os computadores aparecem em quadrados, como no painel.
- **Cliente:** quem abre o arquivo de instalação com o programa já instalado vê "O MixRemote já está instalado" e o botão para abrir ou atualizar, em vez de "Sem contato com o servidor".
- **Painel:** os ícones novos aparecem logo depois de atualizar.
- Atualize o servidor primeiro e depois os Técnicos e os Clientes.

## beta 0.11.0 (23/12/2026)

- **Cadastro pelo técnico:** botões **Nova empresa**, **Editar empresa** e **Novo computador** no MixRemote Técnico. O que ele grava aparece no painel e para os outros técnicos em até 10 segundos. Excluir empresa ou computador continua só no painel.
- **Perfis:** a permissão se chama "Cadastrar e editar empresas e computadores". O perfil Técnico passa a ter essa permissão ao atualizar; o administrador pode desligar.
- Atualize o servidor primeiro e depois os Técnicos. Os Clientes podem esperar.
- **ID fixo:** por precaução, instalar por cima nunca substitui a identidade que o serviço já tem. No teste em Windows, atualizar e reiniciar já mantinham o ID e a chave; agora isso não depende mais da data dos arquivos.

## beta 0.10.1 (23/12/2026)

- **Serviços:** ao reiniciar, a tela mostra só "Feito.", sem citar os outros serviços que o Windows reiniciou junto. Eles continuam no histórico. Ao parar, continuam citados, porque ficam desligados.
- **Painel:** os computadores aparecem em cartões, com o sistema, o nome, a empresa, o ID e a situação. Cinza é quem está desligado. O IP e o último sinal ficam no detalhe, ao clicar.
- Muda só o servidor: o Técnico e o Cliente da beta 0.10.0 continuam servindo.

## beta 0.10.0 (22/12/2026)

- **Inclui a beta 0.9.0**, que não saiu separada: avisos do Cliente cifrados e assinados, e as correções da revisão de segurança dos serviços e do autenticador.
- **Autorização por conexão:** ID e senha fixa não bastam mais. A cada conexão, o servidor confere se o técnico entrou com o código do dia, se está ativo e se o perfil dele vê aquela empresa. A autorização vale uma vez, só para aquele computador e por um minuto. O Cliente recusa o resto antes de olhar a senha.
- **Código do autenticador todo dia:** é pedido uma vez, para começar o dia, e vale até as 4 horas da manhã seguinte. Vale para técnicos e administrador.
- **Cortar acesso:** botão novo em Técnicos. Derruba em poucos segundos as conexões abertas daquela pessoa e recusa novas. Desativar, apagar ou trocar o perfil tem o mesmo efeito nas empresas que ela deixa de ver.
- **Senhas lembradas:** ficam cifradas pelo Windows para o usuário do técnico e são apagadas em Sair.
- **Copiar e colar:** começa desligado em cada conexão. O técnico liga na barra da conexão quando precisar.
- **Conexão esquecida:** sem mouse nem teclado por uma hora, termina sozinha.
- **Nome do técnico:** o que o cliente vê e o que fica no histórico vêm do cadastro, e não do programa.
- **Ordem da atualização:** servidor, depois os Técnicos e por último os Clientes. O Cliente novo recusa o Técnico antigo.

## beta 0.9.0 (22/12/2026, saiu junto com a 0.10.0)

- **Avisos do Cliente cifrados e assinados:** nome do computador, usuário, desempenho, conexões e serviços não passam mais abertos na rede. Cada computador assina com a própria chave: outro aparelho não fala em nome dele, e um aviso gravado não vale de novo.
- **Menos dados:** nomes de arquivos transferidos e alarmes do RustDesk não saem mais do computador do cliente.
- **Painel:** avisa quando um computador ainda usa um Cliente antigo, sem cifra.
- **Serviços, depois da revisão de segurança:** um pedido gravado na rede não vale de novo, nem depois de reiniciar o painel; o Cliente só obedece à chave do servidor gravada na instalação, que só um administrador do Windows muda; um serviço que demora a parar, ou está desativado, não fica mais parado sem aviso; internet móvel e rede cabeada autenticada entram na lista de essenciais; serviço pausado pode ser reiniciado.
- **Autenticador, depois da revisão:** cada tela de cadastro gera um segredo novo, e repetir uma entrada gravada não zera mais a contagem de erros.
- **Ordem da atualização:** o servidor primeiro, depois os Clientes. Um Cliente novo não funciona com o servidor antigo.

## beta 0.8.0 (22/12/2026)

- **Serviços do Windows:** aba nova no detalhe do computador, no painel e no Técnico, com busca e situação de cada serviço. Quem tem a permissão no perfil inicia, para ou reinicia um deles, sempre com confirmação. O perfil Supervisor já vem com ela.
- **Proteção:** serviços essenciais do Windows, da rede, do antivírus do Windows e o próprio MixRemote não podem ser parados. O pedido só vale se vier do nosso servidor e é cancelado se o computador não responder em 60 segundos.
- **Histórico:** mostra quem mudou cada serviço, em qual computador e o resultado.
- **Aceite da instalação:** cita o desempenho e os serviços. Precisa do MixRemote Cliente desta versão.
- **Painel:** os ícones não piscam mais quando a tela se atualiza.

## beta 0.7.0 (22/12/2026)

- **Código do autenticador:** técnicos e administrador entram com usuário, senha e um código de 6 números do Google Autenticador ou de outro aplicativo parecido. O código é pedido no primeiro acesso e de novo a cada 7 dias, em cada computador.
- **Celular perdido:** em Técnicos, o botão "Refazer autenticador" permite cadastrar outro. Para o administrador, use `nova-senha.bat`.
- Todos entram de novo depois da atualização, e o MixRemote Técnico precisa ser atualizado junto com o servidor.

## beta 0.6.0 (22/12/2026)

- **Perfis de acesso:** no painel, cada perfil define quais empresas o técnico vê, se ele conecta e se muda nome e empresa. O servidor confere a cada pedido. Quem já era técnico entra no perfil Técnico, que vê todas as empresas e conecta.
- **Desempenho:** o detalhe do computador ganha uma aba com modelo e uso do processador, da memória e de cada disco, no painel e no Técnico. Precisa do MixRemote Cliente desta versão.
- **Técnico:** quem tem permissão muda o nome e a empresa do computador na própria tela.
- **Segurança do Cliente:** o painel não muda mais opções do programa; a atualização automática, que baixaria o RustDesk original, fica desligada; terminal, túnel, câmera, impressora e busca na rede ficam desligados; o acesso pelo IP, sem criptografia, fecha quando há servidor configurado.
- **Segurança do Técnico:** a conexão é recusada quando não dá para confirmar o computador do outro lado; a lista do painel só aceita IDs; a senha do painel não sai sem servidor configurado.
- **Conversa cifrada:** senha, código de acesso e lista do técnico vão cifrados com a chave do servidor, e a resposta de um servidor falso é recusada. **O servidor e o Técnico precisam ser atualizados juntos**, e todos os técnicos entram de novo.
- **Sem servidor público:** o Cliente sem servidor configurado não se registra mais no servidor público do RustDesk.
- **Segurança do servidor:** trocar a senha derruba também uma entrada em andamento; cada aparelho da rede tem limite de conexões com o painel; computadores sem empresa não escondem mais o histórico.

## beta 0.5.1 (22/12/2026)

- **Abas:** com muitas empresas, a roda do mouse anda na linha de abas e a aba aberta sempre aparece. Cada técnico tem as suas abas, mesmo no mesmo computador, e cada aba guarda a sua rolagem.
- **Aba da empresa:** a tabela mostra só o IP, sem repetir o nome da empresa.
- **Painel:** a atualização automática não tira mais o foco nem volta a página ao topo; o detalhe do computador acompanha a lista longa; uso pelo teclado e em telas estreitas corrigido.
- **Segurança:** o limite de cinco erros de senha vale também para pedidos simultâneos; há um teto de conexões registradas por computador; a instalação refaz todas as permissões da pasta da chave; a publicação só aceita o que sai do nosso `main`.
- **Cópia diária:** não guarda mais as entradas abertas.
- **Teste em Windows:** confere a volta do Cliente no meio do atendimento e a abertura da sessão de arquivos.

## beta 0.5.0 (22/12/2026)

- **Empresas em abas**, no Técnico e no painel: clicar em uma empresa abre a aba dela, só com os computadores dela. As abas abertas voltam na próxima vez.
- **Visão geral** do Técnico mostra um cartão por empresa, com quantos computadores estão online.
- **Painel:** botão "Adicionar computadores" dentro da empresa, para marcar vários de uma vez.
- **Programas já configurados:** o instalador do servidor cria cópias do Cliente e do Técnico que já sabem o endereço e a chave pública. Não é mais preciso preencher nada, nem na instalação silenciosa.
- **Técnico:** botão "Atualizar" quando há uma versão mais nova que a instalada.
- **Servidor:** cópia diária do cadastro, troca da senha esquecida do administrador e ícone próprio.

## beta 0.4.0 (22/12/2026)

- **Painel administrativo** novo, em `servidor/painel/`: cadastro de empresas, computadores e técnicos, histórico de conexões e botão para encerrar uma sessão. Instala junto com o servidor e só abre no computador dele.
- **MixRemote Técnico** com tela nova: as empresas do painel aparecem no menu, com busca, situação de cada computador, recentes, favoritos e conexão pelo ID. O técnico entra com o usuário criado no painel.
- **MixRemote Cliente** com tela nova: ID, senha temporária e permissões. Depois de instalado, o computador aparece sozinho no painel.
- A janela de aviso do Cliente mostra o nome do técnico que entrou.
- O teste automático em Windows confere também o painel. Só o que passa no teste é publicado para baixar.

## beta 0.3.1 (22/12/2026)

- O teste em Windows não é mais interrompido pela geração dos programas.

## beta 0.3.0 (22/12/2026)

- Instalador do servidor próprio para Windows, em `servidor/`: baixa o servidor oficial do RustDesk, confere o arquivo, abre só as portas necessárias e liga junto com o Windows.
- Teste automático em Windows: servidor, Cliente e Técnico na mesma máquina.
- Os programas são os mesmos da beta 0.2.3.

## beta 0.2.3 (22/12/2026)

- Compila a biblioteca de tela virtual, que faltava para juntar os arquivos.
- A análise do Dart aceita o Flutter guardado em cache.

## beta 0.2.1 (22/12/2026)

- Inclui os PNGs da marca, que faltaram no envio anterior.

## beta 0.2.0 (22/12/2026)

- Recomeço mais simples: RustDesk 1.5.5 original com a marca da Mix Solução, em dois programas (Cliente só recebe, Técnico só conecta).
- Sai a ligação com o portal próprio. A versão anterior está no ramo `portal-proprio`.
- Conexão por IP na mesma rede liberada no Cliente enquanto não houver servidor próprio.
- Sem gravação da tela do cliente; aviso de conexão sempre visível.
- Ainda não testada em Windows.

## beta 0.1.2 (22/12/2026)

- Corrige o erro de Dart na tela de revogação do acesso.
- O aviso de conexão continua à frente das outras janelas sem tirar o foco de quem está digitando.
- Geração da prova reaproveita as dependências já compiladas.

## beta 0.1.1 (22/12/2026)

- Geração: a ponte entre Flutter e Rust fica guardada, instala só o necessário e troca de espelho quando o servidor de pacotes está lento.
- Geração: análise de todo o código Dart antes da etapa do Windows.

## beta 0.1.0 (22/12/2026)

- Primeira versão do MixRemote Técnico e do MixRemote Cliente, com base no RustDesk 1.5.5.
- Aceite único na instalação, senha de uso único liberada pelo portal e aviso visível durante o acesso.
- Sem gravação de tela, atualização automática e servidores públicos do RustDesk.
- Ainda não testada em Windows.
