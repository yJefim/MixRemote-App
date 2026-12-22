// Barra da sessão do MixRemote Técnico. É `part` do arquivo original para reaproveitar os menus
// que já existem lá (monitores, ações, tela) sem precisar torná-los públicos.
part of 'remote_toolbar.dart';

/// Põe a barra acima da tela remota. Em tela cheia, volta a barra flutuante do RustDesk.
/// A altura entra em `stateGlobal.tabBarHeight`, usada nas contas do mouse e do zoom.
Widget mixComBarra(String id, FFI ffi, ToolbarState estado, Widget tela) {
  if (!mixTecnico) return tela;
  return Column(children: [
    Obx(() => stateGlobal.fullscreen.isTrue
        ? const SizedBox.shrink()
        : SizedBox(
            height: mixAlturaBarra,
            child: _MixBarraSessao(id: id, ffi: ffi, estado: estado))),
    Expanded(child: tela),
  ]);
}

/// Início de cada sessão; fica fora do widget para sobreviver à ida e volta da tela cheia.
final _mixInicios = <String, DateTime>{};

class _MixBarraSessao extends StatefulWidget {
  final String id;
  final FFI ffi;
  final ToolbarState estado;
  const _MixBarraSessao({required this.id, required this.ffi, required this.estado});

  @override
  State<_MixBarraSessao> createState() => _MixBarraSessaoState();
}

class _MixBarraSessaoState extends State<_MixBarraSessao> {
  Timer? _timer;
  final _agora = DateTime.now().obs;
  late final Map<String, dynamic> _nomes =
      jsonDecode(bind.mainGetCommonSync(key: 'mixremote-sessao:${widget.id}'));

  FFI get ffi => widget.ffi;
  SessionID get sessionId => ffi.sessionId;

  @override
  void initState() {
    super.initState();
    _timer = Timer.periodic(
        const Duration(seconds: 1), (_) => _agora.value = DateTime.now());
  }

  @override
  void dispose() {
    _timer?.cancel();
    super.dispose();
  }

  String get _nome {
    final computador = _nomes['computador'] ?? '';
    final empresa = _nomes['empresa'] ?? '';
    final nome = [computador, empresa].where((t) => t.isNotEmpty).join(' · ');
    return nome.isEmpty ? 'Computador remoto' : nome;
  }

  void _arquivos() => connect(context, widget.id,
      isFileTransfer: true,
      connToken: bind.sessionGetConnToken(sessionId: sessionId));

  void _chat() {
    ffi.chatModel
        .changeCurrentKey(MessageKey(ffi.id, ChatModel.clientModeID));
    ffi.chatModel.toggleChatOverlay();
  }

  @override
  Widget build(BuildContext context) {
    final base = Theme.of(context);
    return Material(
      color: mixBarraFundo,
      child: Theme(
        // Os menus originais trazem fundo próprio; aqui eles ficam sobre a barra escura.
        data: base.copyWith(
          menuBarTheme: MenuBarThemeData(
              style: MenuStyle(
            padding: const MaterialStatePropertyAll(EdgeInsets.zero),
            elevation: const MaterialStatePropertyAll(0),
            backgroundColor: const MaterialStatePropertyAll(Colors.transparent),
            shape: MaterialStatePropertyAll(BeveledRectangleBorder()),
          )),
          dividerTheme: DividerThemeData(
            space: _ToolbarTheme.dividerSpaceToAction,
            color: _ToolbarTheme.dividerColor(context),
          ),
        ),
        child: LayoutBuilder(
          builder: (context, espaco) => Container(
            padding: const EdgeInsets.symmetric(horizontal: 12),
            decoration: const BoxDecoration(
                border: Border(bottom: BorderSide(color: mixBarraCaixa))),
            child: Consumer<FfiModel>(
              builder: (context, modelo, _) => Obx(() {
                final pronta = modelo.pi.isSet.isTrue &&
                    modelo.waitForFirstImage.isFalse;
                return Row(children: [
                  ..._identificacao(pronta, espaco.maxWidth),
                  const SizedBox(width: 12),
                  ..._acoes(modelo, pronta, espaco.maxWidth),
                ]);
              }),
            ),
          ),
        ),
      ),
    );
  }

