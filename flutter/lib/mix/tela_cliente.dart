// Tela inicial do MixRemote Cliente. Só desenha: os dados e as ações vêm de cliente.dart.
import 'package:flutter/material.dart';
import 'estilo.dart';

/// Tamanho da tela inicial, sem a barra de título.
const tamanhoCliente = Size(896, 520);

/// `arquivo`: a janela é do arquivo de instalação, e o programa já está instalado.
enum Ligacao { pronta, conectando, semServidor, parada, arquivo }

class DadosCliente {
  final String id, computador, versao;

  /// Vazia quando só a senha fixa vale.
  final String senha;
  final Ligacao ligacao;
  final int tecnicos;
  final bool instalado, atualizar;
  final String? aviso;
  final Map<String, bool> permissoes;
  const DadosCliente(
      {required this.id,
      this.computador = '',
      this.versao = '',
      this.senha = '',
      this.ligacao = Ligacao.pronta,
      this.tecnicos = 0,
      this.instalado = true,
      this.atualizar = false,
      this.aviso,
      this.permissoes = const {}});
}

class AcoesCliente {
  final VoidCallback copiar, novaSenha, senhaFixa, instalar, ligar, configurar, abrirInstalado, reinstalar;
  final void Function(String opcao, bool valor) permitir;
  const AcoesCliente(
      {required this.copiar,
      required this.novaSenha,
      required this.senhaFixa,
      required this.instalar,
      required this.ligar,
      required this.configurar,
      required this.abrirInstalado,
      required this.reinstalar,
      required this.permitir});
}

class TelaCliente extends StatelessWidget {
  final DadosCliente dados;
  final AcoesCliente acoes;
  const TelaCliente({super.key, required this.dados, required this.acoes});
  DadosCliente get d => dados;
  AcoesCliente get a => acoes;

