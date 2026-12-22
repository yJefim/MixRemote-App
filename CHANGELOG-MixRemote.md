# Histórico de versões do MixRemote

Cada commit nosso informa a versão. O histórico anterior é do RustDesk.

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
