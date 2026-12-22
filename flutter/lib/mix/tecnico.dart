// Liga a tela do MixRemote Técnico ao programa e ao painel administrativo.
import 'dart:async';
import 'dart:convert';
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_hbb/common.dart';
import 'package:flutter_hbb/consts.dart';
import 'package:flutter_hbb/desktop/pages/desktop_setting_page.dart';
import 'package:flutter_hbb/desktop/pages/desktop_tab_page.dart';
import 'package:flutter_hbb/models/peer_model.dart';
import 'package:flutter_hbb/models/platform_model.dart';
import 'package:flutter_hbb/models/state_model.dart';
import 'package:flutter_hbb/utils/http_service.dart' as http;
import 'package:flutter_hbb/utils/multi_window_manager.dart';
import 'package:get/get.dart';
import 'package:window_manager/window_manager.dart';

import 'estilo.dart';
import 'janela.dart';
import 'tela_tecnico.dart';

const _token = 'mix-token', _lista = 'mix-lista';
final _idValido = RegExp(r'^[A-Za-z0-9_-]{6,24}$');

class MixTecnico extends StatefulWidget {
  const MixTecnico({super.key});
  @override
  State<MixTecnico> createState() => _MixTecnicoState();
}

class _MixTecnicoState extends State<MixTecnico> with WindowListener {
  Map<String, dynamic>? _painel;
  String? _aviso, _servidor;
  int? _latencia;
  Set<String> _favoritos = {};
  String _versao = '';
  bool _minimizada = false, _buscando = false;
  final List<Timer> _relogios = [];

  @override
  void initState() {
    super.initState();
    windowManager.addListener(this);
    gFFI.recentPeersModel.addListener(_mudou);
    if (_codigo.isNotEmpty) {
      try {
        _painel = jsonDecode(bind.mainGetLocalOption(key: _lista));
      } catch (_) {}
    }
    bind.mainGetVersion().then((v) => _atualizarTela(() => _versao = v));
    // Depois que o programa restaura a posição guardada.
    Future.delayed(const Duration(milliseconds: 800), () => ajustarJanela(const Size(1320, 820)));
    _lerFavoritos();
    bind.mainLoadRecentPeers();
    _relogios
      ..add(periodic_immediate(const Duration(seconds: 10), _medir))
      ..add(periodic_immediate(const Duration(seconds: 10), _buscar))
      ..add(periodic_immediate(const Duration(seconds: 20), _consultarRecentes));
  }

  @override
  void dispose() {
    for (final r in _relogios) {
      r.cancel();
    }
    gFFI.recentPeersModel.removeListener(_mudou);
    windowManager.removeListener(this);
    super.dispose();
  }

  void _mudou() => _atualizarTela(() {});
  void _atualizarTela(VoidCallback f) {
    if (mounted) setState(f);
  }

  // A tela original (ConnectionPage) cuidava destes avisos da janela.
  @override
  void onWindowEvent(String eventName) {
    super.onWindowEvent(eventName);
    if (eventName == 'minimize') {
      _minimizada = true;
    } else if (eventName == 'maximize' || eventName == 'restore') {
      if (_minimizada && isWindows) Get.forceAppUpdate();
      _minimizada = false;
    }
  }

  @override
  void onWindowEnterFullScreen() => stateGlobal.resizeEdgeSize.value = 0;
  @override
  void onWindowLeaveFullScreen() => stateGlobal.resizeEdgeSize.value =
      stateGlobal.isMaximized.isTrue ? kMaximizeEdgeSize : windowResizeEdgeSize;
  @override
  void onWindowClose() {
    super.onWindowClose();
    bind.mainOnMainWindowClose();
  }

  @override
  void onWindowFocus() {
    bind.mainLoadRecentPeers();
    _lerFavoritos();
  }

  // ---------------------------------------------------------------- servidor
  String get _codigo => bind.mainGetLocalOption(key: _token);

  Future<void> _medir() async {
    if (_minimizada) return;
    // O endereço do painel sai do servidor informado, nas configurações ou no nome do arquivo.
    // A porta do servidor de ID é a do painel mais 2.
    final painel = Uri.tryParse(await bind.mainGetApiServer());
    final s = painel == null || painel.host.endsWith('rustdesk.com') ? '' : painel.host;
    int? ms;
    if (s.isNotEmpty) {
      final relogio = Stopwatch()..start();
      try {
        final c = await Socket.connect(s, painel!.port + 2, timeout: const Duration(seconds: 4));
        ms = relogio.elapsedMilliseconds;
        c.destroy();
      } catch (_) {}
    }
    _atualizarTela(() {
      _servidor = s;
      _latencia = ms;
    });
  }

