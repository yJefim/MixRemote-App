// Tela inicial do MixRemote Técnico. Só desenha: os dados e as ações vêm de tecnico.dart.
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'estilo.dart';
import 'servicos.dart';

enum Estado { online, sessao, offline, aguardando }

class Empresa {
  final int id;
  final String nome, observacao, cnpj, servidor;
  const Empresa(this.id, this.nome, [this.observacao = '', this.cnpj = '', this.servidor = '']);

  /// Por onde a busca acha a empresa. O CNPJ vale com ou sem pontos.
  bool casa(String termo) => [nome, cnpj, cnpj.replaceAll(RegExp('[^0-9A-Za-z]'), ''), servidor, observacao]
      .any((x) => x.toLowerCase().contains(termo));
}

class Pc {
  final String id, nome, ip, sistema, usuario;
  final int? empresa;
  final String empresaNome;

  /// Segundos desde o último sinal. Vazio quando o painel não conhece o computador.
  final int? visto;
  final Estado estado;
  final String? tecnico;

  /// Processador, memória e discos, como o painel envia. Vazio quando o Cliente ainda não informou.
  final Map<String, dynamic>? desempenho;
  const Pc(
      {required this.id,
      required this.nome,
      this.ip = '',
      this.sistema = '',
      this.usuario = '',
      this.empresa,
      this.empresaNome = '',
      this.visto,
      this.estado = Estado.aguardando,
      this.tecnico,
      this.desempenho});
}

class DadosTecnico {
  /// Vazio enquanto o técnico não entrou.
  final String? tecnico;

  /// O endereço do servidor já foi informado nas configurações.
  final bool temServidor;
  final String? aviso;
  final List<Empresa> empresas;
  final List<Pc> pcs;
  final List<String> recentes;
  final Set<String> favoritos;

  /// Tempo de resposta do servidor em milissegundos. Vazio: não respondeu.
  final int? latencia;
  final bool instalado, atualizar;

  /// Permissões do perfil. Quem confere de verdade é o painel; aqui só some o botão.
  final bool podeConectar, podeEditar, podeServicos;
  final String versao;
  const DadosTecnico(
      {this.tecnico,
      this.temServidor = true,
      this.aviso,
      this.empresas = const [],
      this.pcs = const [],
      this.recentes = const [],
      this.favoritos = const {},
      this.latencia,
      this.instalado = true,
      this.atualizar = false,
      this.podeConectar = true,
      this.podeEditar = false,
      this.podeServicos = false,
      this.versao = ''});
}

class AcoesTecnico {
  final void Function(String id, {bool arquivos}) conectar;
  final void Function(String id) favoritar;
  /// Sem empresa, o computador ainda não está no painel: a janela serve para cadastrar.
  final void Function(Pc pc) editar;
  final void Function(int? empresa) novoComputador;

  /// Vazio: empresa nova.
  final void Function(Empresa? empresa) empresa;
  final Future<Map<String, dynamic>?> Function(String id) verServicos;
  final Future<String?> Function(String id, String servico, String fazer) mudarServico;

  /// Empresas abertas em abas, para reabrir na próxima vez.
  final void Function(List<int>) guardarAbas;
  final VoidCallback entrar, sair, configurar, configurarServidor, instalar, porId;
  const AcoesTecnico(
      {required this.conectar,
      required this.favoritar,
      required this.editar,
      required this.novoComputador,
      required this.empresa,
      required this.verServicos,
      required this.mudarServico,
      required this.guardarAbas,
      required this.entrar,
      required this.sair,
      required this.configurar,
      required this.configurarServidor,
      required this.instalar,
      required this.porId});
}

class TelaTecnico extends StatefulWidget {
  final DadosTecnico dados;
  final AcoesTecnico acoes;
  final List<int> abas;
  const TelaTecnico({super.key, required this.dados, required this.acoes, this.abas = const []});
  @override
  State<TelaTecnico> createState() => _TelaTecnicoState();
}

class _TelaTecnicoState extends State<TelaTecnico> {
  /// 'todos', 'recentes', 'favoritos' ou a empresa aberta, como 'e12'.
  String menu = 'todos', fixo = 'todos', filtro = 'todos', busca = '';
  String? escolhido;

  /// 0: resumo; 1: desempenho; 2: serviços.
  int parte = 0;
  late final List<int> abas = [...widget.abas];
  final _rolagem = ScrollController();
  final _chaves = <String, GlobalKey>{};
  DadosTecnico get d => widget.dados;
  AcoesTecnico get a => widget.acoes;

  @override
  void dispose() {
    _rolagem.dispose();
    super.dispose();
  }

  void _abrir(String chave) => setState(() {
        if (chave.startsWith('e')) {
          final id = int.parse(chave.substring(1));
          if (!abas.contains(id)) {
            abas.add(id);
            a.guardarAbas(abas);
          }
        } else {
          fixo = chave;
        }
        menu = chave;
        filtro = 'todos';
        _mostrarAba();
      });