  @override
  Widget build(BuildContext context) => Theme(
      data: Mix.tema(context),
      child: Material(
          color: Mix.branco,
          child: Column(children: [
            _topo(),
            Expanded(
                child: d.ligacao == Ligacao.arquivo
                    ? _rolavel(_jaInstalado())
                    : Row(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
                        Expanded(child: _rolavel(_codigo())),
                        Container(width: 1, color: Mix.linha),
                        Expanded(child: Container(color: Mix.superficie, child: _rolavel(_suporte()))),
                      ])),
          ])));

  /// Ocupa a altura toda e rola quando a letra do Windows está aumentada.
  Widget _rolavel(Widget filho) => LayoutBuilder(
      builder: (_, t) => SingleChildScrollView(
          child: ConstrainedBox(
              constraints: BoxConstraints(minHeight: t.maxHeight),
              child: IntrinsicHeight(child: Padding(padding: const EdgeInsets.all(32), child: filho)))));

  Widget _topo() => Container(
      height: 64,
      padding: const EdgeInsets.symmetric(horizontal: 24),
      decoration:
          const BoxDecoration(color: Mix.baixa, border: Border(bottom: BorderSide(color: Mix.linha))),
      child: Row(children: [
        const Marca(),
        const SizedBox(width: 14),
        Etiqueta('Cliente ${d.versao}'.trim(), cor: Mix.branco),
        const Spacer(),
        switch (d.ligacao) {
          Ligacao.pronta => const Selo.ok('Pronto para conexão segura'),
          Ligacao.conectando => const Selo.alerta('Conectando ao servidor'),
          Ligacao.semServidor => const Selo.erro('Sem contato com o servidor'),
          Ligacao.parada => const Selo.erro('Serviço parado'),
          Ligacao.arquivo => const Selo.azul('Arquivo de instalação'),
        },
        if (d.ligacao != Ligacao.arquivo) ...[
          const SizedBox(width: 12),
          BotaoIcone(Icons.settings_outlined, 'Configurações', aoClicar: a.configurar),
        ],
      ]));

  /// Só o programa instalado conversa com o serviço do Windows: daqui não dá para mostrar o ID nem a senha.
  Widget _jaInstalado() => Center(
      child: ConstrainedBox(
          constraints: const BoxConstraints(maxWidth: 520),
          child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.stretch, children: [
            const Icon(Icons.check_circle_outline, size: 48, color: Mix.ok),
            const SizedBox(height: 16),
            Text('O MixRemote já está instalado', textAlign: TextAlign.center, style: Mix.titulo(24)),
            const SizedBox(height: 8),
            Text('Você abriu o arquivo de instalação. O ID e a senha aparecem no programa instalado.',
                textAlign: TextAlign.center, style: Mix.corpo(14, cor: Mix.suave, altura: 1.5)),
            const SizedBox(height: 24),
            Botao('Abrir o MixRemote', icone: Icons.open_in_new, aoClicar: a.abrirInstalado),
            const SizedBox(height: 12),
            Botao('Atualizar com este arquivo',
                icone: Icons.download, tipo: TipoBotao.secundario, aoClicar: a.reinstalar),
          ])));

  Widget _codigo() => Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
        const Rotulo('Seu código de acesso', cor: Mix.primaria),
        const SizedBox(height: 4),
        Text('Compartilhe com o técnico', style: Mix.titulo(24)),
        const SizedBox(height: 4),
        Text('Informe o ID abaixo ao técnico da Mix Solução para iniciar o suporte nesta máquina.',
            style: Mix.corpo(14, cor: Mix.suave)),
        const SizedBox(height: 16),
        Cartao(
            cor: Mix.baixa,
            margem: const EdgeInsets.all(24),
            child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
              Row(children: [
                const Rotulo('ID deste computador'),
                const SizedBox(width: 12),
                Expanded(
                    child: Text(d.computador,
                        textAlign: TextAlign.right,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: Mix.corpo(12, cor: Mix.suave))),
              ]),
              const SizedBox(height: 10),
              FittedBox(
                  alignment: Alignment.centerLeft,
                  fit: BoxFit.scaleDown,
                  child: SelectableText(d.id.isEmpty ? '...' : idBonito(d.id),
                      style: Mix.mono(36, cor: Mix.primaria, espaco: -.5))),
              const Padding(
                  padding: EdgeInsets.symmetric(vertical: 10), child: Divider(height: 1, color: Mix.linha)),
              Row(children: [
                Expanded(
                    child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
                  Rotulo(d.senha.isEmpty ? 'Senha' : 'Senha temporária'),
                  const SizedBox(height: 2),
                  Row(children: [
                    Flexible(
                        child: d.senha.isEmpty
                            ? Text('Use a senha fixa', style: Mix.corpo(14))
                            : FittedBox(
                                fit: BoxFit.scaleDown,
                                child: SelectableText(d.senha, style: Mix.mono(22, peso: FontWeight.w600)))),
                    if (d.senha.isNotEmpty)
                      IconButton(
                          onPressed: a.novaSenha,
                          tooltip: 'Trocar a senha temporária',
                          visualDensity: VisualDensity.compact,
                          icon: const Icon(Icons.refresh, size: 18, color: Mix.suave)),
                  ]),
                ])),
                const SizedBox(width: 8),
                Botao('Copiar código',
                    icone: Icons.content_copy, tipo: TipoBotao.secundario, aoClicar: d.id.isEmpty ? null : a.copiar),
              ]),
            ])),
        const Spacer(),
        const SizedBox(height: 16),
        Row(children: [
          const Icon(Icons.verified_user_outlined, size: 18, color: Mix.secundaria),
          const SizedBox(width: 8),
          Expanded(
              child: Text('Conexão criptografada ponta a ponta · Você pode encerrar a qualquer momento.',
                  style: Mix.corpo(12, cor: Mix.suave, altura: 1.5))),
        ]),
      ]);

  Widget _suporte() {
    final conectado = d.tecnicos > 0;
    final (rotulo, titulo, nome, texto) = conectado
        ? (
            'Sessão em andamento',
            'Técnico conectado',
            d.tecnicos == 1 ? '1 técnico neste computador' : '${d.tecnicos} técnicos neste computador',
            'O nome dele e o botão de encerrar estão na janela de aviso.'
          )
        : !d.instalado
            ? (
                'Instalação',
                'Autorize o suporte',
                'Equipe Mix Solução',
                'Instalar autoriza a equipe a atender este computador, ver o desempenho e os serviços do Windows e reiniciar serviços. Um aviso aparece em toda conexão.'
              )
            : (
                'Suporte remoto',
                'Nenhum técnico conectado',
                'Equipe Mix Solução',
                'Acesso autorizado na instalação. Um aviso aparece em toda conexão.'
              );
    return Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
      Rotulo(rotulo, cor: conectado ? Mix.primaria : Mix.secundaria),
      const SizedBox(height: 4),
      Text(titulo, style: Mix.titulo(20)),
      const SizedBox(height: 14),
      Cartao(
          child: Row(children: [
        Container(
            width: 44,
            height: 44,
            alignment: Alignment.center,
            decoration: const BoxDecoration(color: Mix.primaria, shape: BoxShape.circle),
            child: conectado
                ? const Icon(Icons.cast_connected, size: 20, color: Mix.branco)
                : Text('MS', style: Mix.mono(14, cor: Mix.branco, peso: FontWeight.w600))),
        const SizedBox(width: 12),
        Expanded(
            child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
          Text(nome, style: Mix.corpo(16, peso: FontWeight.w600, altura: 1.35)),
          Text(texto, style: Mix.corpo(12, cor: Mix.suave)),
        ])),
      ])),
      const SizedBox(height: 14),
      const Rotulo('Permissões do suporte'),
      const SizedBox(height: 8),
      for (final (k, nome) in const [
        ('enable-keyboard', 'Controlar mouse e teclado'),
        ('enable-clipboard', 'Compartilhar área de transferência'),
        ('enable-file-transfer', 'Permitir envio de arquivos'),
      ])
        Padding(
            padding: const EdgeInsets.only(bottom: 8),
            child: Material(
                color: Mix.branco,
                shape: RoundedRectangleBorder(
                    borderRadius: BorderRadius.circular(6), side: const BorderSide(color: Mix.linha)),
                clipBehavior: Clip.antiAlias,
                child: InkWell(
                    onTap: () => a.permitir(k, !(d.permissoes[k] ?? true)),
                    child: SizedBox(
                        height: 36,
                        child: Row(children: [
                          const SizedBox(width: 12),
                          Expanded(child: Text(nome, style: Mix.corpo(14))),
                          // Pelo teclado, quem recebe o foco e a barra de espaço é a linha.
                          ExcludeFocus(
                              child: IgnorePointer(
                                  child: Checkbox(
                                      value: d.permissoes[k] ?? true,
                                      onChanged: (_) {},
                                      activeColor: Mix.primaria,
                                      visualDensity: VisualDensity.compact,
                                      side: const BorderSide(color: Mix.linha),
                                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(4))))),
                          const SizedBox(width: 4),
                        ]))))),
      if (d.aviso != null) Text(d.aviso!, style: Mix.corpo(12, cor: Mix.erro)),
      const Spacer(),
      const Divider(height: 25, color: Mix.linha),
      Row(mainAxisAlignment: MainAxisAlignment.end, children: [
        Flexible(
            child: Botao('Criar senha fixa',
                icone: Icons.key_outlined, tipo: TipoBotao.secundario, aoClicar: a.senhaFixa)),
        if (d.ligacao == Ligacao.parada)
          Flexible(
              child: Padding(
                  padding: const EdgeInsets.only(left: 12),
                  child: Botao('Ligar o serviço', icone: Icons.power_settings_new, aoClicar: a.ligar)))
        else if (!d.instalado || d.atualizar)
          Flexible(
              child: Padding(
                  padding: const EdgeInsets.only(left: 12),
                  child: Botao(d.atualizar ? 'Atualizar' : 'Instalar e autorizar',
                      icone: Icons.check_circle_outline, aoClicar: a.instalar))),
      ]),
    ]);
  }
}