  Future<dynamic> _pedir(String acao, {Map<String, dynamic>? corpo, String? token}) async {
    final base = await bind.mainGetApiServer();
    final uri = Uri.parse('$base/tec/$acao');
    // Sem servidor configurado, o endereço padrão é o do RustDesk: a senha e o código não vão para lá.
    if (uri.host.endsWith('rustdesk.com')) throw const SocketException('Sem servidor');
    final cab = {
      'Content-Type': 'application/json',
      if (token != null) 'Authorization': 'Bearer $token',
    };
    final r = corpo == null
        ? await http.get(uri, headers: cab)
        : await http.post(uri, headers: cab, body: jsonEncode(corpo));
    final v = jsonDecode(decode_http_response(r));
    if (r.statusCode == 200) return v;
    throw _Recusado(r.statusCode, v is Map ? '${v['erro'] ?? ''}' : '');
  }

  Future<void> _buscar() async {
    final token = _codigo;
    if (token.isEmpty || _buscando || _minimizada) return;
    _buscando = true;
    try {
      final v = await _pedir('lista', token: token);
      if (token != _codigo) return;
      final texto = jsonEncode(v);
      if (texto != bind.mainGetLocalOption(key: _lista)) {
        await bind.mainSetLocalOption(key: _lista, value: texto);
      }
      _atualizarTela(() {
        _painel = v;
        _aviso = null;
      });
    } on _Recusado catch (e) {
      if (token != _codigo) return;
      if (e.codigo == 401) {
        await _esquecer();
        _atualizarTela(() => _aviso = 'O seu acesso terminou. Entre de novo para ver as empresas.');
      } else {
        _atualizarTela(() => _aviso = 'O painel recusou o pedido. A lista pode estar desatualizada.');
      }
    } catch (_) {
      if (token != _codigo) return;
      _atualizarTela(() => _aviso = 'Sem contato com o painel. A lista pode estar desatualizada.');
    } finally {
      _buscando = false;
      // Quem entrou durante o pedido não espera a próxima volta do relógio.
      if (token != _codigo) unawaited(_buscar());
    }
  }

  Future<void> _esquecer() async {
    await bind.mainSetLocalOption(key: _token, value: '');
    await bind.mainSetLocalOption(key: _lista, value: '');
    await bind.mainSetLocalOption(key: 'user_info', value: '');
    _atualizarTela(() => _painel = null);
  }

  Future<void> _sair() async {
    final token = _codigo;
    await _esquecer();
    _atualizarTela(() => _aviso = null);
    try {
      await _pedir('sair', corpo: {}, token: token);
    } catch (_) {
      // Sem rede, o código vence sozinho no servidor.
    }
  }

  void _entrar() {
    if (_servidor == '') return _abrirRede();
    abrirJanela<void>(context, 'Entrar', (c) => _Entrada(aoEntrar: (usuario, senha) async {
          try {
            final v = await _pedir('entrar',
                corpo: {'usuario': usuario, 'senha': senha, 'programa': await bind.mainGetMyId()});
            await bind.mainSetLocalOption(key: _token, value: v['token']);
            // É o nome que o cliente vê na janela de aviso.
            await bind.mainSetLocalOption(
                key: 'user_info', value: jsonEncode({'name': v['usuario'], 'display_name': v['nome']}));
            _atualizarTela(() => _painel = {'nome': v['nome'], 'usuario': v['usuario'], 'empresas': [], 'computadores': []});
            unawaited(_buscar());
            return null;
          } on _Recusado catch (e) {
            return e.texto.isEmpty ? 'O painel recusou o pedido.' : e.texto;
          } catch (_) {
            return 'O painel não respondeu. Confira se o servidor está ligado e atualizado.';
          }
        }));
  }

  // ---------------------------------------------------------------- computadores deste programa
  Future<void> _lerFavoritos() async {
    final f = (await bind.mainGetFav()).toSet();
    _atualizarTela(() => _favoritos = f);
  }

  Future<void> _favoritar(String id) async {
    final f = (await bind.mainGetFav()).toList();
    if (!f.remove(id)) f.add(id);
    await bind.mainStoreFav(favs: f);
    await _lerFavoritos();
  }

  Future<void> _consultarRecentes() async {
    if (_minimizada || (_servidor ?? '').isEmpty) return;
    final ids = gFFI.recentPeersModel.peers.map((p) => p.id).toList();
    if (ids.isNotEmpty) await bind.queryOnlines(ids: ids);
  }

  void _abrirRede() => DesktopTabPage.onAddSetting(initialPage: SettingsTabKey.network);

  void _conectar(String id, {bool arquivos = false}) => connect(context, id, isFileTransfer: arquivos);