  /// Com muitas abas, a aberta pode estar fora da parte visível da linha.
  void _mostrarAba() => WidgetsBinding.instance.addPostFrameCallback((_) {
        final aba = _chaves[menu]?.currentContext?.findRenderObject();
        if (aba == null || !_rolagem.hasClients) return;
        for (final p in [ScrollPositionAlignmentPolicy.keepVisibleAtEnd, ScrollPositionAlignmentPolicy.keepVisibleAtStart]) {
          _rolagem.position.ensureVisible(aba, alignmentPolicy: p);
        }
      });

  void _fechar(int id) => setState(() {
        // A empresa que saiu da lista continua guardada, mas não tem aba na tela.
        final naTela = abas.where((x) => d.empresas.any((e) => e.id == x)).toList();
        final onde = naTela.indexOf(id);
        naTela.remove(id);
        abas.remove(id);
        a.guardarAbas(abas);
        if (menu != 'e$id') return;
        menu = naTela.isEmpty ? fixo : 'e${naTela[onde.clamp(0, naTela.length - 1)]}';
        filtro = 'todos';
        _mostrarAba();
      });

  List<Pc> _doMenu(String m) {
    if (m == 'recentes') {
      final porId = {for (final p in d.pcs) p.id: p};
      return [
        for (final id in d.recentes)
          if (porId[id] != null) porId[id]!
      ];
    }
    if (m == 'favoritos') return d.pcs.where((p) => d.favoritos.contains(p.id)).toList();
    if (m.startsWith('e')) return d.pcs.where((p) => 'e${p.empresa}' == m).toList();
    return d.pcs;
  }

  static bool _passa(Pc p, String f) => switch (f) {
        'online' => p.estado == Estado.online || p.estado == Estado.sessao,
        'sessao' => p.estado == Estado.sessao,
        'offline' => p.estado == Estado.offline || p.estado == Estado.aguardando,
        _ => true,
      };

