# MixRemote

Acesso remoto da equipe de suporte da Mix Solução. É uma versão modificada do [RustDesk](https://github.com/rustdesk/rustdesk) 1.5.5 (commit `36e587b`), modificada a partir de dezembro de 2026. Não é um produto oficial do RustDesk. O texto original está em [README-RustDesk.md](README-RustDesk.md).

| Programa | Quem usa | O que faz |
|---|---|---|
| MixRemote Cliente | Computadores dos clientes | Só recebe conexões |
| MixRemote Técnico | Equipe da Mix Solução | Só inicia conexões |

## Situação

Versão de teste. O motor, as telas e as funções são as do RustDesk. O que muda:

- Nome, logotipo, ícones, cores, pasta e serviço próprios, para conviver com um RustDesk já instalado.
- Dois programas separados: um só recebe, o outro só conecta.
- A senha basta para conectar: o aceite é dado na instalação.
- A tela do cliente não pode ser gravada pelo programa, e o aviso de conexão não pode ser escondido.

Todo o comportamento próprio está em [`src/marca.rs`](src/marca.rs). As outras diferenças no código original são uma chamada em `src/common.rs`, uma linha em `src/lib.rs` e as cores em `flutter/lib/common.dart`. Mantenha assim: quanto menor a diferença, mais fácil trazer as correções do RustDesk.

A versão anterior, ligada ao portal próprio, está guardada no ramo `portal-proprio`.

## Servidor

O RustDesk precisa de um servidor que apresente um computador ao outro. Sem servidor próprio, há duas formas de testar:

- **Mesma rede:** no Técnico, digite o endereço IP do computador do cliente no lugar do ID.
- **Internet:** use o servidor público do RustDesk, que é só para demonstração e exige login gratuito no Técnico, em **Configurações > Conta**.

Para usar um servidor próprio, preencha **Configurações > Rede > Servidor ID/Relay** nos dois programas, ou grave o endereço na geração, com as variáveis abaixo.

## Como gerar

Cada envio ao ramo `main` gera os dois programas em **Actions > MixRemote**. Uma tag `v*` gera do zero, sem cache.

Opcionais, em **Settings > Secrets and variables > Actions**:

| Nome | Tipo | Conteúdo |
|---|---|---|
| `MIXREMOTE_HBBS` | Variável | Endereço do servidor próprio |
| `MIXREMOTE_CHAVE_HBBS` | Variável | Chave **pública** do servidor: conteúdo de `id_ed25519.pub` |
| `MIXREMOTE_PFX_BASE64` | Segredo | Certificado de assinatura `.pfx` em base64 |
| `MIXREMOTE_PFX_SENHA` | Segredo | Senha do certificado |

O endereço e a chave pública acompanham o programa e podem ser lidos por quem o tiver. A chave privada (`id_ed25519`) nunca sai do servidor.

## Segurança

Não envie para cá senhas, chaves privadas, certificados nem dados de clientes. O workflow procura segredos a cada envio.

## Licença

[GNU AGPL-3.0](LICENCE), a mesma do RustDesk. Copyright © Purslane Tech Pte. Ltd. e colaboradores do RustDesk; modificações da Mix Solução. Quem receber um dos programas tem direito a este código.