  DadosTecnico _dados() {
    final p = _painel;
    final empresas = [
      for (final e in (p?['empresas'] as List? ?? [])) Empresa(e['id'], '${e['nome']}', '${e['observacao'] ?? ''}')
    ];
    final nomes = {for (final e in empresas) e.id: e.nome};
    final agora = p?['agora'] as int? ?? 0;
    // Sem contato com o painel, ligado ou desligado vira palpite: mostra só o último sinal.
    final pcs = <Pc>[
      for (final c in (p?['computadores'] as List? ?? []))
        // Um IP ou "ID@outro servidor" levaria o técnico, sem aviso, para fora do nosso servidor.
        if (_idValido.hasMatch('${c['id']}')) Pc(
            id: '${c['id']}',
            nome: [c['apelido'], c['nome'], idBonito('${c['id']}')].firstWhere((x) => '${x ?? ''}'.isNotEmpty),
            ip: '${c['ip'] ?? ''}',
            sistema: '${c['sistema'] ?? ''}'.replaceFirst(RegExp(r'^[^/]* / '), ''),
            usuario: '${c['usuario'] ?? ''}',
            empresa: c['empresa'],
            empresaNome: nomes[c['empresa']] ?? '',
            visto: c['visto'] == null ? null : (agora - (c['visto'] as int)).clamp(0, 1 << 40),
            tecnico: c['tecnico'],
            desempenho: c['desempenho'],
            estado: c['visto'] == null
                ? Estado.aguardando
                : c['ligado'] != true || _aviso != null
                    ? Estado.offline
                    : c['tecnico'] != null
                        ? Estado.sessao
                        : Estado.online)
    ];
    final conhecidos = {for (final x in pcs) x.id};
    final recentes = gFFI.recentPeersModel.peers;
    for (final Peer r in recentes) {
      if (conhecidos.contains(r.id)) continue;
      pcs.add(Pc(
          id: r.id,
          nome: r.alias.isNotEmpty ? r.alias : (r.hostname.isNotEmpty ? r.hostname : idBonito(r.id)),
          sistema: r.platform,
          usuario: r.username,
          estado: r.online ? Estado.online : Estado.offline));
    }
    return DadosTecnico(
        tecnico: p == null ? null : '${p['nome']}',
        temServidor: _servidor == null || _servidor!.isNotEmpty,
        aviso: _aviso,
        empresas: empresas,
        pcs: pcs,
        recentes: [for (final r in recentes) r.id],
        favoritos: _favoritos,
        latencia: _latencia,
        instalado: bind.mainIsInstalled(),
        atualizar: bind.mainIsInstalled() && bind.mainIsInstalledLowerVersion(),
        podeConectar: p?['pode']?['conectar'] ?? true,
        podeEditar: p?['pode']?['editar'] ?? false,
        versao: _versao);
  }

  void _editar(Pc pc) {
    final empresas = _dados().empresas;
    abrirJanela<void>(context, 'Nome e empresa', (c) => _Editar(pc, empresas, aoSalvar: (nome, empresa) async {
          try {
            await _pedir('computador', corpo: {'id': pc.id, 'apelido': nome, 'empresa': empresa}, token: _codigo);
            await _buscar();
            return null;
          } on _Recusado catch (e) {
            return e.texto.isEmpty ? 'O painel recusou o pedido.' : e.texto;
          } catch (_) {
            return 'O painel não respondeu. Tente de novo.';
          }
        }));
  }

  /// Cada técnico tem as suas abas, mesmo no mesmo computador.
  String get _abas => 'mix-abas-${_painel?['usuario'] ?? ''}';

  @override
  Widget build(BuildContext context) => TelaTecnico(
      key: ValueKey(_abas),
      dados: _dados(),
      abas: [
        for (final x in bind.mainGetLocalOption(key: _abas).split(','))
          if (int.tryParse(x) != null) int.parse(x)
      ],
      acoes: AcoesTecnico(
          conectar: _conectar,
          favoritar: _favoritar,
          editar: _editar,
          guardarAbas: (l) => bind.mainSetLocalOption(key: _abas, value: l.join(',')),
          entrar: _entrar,
          sair: _sair,
          configurar: () => DesktopTabPage.onAddSetting(),
          configurarServidor: _abrirRede,
          instalar: () async {
            await rustDeskWinManager.closeAllSubWindows();
            bind.mainIsInstalled() ? bind.mainUpdateMe() : bind.mainGotoInstall();
          },
          porId: () => abrirJanela<void>(context, 'Conectar pelo ID', (c) => _PorId(_conectar))));
}

class _Recusado implements Exception {
  final int codigo;
  final String texto;
  _Recusado(this.codigo, this.texto);
}

class _Entrada extends StatefulWidget {
  /// Devolve o aviso de erro, ou vazio quando entrou.
  final Future<String?> Function(String usuario, String senha) aoEntrar;
  const _Entrada({required this.aoEntrar});
  @override
  State<_Entrada> createState() => _EntradaState();
}