  @override
  Widget build(BuildContext context) {
    // Empresa apagada no painel enquanto estava aberta aqui.
    if (menu.startsWith('e') && !d.empresas.any((e) => 'e${e.id}' == menu)) menu = fixo;
    return Theme(
        data: Mix.tema(context),
        child: Material(
            color: Mix.fundo,
            child: LayoutBuilder(builder: (context, t) {
              final largo = t.maxWidth >= 1180;
              return Column(children: [
                _topo(t.maxWidth),
                Expanded(
                    child: Row(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
                  _lateral(t.maxWidth >= 980 ? 240 : 200),
                  Expanded(
                      child: FundoPontilhado(
                          child: Column(children: [
                    if (d.empresas.isNotEmpty) _linhaDeAbas(),
                    Expanded(child: _miolo(largo)),
                  ]))),
                ])),
              ]);
            })));
  }

  // ---------------------------------------------------------------- topo e menu
  Widget _topo(double largura) => Container(
      height: 64,
      padding: const EdgeInsets.symmetric(horizontal: 24),
      decoration:
          const BoxDecoration(color: Mix.branco, border: Border(bottom: BorderSide(color: Mix.linha))),
      child: Row(children: [
        const Marca(),
        const SizedBox(width: 20),
        const Etiqueta('Técnico'),
        const SizedBox(width: 24),
        Expanded(
            child: Center(
                child: ConstrainedBox(
                    constraints: const BoxConstraints(maxWidth: 448),
                    child: TextField(
                        style: Mix.corpo(14),
                        onChanged: (v) => setState(() => busca = v),
                        onSubmitted: (v) {
                          final id = v.replaceAll(' ', '');
                          if (d.podeConectar && RegExp(r'^\d{7,}$').hasMatch(id)) a.conectar(id);
                        },
                        decoration: campo(
                            largura >= 1000 ? 'Buscar máquina, empresa, CNPJ, servidor, IP ou ID...' : 'Buscar...',
                            antes: const Icon(Icons.search, size: 19, color: Mix.suave)))))),
        const SizedBox(width: 24),
        BotaoIcone(Icons.settings_outlined, 'Configurações', aoClicar: a.configurar),
        const SizedBox(width: 12),
        Container(width: 1, height: 36, color: Mix.linha),
        const SizedBox(width: 12),
        if (d.tecnico == null)
          Botao('Entrar', icone: Icons.login, aoClicar: a.entrar)
        else ...[
          Avatar(d.tecnico!),
          if (largura >= 1000) ...[
            const SizedBox(width: 8),
            ConstrainedBox(
                constraints: const BoxConstraints(maxWidth: 150),
                child: _duas(d.tecnico!, 'Técnico')),
          ],
          const SizedBox(width: 8),
          BotaoIcone(Icons.logout, 'Sair', aoClicar: a.sair),
        ],
      ]));

  Widget _lateral(double largura) {
    Widget item(String chave, String nome, IconData icone, [int? quantos]) {
      final ativo = menu == chave;
      final cor = ativo ? Mix.primaria : Mix.suave;
      return Padding(
          padding: const EdgeInsets.only(bottom: 4),
          child: Material(
              color: ativo ? Mix.media : Colors.transparent,
              shape: RoundedRectangleBorder(
                  borderRadius: BorderRadius.circular(6),
                  side: BorderSide(color: ativo ? Mix.linha : Colors.transparent)),
              clipBehavior: Clip.antiAlias,
              child: InkWell(
                  hoverColor: Mix.baixa,
                  onTap: () => _abrir(chave),
                  child: Padding(
                      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 9),
                      child: Row(children: [
                        Icon(icone, size: 18, color: cor),
                        const SizedBox(width: 12),
                        Expanded(
                            child: Text(nome,
                                maxLines: 1,
                                overflow: TextOverflow.ellipsis,
                                style: Mix.corpo(14, cor: cor, peso: FontWeight.w500))),
                        if (quantos != null) Text('$quantos', style: Mix.mono(12, cor: cor)),
                      ])))));
    }

    return Container(
        width: largura,
        padding: const EdgeInsets.all(16),
        decoration:
            const BoxDecoration(color: Mix.branco, border: Border(right: BorderSide(color: Mix.linha))),
        child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
          Expanded(
              child: ListView(children: [
            const Padding(padding: EdgeInsets.fromLTRB(12, 4, 12, 8), child: Rotulo('Atendimento')),
            item('todos', 'Visão geral', Icons.dashboard_outlined),
            item('recentes', 'Recentes', Icons.history),
            item('favoritos', 'Favoritos', Icons.star_outline),
            const Padding(padding: EdgeInsets.fromLTRB(12, 16, 12, 8), child: Rotulo('Empresas')),
            if (d.tecnico == null)
              Padding(
                  padding: const EdgeInsets.symmetric(horizontal: 12),
                  child: Text('Entre com o seu usuário para ver as empresas.',
                      style: Mix.corpo(12, cor: Mix.suave, altura: 1.5)))
            else if (d.empresas.isEmpty)
              Padding(
                  padding: const EdgeInsets.symmetric(horizontal: 12),
                  child: Text('Nenhuma empresa cadastrada no painel ainda.',
                      style: Mix.corpo(12, cor: Mix.suave, altura: 1.5))),
            for (final e in d.empresas)
              item('e${e.id}', e.nome, Icons.domain, d.pcs.where((p) => p.empresa == e.id).length),
          ])),
          const SizedBox(height: 12),
          if (!d.instalado || d.atualizar) ...[
            Botao(d.atualizar ? 'Atualizar' : 'Instalar',
                icone: Icons.download,
                tipo: d.atualizar ? TipoBotao.primario : TipoBotao.secundario,
                aoClicar: a.instalar),
            const SizedBox(height: 12),
          ],
          _servidor(),
          const SizedBox(height: 8),
          Text('MixRemote ${d.versao} · Baseado no RustDesk',
              textAlign: TextAlign.center,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: Mix.corpo(11, cor: Mix.suave)),
        ]));
  }

  Widget _servidor() {
    final (titulo, texto, cor) = !d.temServidor
        ? ('Sem servidor', 'Informe o endereço do servidor', Mix.alerta)
        : d.latencia == null
            ? ('Sem resposta', 'O servidor não respondeu', Mix.erro)
            : ('Servidor ligado', 'Resposta em ${d.latencia} ms', Mix.secundaria);
    return Material(
        color: Mix.baixa,
        shape: RoundedRectangleBorder(
            borderRadius: BorderRadius.circular(8), side: const BorderSide(color: Mix.linha)),
        clipBehavior: Clip.antiAlias,
        child: InkWell(
            onTap: d.temServidor && d.latencia != null ? null : a.configurarServidor,
            child: Padding(
                padding: const EdgeInsets.all(12),
                child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
                  Rotulo(titulo, cor: cor),
                  const SizedBox(height: 4),
                  Text(texto,
                      maxLines: 2,
                      overflow: TextOverflow.ellipsis,
                      style: Mix.corpo(12, cor: Mix.suave)),
                ]))));
  }

  static const _fixos = {'todos': 'Visão geral', 'recentes': 'Recentes', 'favoritos': 'Favoritos'};

  Widget _linhaDeAbas() {
    Widget aba(String chave, String nome, IconData icone, {int? quantos, VoidCallback? fechar}) {
      final ativa = menu == chave;
      final cor = ativa ? Mix.primaria : Mix.suave;
      return Material(
          key: _chaves.putIfAbsent(chave, GlobalKey.new),
          color: ativa ? Mix.branco : Colors.transparent,
          child: InkWell(
              hoverColor: Mix.media,
              onTap: () => _abrir(chave),
              child: Container(
                  height: 44,
                  padding: EdgeInsets.only(left: 16, right: fechar == null ? 16 : 8),
                  decoration: BoxDecoration(
                      border: Border(
                          top: BorderSide(color: ativa ? Mix.primaria : Colors.transparent, width: 2),
                          right: const BorderSide(color: Mix.linha))),
                  child: Row(mainAxisSize: MainAxisSize.min, children: [
                    Icon(icone, size: 16, color: cor),
                    const SizedBox(width: 8),
                    ConstrainedBox(
                        constraints: const BoxConstraints(maxWidth: 180),
                        child: Text(nome,
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: Mix.corpo(14, cor: cor, peso: FontWeight.w500))),
                    if (quantos != null) ...[
                      const SizedBox(width: 8),
                      Text('$quantos', style: Mix.mono(12, cor: cor)),
                    ],
                    if (fechar != null)
                      IconButton(
                          onPressed: fechar,
                          tooltip: 'Fechar aba',
                          visualDensity: VisualDensity.compact,
                          padding: EdgeInsets.zero,
                          constraints: const BoxConstraints.tightFor(width: 28, height: 28),
                          icon: const Icon(Icons.close, size: 15, color: Mix.suave)),
                  ]))));
    }

    return Container(
        width: double.infinity,
        height: 45,
        decoration: const BoxDecoration(color: Mix.baixa, border: Border(bottom: BorderSide(color: Mix.linha))),
        child: Listener(
            // A roda do mouse só rola na vertical, e a linha é horizontal.
            onPointerSignal: (e) {
              if (e is! PointerScrollEvent || e.scrollDelta.dx != 0) return;
              GestureBinding.instance.pointerSignalResolver
                  .register(e, (_) => _rolagem.position.pointerScroll(e.scrollDelta.dy));
            },
            child: Scrollbar(
                controller: _rolagem,
                thickness: 4,
                child: SingleChildScrollView(
                    controller: _rolagem,
                    scrollDirection: Axis.horizontal,
                    child: Row(children: [
                      aba(fixo, _fixos[fixo]!, Icons.dashboard_outlined),
                      for (final id in abas)
                        for (final e in d.empresas.where((e) => e.id == id))
                          aba('e$id', e.nome, Icons.domain,
                              quantos: d.pcs.where((p) => p.empresa == id).length, fechar: () => _fechar(id)),
                    ])))));
  }

  /// Um cartão por empresa. Clicar abre a aba dela.
  Widget _cartoesDeEmpresa(String termo) {
    final lista = d.empresas.where((e) => e.casa(termo)).toList();
    return LayoutBuilder(builder: (_, t) {
      final colunas = (t.maxWidth / 250).floor().clamp(1, 5);
      final w = (t.maxWidth - 16 * (colunas - 1)) / colunas;
      return Wrap(spacing: 16, runSpacing: 16, children: [
        for (final e in lista)
          SizedBox(
              width: w - .01,
              child: Material(
                  color: Mix.branco,
                  shape: RoundedRectangleBorder(
                      borderRadius: BorderRadius.circular(12), side: const BorderSide(color: Mix.linha)),
                  clipBehavior: Clip.antiAlias,
                  child: InkWell(
                      hoverColor: Mix.baixa,
                      onTap: () => _abrir('e${e.id}'),
                      child: Padding(
                          padding: const EdgeInsets.all(16),
                          child: Row(children: [
                            const Icon(Icons.domain, size: 22, color: Mix.primaria),
                            const SizedBox(width: 12),
                            Expanded(child: _duas(e.nome, _contagem(d.pcs.where((p) => p.empresa == e.id)))),
                            const Icon(Icons.chevron_right, size: 18, color: Mix.suave),
                          ])))))
      ]);
    });
  }

  static String _contagem(Iterable<Pc> pcs) {
    if (pcs.isEmpty) return 'Nenhum computador';
    final sessoes = pcs.where((p) => p.estado == Estado.sessao).length;
    return [
      '${pcs.where((p) => _passa(p, 'online')).length} de ${pcs.length} online',
      if (sessoes > 0) '$sessoes em sessão',
    ].join(' · ');
  }

  // ---------------------------------------------------------------- área principal
  Widget _miolo(bool largo) {
    final base = _doMenu(menu);
    final termo = busca.trim().toLowerCase();
    final achadas = {for (final e in d.empresas) if (e.casa(termo)) e.id};
    final lista = base
        .where((p) => _passa(p, filtro))
        .where((p) =>
            termo.isEmpty ||
            [p.nome, p.id, idBonito(p.id), p.ip, p.usuario, p.empresaNome, p.tecnico ?? '']
                .any((x) => x.toLowerCase().contains(termo)) ||
            (!menu.startsWith('e') && achadas.contains(p.empresa)))
        .toList();
    final pc = lista.where((p) => p.id == escolhido).firstOrNull ?? lista.firstOrNull;
    final empresa = d.empresas.where((e) => 'e${e.id}' == menu).firstOrNull;
    final (titulo, texto) = switch (menu) {
      'todos' => ('Atendimento remoto', 'Escolha uma empresa ou um computador para iniciar o suporte.'),
      'recentes' => ('Recentes', 'Os computadores que você acessou por último.'),
      'favoritos' => ('Favoritos', 'Os computadores que você marcou com a estrela.'),
      _ => (
          empresa!.nome,
          [
            _contagem(base),
            if (empresa.cnpj.isNotEmpty) 'CNPJ ${empresa.cnpj}',
            if (empresa.servidor.isNotEmpty) 'Servidor ${empresa.servidor}',
            if (empresa.observacao.isNotEmpty) empresa.observacao].join(' · ')
        ),
    };
    final computadores = Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
      _filtros(base),
      const SizedBox(height: 12),
      lista.isEmpty ? _vazio(base.isEmpty, termo) : _cartoes(lista, pc, largo),
    ]);
    // Cada aba guarda a sua rolagem.
    return ListView(key: PageStorageKey(menu), padding: const EdgeInsets.all(24), children: [
      LayoutBuilder(builder: (_, t) => Row(children: [
        Expanded(
            child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
          Text(titulo, maxLines: 1, overflow: TextOverflow.ellipsis, style: Mix.titulo(24)),
          const SizedBox(height: 4),
          Text(texto, maxLines: 2, overflow: TextOverflow.ellipsis, style: Mix.corpo(14, cor: Mix.suave)),
        ])),
        const SizedBox(width: 16),
        ConstrainedBox(
            constraints: BoxConstraints(maxWidth: t.maxWidth >= 900 ? 560 : t.maxWidth * .55),
            child: Wrap(spacing: 8, runSpacing: 8, alignment: WrapAlignment.end, children: [
          if (d.podeEditar && empresa != null)
            Botao('Editar empresa', icone: Icons.edit_outlined, tipo: TipoBotao.secundario, aoClicar: () => a.empresa(empresa)),
          if (d.podeEditar && menu == 'todos')
            Botao('Nova empresa', icone: Icons.domain, tipo: TipoBotao.secundario, aoClicar: () => a.empresa(null)),
          if (d.podeEditar && d.empresas.isNotEmpty && (empresa != null || menu == 'todos'))
            Botao('Novo computador',
                icone: Icons.add_to_queue, tipo: TipoBotao.secundario, aoClicar: () => a.novoComputador(empresa?.id)),
          if (d.podeConectar) Botao('Conectar pelo ID', icone: Icons.cast_connected, aoClicar: a.porId),
        ])),
      ])),
      const SizedBox(height: 24),
      if (d.aviso != null || d.tecnico == null) ...[_faixa(), const SizedBox(height: 24)],
      if (menu == 'todos') ...[
        _indicadores(),
        const SizedBox(height: 24),
        if (d.empresas.isNotEmpty) ...[
          if (d.empresas.any((e) => e.casa(termo))) ...[
            const Rotulo('Empresas'),
            const SizedBox(height: 12),
            _cartoesDeEmpresa(termo),
            const SizedBox(height: 24),
          ],
          const Rotulo('Todos os computadores'),
          const SizedBox(height: 12),
        ],
      ],
      if (largo)
        Row(crossAxisAlignment: CrossAxisAlignment.start, children: [
          Expanded(flex: 8, child: computadores),
          const SizedBox(width: 24),
          Expanded(flex: 4, child: pc == null ? const SizedBox() : _inspetor(pc)),
        ])
      else
        computadores,
    ]);
  }

  Widget _faixa() {
    final semServidor = !d.temServidor;
    return Cartao(
        cor: d.aviso != null ? Mix.alertaFundo : Mix.branco,
        margem: const EdgeInsets.symmetric(horizontal: 16, vertical: 12),
        child: Row(children: [
          Icon(d.aviso != null ? Icons.info_outline : Icons.domain,
              size: 20, color: d.aviso != null ? Mix.alertaTexto : Mix.primaria),
          const SizedBox(width: 12),
          Expanded(
              child: Text(
                  d.aviso ??
                      (semServidor
                          ? 'Informe o servidor da empresa para ver as empresas da equipe. A conexão pelo ID também precisa dele.'
                          : 'Entre com o usuário criado no painel para ver as empresas da equipe.'),
                  style: Mix.corpo(14, cor: d.aviso != null ? Mix.alertaTexto : Mix.texto))),
          const SizedBox(width: 12),
          if (semServidor)
            Botao('Informar servidor', aoClicar: a.configurarServidor)
          else if (d.tecnico == null)
            Botao('Entrar', aoClicar: a.entrar),
        ]));
  }

  Widget _indicadores() {
    final online = d.pcs.where((p) => _passa(p, 'online')).length;
    final sessoes = d.pcs.where((p) => p.estado == Estado.sessao).length;
    Widget kpi(String nome, IconData icone, Color cor, String valor, String nota, Color corNota) => Cartao(
            child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
          Row(children: [Expanded(child: Rotulo(nome)), Icon(icone, size: 18, color: cor)]),
          const SizedBox(height: 8),
          Row(crossAxisAlignment: CrossAxisAlignment.baseline, textBaseline: TextBaseline.alphabetic, children: [
            Text(valor, style: Mix.titulo(34)),
            const SizedBox(width: 8),
            Expanded(
                child: Text(nota,
                    textAlign: TextAlign.right,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: Mix.corpo(12, cor: corNota))),
          ]),
        ]));
    final l = d.latencia;
    final cartoes = [
      kpi('Máquinas online', Icons.computer, Mix.secundaria, '$online',
          'de ${d.pcs.length} na lista', Mix.secundaria),
      kpi('Sessões ativas', Icons.cast_connected, Mix.primaria, '$sessoes',
          sessoes == 0 ? 'nenhuma agora' : 'em atendimento', Mix.suave),
      kpi('Empresas', Icons.domain, Mix.primaria, '${d.empresas.length}',
          d.tecnico == null ? 'entre para ver' : 'no menu', Mix.suave),
      kpi('Servidor', Icons.speed, Mix.secundaria, l == null ? '—' : '$l ms',
          !d.temServidor ? 'não informado' : l == null ? 'sem resposta' : l < 150 ? 'Estável' : 'Lento', l == null ? Mix.erro : l < 150 ? Mix.ok : Mix.alerta),
    ];
    return LayoutBuilder(builder: (_, t) {
      final colunas = t.maxWidth >= 760 ? 4 : 2;
      final w = (t.maxWidth - 16 * (colunas - 1)) / colunas;
      return Wrap(spacing: 16, runSpacing: 16, children: [for (final c in cartoes) SizedBox(width: w - .01, child: c)]);
    });
  }

  Widget _filtros(List<Pc> base) => Wrap(spacing: 8, runSpacing: 8, children: [
        for (final (k, nome) in [('todos', 'Todos'), ('online', 'Online'), ('sessao', 'Em sessão'), ('offline', 'Offline')])
          Botao('$nome (${base.where((p) => _passa(p, k)).length})',
              pequeno: true,
              tipo: filtro == k ? TipoBotao.primario : TipoBotao.secundario,
              aoClicar: () => setState(() => filtro = k)),
      ]);

  Widget _vazio(bool nada, String termo) => Cartao(
      margem: const EdgeInsets.all(32),
      child: Text(
          !nada || termo.isNotEmpty
              ? 'Nenhum computador encontrado com essa busca ou filtro.'
              : switch (menu) {
                  'favoritos' => 'Marque a estrela de um computador para ele aparecer aqui.',
                  'recentes' => 'Os computadores aparecem aqui depois do primeiro atendimento.',
                  'todos' => 'Os computadores das empresas aparecem aqui. Para atender agora, use Conectar pelo ID.',
                  _ => d.podeEditar
                      ? 'Nenhum computador nesta empresa. Clique em Novo computador para cadastrar.'
                      : 'Nenhum computador nesta empresa. Peça ao administrador para cadastrar.',
                },
          textAlign: TextAlign.center,
          style: Mix.corpo(14, cor: Mix.suave)));

  static Widget _duas(String a, String b, {TextStyle? deBaixo}) =>
      Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.start, children: [
        Text(a, maxLines: 1, overflow: TextOverflow.ellipsis, style: Mix.corpo(14, peso: FontWeight.w600, altura: 1.35)),
        Text(b, maxLines: 1, overflow: TextOverflow.ellipsis, style: deBaixo ?? Mix.corpo(12, cor: Mix.suave)),
      ]);

  static String _quando(int? s) {
    if (s == null) return '—';
    if (s < 60) return 'agora';
    if (s < 3600) return 'há ${s ~/ 60} min';
    if (s < 86400) return 'há ${s ~/ 3600} h';
    return 'há ${s ~/ 86400} d';
  }

  /// Um cartão por computador, como no painel. O fundo colorido é só de quem está ligado.
  Widget _cartoes(List<Pc> lista, Pc? pc, bool largo) {
    final naEmpresa = menu.startsWith('e');
    Widget cartao(Pc p) {
      final ligado = _passa(p, 'online'), android = p.sistema.toLowerCase().contains('android');
      final fundo = !ligado ? Mix.linha.withOpacity(.55) : android ? Mix.secundaria : Mix.primaria;
      final letra = ligado ? Mix.branco : Mix.suave;
      final (ponto, situacao) = switch (p.estado) {
        Estado.sessao => (Mix.primaria, 'Em sessão'),
        Estado.online => (Mix.ok, 'Online'),
        Estado.offline => (Mix.erro, 'Offline'),
        Estado.aguardando => (Mix.alerta, 'Aguardando'),
      };
      final escolhido = largo && p.id == pc?.id;
      return Material(
          color: Mix.branco,
          shape: RoundedRectangleBorder(
              borderRadius: BorderRadius.circular(12),
              side: BorderSide(color: escolhido ? Mix.primaria : Mix.linha, width: escolhido ? 3 : 1)),
          clipBehavior: Clip.antiAlias,
          child: InkWell(
              hoverColor: Mix.baixa,
              onTap: () => setState(() => this.escolhido = p.id),
              onDoubleTap: d.podeConectar ? () => a.conectar(p.id) : null,
              child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
                Ink(
                    height: 124,
                    color: fundo,
                    padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
                    child: Column(mainAxisAlignment: MainAxisAlignment.center, children: [
                      Icon(android ? Icons.android : Icons.desktop_windows_outlined, size: 32, color: letra),
                      const SizedBox(height: 6),
                      Text(p.nome,
                          textAlign: TextAlign.center,
                          maxLines: 2,
                          overflow: TextOverflow.ellipsis,
                          style: Mix.corpo(14, cor: letra, peso: FontWeight.w600, altura: 1.25)),
                      if (!naEmpresa)
                        Text(p.empresaNome.isEmpty ? 'Sem empresa' : p.empresaNome,
                            maxLines: 1, overflow: TextOverflow.ellipsis, style: Mix.corpo(12, cor: letra)),
                    ])),
                Padding(
                    padding: const EdgeInsets.all(12),
                    child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
                      Text(idBonito(p.id), maxLines: 1, overflow: TextOverflow.ellipsis, style: Mix.mono(14, peso: FontWeight.w600)),
                      const SizedBox(height: 2),
                      Row(children: [
                        Container(width: 8, height: 8, decoration: BoxDecoration(color: ponto, shape: BoxShape.circle)),
                        const SizedBox(width: 6),
                        Expanded(
                            child: Text(situacao,
                                maxLines: 1, overflow: TextOverflow.ellipsis, style: Mix.corpo(12, cor: Mix.suave))),
                        // Na tela estreita não há o detalhe ao lado, onde ficam estes botões.
                        if (!largo && d.podeEditar && d.empresas.isNotEmpty)
                          _atalho(Icons.edit_outlined, 'Mudar nome e empresa', () => a.editar(p)),
                        if (!largo && d.podeConectar)
                          _atalho(Icons.folder_copy_outlined, 'Enviar arquivos', () => a.conectar(p.id, arquivos: true)),
                      ]),
                      if (d.podeConectar) ...[
                        const SizedBox(height: 10),
                        Botao(p.estado == Estado.offline ? 'Tentar' : 'Conectar',
                            pequeno: true,
                            tipo: p.estado == Estado.offline ? TipoBotao.secundario : TipoBotao.primario,
                            aoClicar: () => a.conectar(p.id)),
                      ],
                    ])),
              ])));
    }

    return LayoutBuilder(builder: (_, t) {
      final colunas = ((t.maxWidth + 12) / 182).floor().clamp(1, 8);
      final w = (t.maxWidth - 12 * (colunas - 1)) / colunas;
      return Wrap(spacing: 12, runSpacing: 12, children: [for (final p in lista) SizedBox(width: w - .01, child: cartao(p))]);
    });
  }

  static Widget _atalho(IconData icone, String nome, VoidCallback aoClicar) => InkWell(
      onTap: aoClicar,
      child: Tooltip(
          message: nome, child: Padding(padding: const EdgeInsets.all(3), child: Icon(icone, size: 18, color: Mix.primaria))));

  Widget _inspetor(Pc p) {
    Widget caixa(String nome, String valor, {bool mono = false}) => Container(
        width: double.infinity,
        padding: const EdgeInsets.all(12),
        decoration: BoxDecoration(color: Mix.baixa, borderRadius: BorderRadius.circular(6)),
        child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
          Rotulo(nome),
          const SizedBox(height: 4),
          Text(valor.isEmpty ? '—' : valor,
              maxLines: 2, overflow: TextOverflow.ellipsis, style: mono ? Mix.mono(13) : Mix.corpo(14)),
        ]));
    final favorito = d.favoritos.contains(p.id);
    return Cartao(
        margem: const EdgeInsets.all(24),
        child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
          Row(crossAxisAlignment: CrossAxisAlignment.start, children: [
            Expanded(
                child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
              const Rotulo('Dispositivo', cor: Mix.primaria),
              const SizedBox(height: 4),
              Text(p.nome, maxLines: 2, overflow: TextOverflow.ellipsis, style: Mix.titulo(20)),
              const SizedBox(height: 4),
              Text(p.sistema.isEmpty ? 'ID ${idBonito(p.id)}' : p.sistema,
                  maxLines: 2, overflow: TextOverflow.ellipsis, style: Mix.corpo(12, cor: Mix.suave)),
            ])),
            if (d.podeEditar && d.empresas.isNotEmpty) ...[
              BotaoIcone(p.empresa == null ? Icons.add_to_queue : Icons.edit_outlined,
                  p.empresa == null ? 'Colocar em uma empresa' : 'Mudar nome e empresa',
                  aoClicar: () => a.editar(p)),
              const SizedBox(width: 8),
            ],
            BotaoIcone(favorito ? Icons.star : Icons.star_outline,
                favorito ? 'Tirar dos favoritos' : 'Marcar como favorito',
                cor: favorito ? Mix.alerta : Mix.primaria, aoClicar: () => a.favoritar(p.id)),
          ]),
          const SizedBox(height: 12),
          if (p.empresa != null)
            Row(children: [
              _parte('Resumo', parte == 0, () => setState(() => parte = 0)),
              _parte('Desempenho', parte == 1, () => setState(() => parte = 1)),
              _parte('Serviços', parte == 2, () => setState(() => parte = 2)),
            ])
          else
            const Divider(height: 1, color: Mix.linha),
          const SizedBox(height: 16),
          if (parte == 1 && p.empresa != null)
            _desempenho(p)
          else if (parte == 2 && p.empresa != null)
            Servicos(
                key: ValueKey(p.id),
                id: p.id,
                nome: p.nome,
                podeMudar: d.podeServicos,
                ver: a.verServicos,
                mudar: a.mudarServico)
          else ...[
          Row(children: [
            Expanded(child: caixa('ID', idBonito(p.id), mono: true)),
            const SizedBox(width: 12),
            Expanded(child: caixa('Endereço IP', p.ip, mono: true)),
          ]),
          const SizedBox(height: 12),
          caixa('Empresa', p.empresaNome),
          const SizedBox(height: 12),
          caixa('Último sinal', _quando(p.visto)),
          const SizedBox(height: 12),
          caixa(p.estado == Estado.sessao ? 'Técnico conectado' : 'Usuário do Windows',
              p.estado == Estado.sessao ? (p.tecnico ?? 'Sem identificação') : p.usuario),
          ],
          if (d.podeConectar) ...[
          const Padding(padding: EdgeInsets.symmetric(vertical: 16), child: Divider(height: 1, color: Mix.linha)),
          Botao('Conectar agora', icone: Icons.cast_connected, aoClicar: () => a.conectar(p.id)),
          const SizedBox(height: 8),
          Botao('Enviar arquivos',
              icone: Icons.folder_copy_outlined,
              tipo: TipoBotao.secundario,
              aoClicar: () => a.conectar(p.id, arquivos: true)),
          ],
        ]));
  }

  Widget _parte(String nome, bool ativa, VoidCallback abrir) => Expanded(
      child: InkWell(
          onTap: abrir,
          child: Container(
              alignment: Alignment.center,
              padding: const EdgeInsets.symmetric(vertical: 10),
              decoration: BoxDecoration(
                  border: Border(bottom: BorderSide(color: ativa ? Mix.primaria : Mix.linha, width: ativa ? 2 : 1))),
              child: Text(nome,
                  style: Mix.corpo(14, cor: ativa ? Mix.primaria : Mix.suave, peso: FontWeight.w500)))));

  Widget _desempenho(Pc p) {
    final x = p.desempenho;
    if (x == null) {
      return Text(
          p.estado == Estado.online || p.estado == Estado.sessao
              ? 'Este computador ainda não envia o desempenho. Atualize o MixRemote Cliente dele.'
              : 'Os dados aparecem quando o computador estiver ligado, com o MixRemote Cliente atualizado.',
          style: Mix.corpo(14, cor: Mix.suave));
    }
    int n(dynamic v) => v is int ? v : 0;
    String giga(dynamic v) {
      final g = n(v) / (1 << 30);
      return g >= 1024 ? '${(g / 1024).toStringAsFixed(1).replaceAll('.', ',')} TB' : '${g.round()} GB';
    }

    String juntar(List<String> l) => l.where((s) => s.isNotEmpty).join(' · ');
    String modelo(dynamic v) => '${v ?? ''}'.isEmpty ? 'Modelo não informado' : '$v';
    Widget linha(String t) => Text(t, style: Mix.corpo(12, cor: Mix.suave));
    Widget medida(String nome, int? uso, String texto) {
      final cor = (uso ?? 0) >= 90 ? Mix.erro : Mix.primaria;
      return Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
        Row(children: [
          Expanded(child: Text(nome, style: Mix.corpo(14))),
          Text(uso == null ? '—' : '$uso%', style: Mix.mono(13, cor: (uso ?? 0) >= 90 ? Mix.erro : Mix.texto)),
        ]),
        const SizedBox(height: 4),
        ExcludeSemantics(
            child: LinearProgressIndicator(
                value: (uso ?? 0) / 100,
                minHeight: 8,
                color: cor,
                backgroundColor: Mix.linha,
                borderRadius: BorderRadius.circular(4))),
        const SizedBox(height: 4),
        linha(texto),
      ]);
    }

    int? parte(dynamic a, dynamic b) => n(b) == 0 ? null : (n(a) * 100 / n(b)).round().clamp(0, 100);
    Widget bloco(String titulo, List<Widget> filhos) => Container(
        margin: const EdgeInsets.only(bottom: 12),
        padding: const EdgeInsets.all(12),
        decoration: BoxDecoration(color: Mix.baixa, borderRadius: BorderRadius.circular(6)),
        child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
          Rotulo(titulo),
          for (final f in filhos) Padding(padding: const EdgeInsets.only(top: 8), child: f),
        ]));
    final Map cpu = x['cpu'] ?? {}, m = x['memoria'] ?? {};
    final List discos = x['discos'] ?? [], pentes = m['pentes'] ?? [];
    return Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
      if (p.estado != Estado.online && p.estado != Estado.sessao)
        Padding(
            padding: const EdgeInsets.only(bottom: 12),
            child: Text('Computador desligado ou sem contato. Estes são os últimos dados recebidos.',
                style: Mix.corpo(12, cor: Mix.alerta))),
      bloco('Processador', [
        medida('Em uso', cpu['uso'], '${modelo(cpu['modelo'])} · ${n(cpu['nucleos'])} núcleos, ${n(cpu['logicos'])} lógicos'),
      ]),
      bloco('Memória RAM', [
        medida('Em uso', parte(m['usada'], m['total']), '${giga(m['usada'])} de ${giga(m['total'])}'),
        if (pentes.isEmpty) linha('Modelo não informado'),
        for (final Map q in pentes)
          linha(juntar([giga(q['tamanho']), '${q['tipo'] ?? ''}', n(q['mhz']) > 0 ? '${q['mhz']} MHz' : '', modelo(q['modelo'])])),
      ]),
      bloco('Discos (${discos.length})', [
        for (final Map q in discos) ...[
          Text(modelo(q['modelo']), style: Mix.corpo(14, peso: FontWeight.w600)),
          linha(juntar(['${q['tipo'] ?? ''}', giga(q['tamanho'])])),
          for (final Map v in (q['volumes'] ?? []) as List)
            medida('Unidade ${v['letra']}:', parte(n(v['total']) - n(v['livre']), v['total']),
                '${giga(v['livre'])} livres de ${giga(v['total'])}'),
        ],
      ]),
    ]);
  }
}