  List<Widget> _identificacao(bool pronta, double largura) => [
        Image.asset('assets/icon.png', width: 28, height: 28),
        if (largura > 900) ...[
          const SizedBox(width: 8),
          const Text('Mix Solução',
              style: TextStyle(
                  color: mixBarraTexto, fontSize: 14, fontWeight: FontWeight.w600)),
        ],
        Container(
            width: 1,
            height: 24,
            margin: const EdgeInsets.symmetric(horizontal: 12),
            color: mixBarraCaixaAtiva),
        Tooltip(
          message: pronta ? 'Conectado' : 'Conectando...',
          child: Icon(Icons.circle,
              size: 10, color: pronta ? mixCorSucesso : mixCorAviso),
        ),
        const SizedBox(width: 8),
        Expanded(
          child: Column(
            mainAxisAlignment: MainAxisAlignment.center,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(_nome,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: const TextStyle(
                      color: mixBarraTexto,
                      fontSize: 14,
                      fontWeight: FontWeight.w600)),
              Text(
                  'ID ${formatID(widget.id)} · ${pronta ? 'Conectado' : 'Conectando...'}',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: const TextStyle(color: mixBarraNumero, fontSize: 12)),
            ],
          ),
        ),
      ];

  List<Widget> _acoes(FfiModel modelo, bool pronta, double largura) {
    final comTexto = largura > 1080;
    final pi = modelo.pi;
    return [
      if (pronta && largura > 720) _tempo(),
      if (pronta) ...[
        if (modelo.keyboard && !modelo.viewOnly && pi.sasEnabled)
          _botao(Icons.keyboard_outlined, 'Ctrl+Alt+Del', comTexto,
              () => bind.sessionCtrlAltDel(sessionId: sessionId)),
        _botao(Icons.folder_open_outlined, 'Arquivos', comTexto, _arquivos),
        _botao(Icons.chat_outlined, 'Chat', comTexto, _chat),
        if (pi.displaysCount.value > 1)
          _MonitorMenu(
              id: widget.id,
              ffi: ffi,
              edge: _ToolbarEdge.top,
              setRemoteState: (f) => setState(f)),
        _ControlMenu(id: widget.id, ffi: ffi, state: widget.estado),
        _DisplayMenu(
            id: widget.id,
            ffi: ffi,
            state: widget.estado,
            setFullscreen: (v) => stateGlobal.setFullscreen(v)),
        _botao(Icons.fullscreen, 'Tela cheia', false,
            () => stateGlobal.setFullscreen(true)),
      ],
      const SizedBox(width: 8),
      Tooltip(
        message: 'Encerrar sessão',
        child: TextButton.icon(
          style: TextButton.styleFrom(
              backgroundColor: mixCorErro,
              foregroundColor: Colors.white,
              minimumSize: const Size(0, 36),
              padding: const EdgeInsets.symmetric(horizontal: 14),
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(6))),
          onPressed: () => closeConnection(id: widget.id),
          icon: const Icon(Icons.call_end, size: 18),
          label: Text(comTexto ? 'Encerrar sessão' : 'Encerrar'),
        ),
      ),
    ];
  }

  Widget _tempo() => Container(
        margin: const EdgeInsets.only(right: 4),
        padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
        decoration: BoxDecoration(
            color: mixBarraCaixa, borderRadius: BorderRadius.circular(8)),
        child: Obx(() {
          final inicio =
              _mixInicios.putIfAbsent(sessionId.toString(), () => _agora.value);
          final passado = _agora.value.difference(inicio);
          return Text(
              formatDurationToTime(passado.isNegative ? Duration.zero : passado),
              style: const TextStyle(
                  color: mixBarraTexto,
                  fontSize: 12,
                  fontWeight: FontWeight.w600,
                  fontFeatures: [FontFeature.tabularFigures()]));
        }),
      );

  Widget _botao(IconData icone, String texto, bool comTexto, VoidCallback acao) =>
      Padding(
        padding: const EdgeInsets.symmetric(horizontal: 3),
        child: Tooltip(
          message: texto,
          child: TextButton(
            style: ButtonStyle(
              minimumSize: const MaterialStatePropertyAll(Size(36, 36)),
              padding: MaterialStatePropertyAll(
                  EdgeInsets.symmetric(horizontal: comTexto ? 12 : 8)),
              foregroundColor: const MaterialStatePropertyAll(mixBarraTexto),
              backgroundColor: MaterialStateProperty.resolveWith((s) =>
                  s.contains(MaterialState.hovered)
                      ? mixBarraCaixaAtiva
                      : mixBarraCaixa),
              shape: MaterialStatePropertyAll(RoundedRectangleBorder(
                  borderRadius: BorderRadius.circular(6))),
            ),
            onPressed: acao,
            child: Row(mainAxisSize: MainAxisSize.min, children: [
              Icon(icone, size: 18),
              if (comTexto) ...[
                const SizedBox(width: 6),
                Text(texto, style: const TextStyle(fontSize: 12)),
              ],
            ]),
          ),
        ),
      );
}
