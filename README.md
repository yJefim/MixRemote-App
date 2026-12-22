# MixRemote

Acesso remoto da equipe de suporte da Mix Solução aos computadores dos clientes, com autorização dada na instalação e aviso visível durante cada acesso.

Este repositório é uma versão modificada do [RustDesk](https://github.com/rustdesk/rustdesk) 1.5.5 (commit `36e587b`), modificada a partir de dezembro de 2026. Não é um produto oficial do RustDesk. O texto original está em [README-RustDesk.md](README-RustDesk.md).

| Programa | Quem usa | O que faz |
|---|---|---|
| MixRemote Cliente | Computadores dos clientes | Só recebe conexões, e só as liberadas pelo portal |
| MixRemote Técnico | Equipe da Mix Solução | Só inicia conexões, pelo link que o portal abre |

O portal é um projeto separado e não faz parte deste código.

## Como um acesso acontece

1. No portal, o técnico clica em **Conectar**. O portal confere a permissão e avisa o programa do cliente.
2. O programa do cliente sorteia uma senha de uso único, válida por 60 segundos, e a envia ao portal pela ligação criptografada.
3. O portal abre `mixremote://conectar?bilhete=...`. O programa do técnico troca o bilhete pela senha e conecta.
4. Iniciada a conexão, a senha deixa de valer. Não existe senha fixa.

Durante o acesso, uma janela mostra o nome do técnico e o botão **Encerrar acesso**. Ela não pode ser escondida nem minimizada. Em **Revogar acesso**, a pessoa retira a autorização na hora.

## O que mudou em relação ao RustDesk

- Nome, ícones, cores, pasta, serviço e tipo de link próprios, para conviver com um RustDesk já instalado.
- Tela inicial, termo de aceite, ativação por código e barra da sessão.
- Sem gravação de tela, tela de privacidade, bloqueio do teclado do cliente, câmera, terminal, túnel, som, impressora remota e inversão de lados.
- Sem servidores públicos, atualização automática e envio de dados ao RustDesk. O `custom.txt` e o servidor no nome do arquivo são ignorados.

O código novo fica em `libs/mixremote` (ligação com o portal, com testes), `src/mixremote.rs` (ponte com o RustDesk), `flutter/lib/mixremote`, `flutter/lib/desktop/widgets/mix_barra_sessao.dart` e `mixremote/` (marca e geração). No código original, as mudanças são pequenas: procure por `mixremote`, `isCustomClient` e `is_custom_client`. O submódulo `libs/hbb_common` não foi alterado.

Para trazer correções do RustDesk, junte a versão nova dele a este ramo e rode os testes. Os workflows originais estão em `.github/workflows-rustdesk`, desativados.

## Como gerar

Em **Actions > MixRemote > Run workflow**, ou criando uma tag `v*`. O resultado são dois arquivos: `MixRemoteTecnico-1.5.5-x64.exe` e `MixRemoteCliente-1.5.5-x64.exe`.

Configure antes, em **Settings > Secrets and variables > Actions**:

| Nome | Tipo | Conteúdo |
|---|---|---|
| `MIXREMOTE_PORTAL` | Variável | Endereço do portal, com `https://` e sem caminho |
| `MIXREMOTE_HBBS` | Variável | Endereço do servidor `hbbs` |
| `MIXREMOTE_CHAVE_HBBS` | Variável | Chave **pública** do `hbbs`: conteúdo de `id_ed25519.pub` |
| `MIXREMOTE_PFX_BASE64` | Segredo, opcional | Certificado de assinatura `.pfx` em base64 |
| `MIXREMOTE_PFX_SENHA` | Segredo, opcional | Senha do certificado |

Sem as três variáveis, a geração falha. Elas acompanham o programa e podem ser lidas por quem o tiver, sem dar acesso a nenhum computador. A chave privada do `hbbs` (`id_ed25519`) nunca sai do servidor.

Testes do módulo, em qualquer sistema com Rust 1.75 ou mais novo:

```sh
git submodule update --init
set -a; . mixremote/exemplo.env; set +a
cargo test --locked -p mixremote
```

## Segurança

Não envie para cá senhas, chaves privadas, certificados nem dados de clientes. O workflow procura segredos a cada envio; antes de enviar, rode também `gitleaks dir --redact .`.

## Licença

[GNU AGPL-3.0](LICENCE), a mesma do RustDesk. Copyright © Purslane Tech Pte. Ltd. e colaboradores do RustDesk; modificações da Mix Solução. Quem receber um dos programas tem direito a este código, e a tela **Sobre e licença** traz o link da versão exata.