class _EntradaState extends State<_Entrada> {
  final _usuario = TextEditingController(), _senha = TextEditingController();
  String? _erro;
  bool _espera = false;

  @override
  void dispose() {
    _usuario.dispose();
    _senha.dispose();
    super.dispose();
  }

  Future<void> _enviar() async {
    if (_espera) return;
    if (_usuario.text.trim().isEmpty || _senha.text.isEmpty) {
      return setState(() => _erro = 'Preencha o usuário e a senha.');
    }
    setState(() => _espera = true);
    final erro = await widget.aoEntrar(_usuario.text.trim(), _senha.text);
    if (!mounted) return;
    if (erro == null) return Navigator.of(context).pop();
    setState(() {
      _erro = erro;
      _espera = false;
    });
  }

  @override
  Widget build(BuildContext context) => Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
        Text('Use o usuário criado para você no painel administrativo.', style: Mix.corpo(14, cor: Mix.suave)),
        const SizedBox(height: 16),
        TextField(controller: _usuario, autofocus: true, style: Mix.corpo(14), decoration: campo('Usuário'), onSubmitted: (_) => _enviar()),
        const SizedBox(height: 12),
        TextField(
            controller: _senha,
            obscureText: true,
            style: Mix.corpo(14),
            decoration: campo('Senha', erro: _erro),
            onSubmitted: (_) => _enviar()),
        const SizedBox(height: 20),
        Botao(_espera ? 'Entrando...' : 'Entrar', aoClicar: _espera ? null : _enviar),
      ]);
}

class _Editar extends StatefulWidget {
  final Pc pc;
  final List<Empresa> empresas;

  /// Devolve o aviso de erro, ou vazio quando salvou.
  final Future<String?> Function(String nome, int? empresa) aoSalvar;
  const _Editar(this.pc, this.empresas, {required this.aoSalvar});
  @override
  State<_Editar> createState() => _EditarState();
}

class _EditarState extends State<_Editar> {
  late final _nome = TextEditingController(text: widget.pc.nome);
  late int? _empresa = widget.pc.empresa;
  String? _erro;
  bool _espera = false;

  @override
  void dispose() {
    _nome.dispose();
    super.dispose();
  }

  Future<void> _salvar() async {
    if (_espera) return;
    setState(() => _espera = true);
    final erro = await widget.aoSalvar(_nome.text.trim(), _empresa);
    if (!mounted) return;
    if (erro == null) return Navigator.of(context).pop();
    setState(() {
      _erro = erro;
      _espera = false;
    });
  }

  @override
  Widget build(BuildContext context) => Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
        TextField(
            controller: _nome,
            autofocus: true,
            maxLength: 80,
            style: Mix.corpo(14),
            decoration: campo('Nome para a equipe', erro: _erro),
            onSubmitted: (_) => _salvar()),
        const SizedBox(height: 12),
        DropdownButtonFormField<int>(
            value: _empresa,
            isExpanded: true,
            style: Mix.corpo(14),
            decoration: campo('Empresa'),
            items: [
              for (final e in widget.empresas)
                DropdownMenuItem(value: e.id, child: Text(e.nome, overflow: TextOverflow.ellipsis))
            ],
            onChanged: (v) => _empresa = v),
        const SizedBox(height: 20),
        Botao(_espera ? 'Salvando...' : 'Salvar', aoClicar: _espera ? null : _salvar),
      ]);
}

class _PorId extends StatefulWidget {
  final void Function(String id, {bool arquivos}) conectar;
  const _PorId(this.conectar);
  @override
  State<_PorId> createState() => _PorIdState();
}

class _PorIdState extends State<_PorId> {
  final _id = TextEditingController();

  @override
  void dispose() {
    _id.dispose();
    super.dispose();
  }

  void _ir({bool arquivos = false}) {
    final id = _id.text.replaceAll(' ', '');
    if (id.isEmpty) return;
    Navigator.of(context).pop();
    widget.conectar(id, arquivos: arquivos);
  }

  @override
  Widget build(BuildContext context) => Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
        Text('É o número grande que aparece no MixRemote Cliente. A senha é pedida em seguida.',
            style: Mix.corpo(14, cor: Mix.suave)),
        const SizedBox(height: 16),
        TextField(
            controller: _id,
            autofocus: true,
            style: Mix.mono(20),
            decoration: campo('ID do computador'),
            onSubmitted: (_) => _ir()),
        const SizedBox(height: 20),
        Row(children: [
          Expanded(
              child: Botao('Enviar arquivos',
                  icone: Icons.folder_copy_outlined, tipo: TipoBotao.secundario, aoClicar: () => _ir(arquivos: true))),
          const SizedBox(width: 12),
          Expanded(child: Botao('Conectar', icone: Icons.cast_connected, aoClicar: _ir)),
        ]),
      ]);
}
