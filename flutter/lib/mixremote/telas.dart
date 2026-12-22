// Tela inicial das duas variantes, instalação com o termo e "Sobre".
import 'dart:async';
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_hbb/common.dart';
import 'package:flutter_hbb/common/formatter/id_formatter.dart';
import 'package:flutter_hbb/consts.dart';
import 'package:flutter_hbb/desktop/pages/desktop_tab_page.dart';
import 'package:flutter_hbb/models/platform_model.dart';
import 'package:get/get.dart';
import 'package:url_launcher/url_launcher_string.dart';
import 'package:window_manager/window_manager.dart';

import 'mixremote.dart';
import 'variante.dart';

const _texto = Color(0xFF1A1B23);
const _textoFraco = Color(0xFF434655);
const _fundo = Color(0xFFF5F8FF);
const _borda = Color(0xFFC4C5D7);

/// Conteúdo da janela principal.
class MixInicio extends StatefulWidget {
  const MixInicio({Key? key}) : super(key: key);

  @override
  State<MixInicio> createState() => _MixInicioState();
}

class _MixInicioState extends State<MixInicio> {
  @override
  void initState() {
    super.initState();
    if (mixCliente) {
      WidgetsBinding.instance.addPostFrameCallback(
          (_) => windowManager.setSize(getIncomingOnlyHomeSize()));
    }
  }

  @override
  Widget build(BuildContext context) => _Moldura(
        child: !bind.mainIsInstalled()
            ? const _Instalar()
            : mixCliente
                ? const _Cliente()
                : const _Tecnico(),
      );
}

/// Janela aberta com `--install`.
class MixPaginaInstalar extends StatelessWidget {
  const MixPaginaInstalar({Key? key}) : super(key: key);

  @override
  Widget build(BuildContext context) => const Scaffold(
      body: Center(
          child: SizedBox(width: 480, child: _Moldura(child: _Instalar()))));
}

/// Fundo claro fixo, para o logotipo ficar legível também no tema escuro do Windows.
class _Moldura extends StatelessWidget {
  final Widget child;
  const _Moldura({required this.child});

  @override
  Widget build(BuildContext context) {
    final tema = ThemeData.light().copyWith(
      colorScheme: const ColorScheme.light(primary: mixCorPrimaria, error: mixCorErro),
      elevatedButtonTheme: ElevatedButtonThemeData(
          style: ElevatedButton.styleFrom(
              backgroundColor: mixCorPrimaria,
              foregroundColor: Colors.white,
              minimumSize: const Size(0, 44))),
    );
    return Theme(
      data: tema,
      child: Material(
        color: _fundo,
        child: Column(children: [
          Expanded(
              child: Center(
                  child: ConstrainedBox(
                      constraints: const BoxConstraints(maxWidth: 480),
                      child: Padding(
                          padding: const EdgeInsets.fromLTRB(24, 16, 24, 8),
                          child: child)))),
          Padding(
            padding: const EdgeInsets.only(bottom: 8),
            child: Wrap(alignment: WrapAlignment.center, spacing: 8, children: [
              TextButton(
                  onPressed: () => showDialog(
                      context: context,
                      builder: (_) => Theme(
                          data: tema,
                          child: AlertDialog(
                            content: const SizedBox(width: 460, child: MixSobre()),
                            actions: [
                              TextButton(
                                  onPressed: () => Navigator.of(context, rootNavigator: true).pop(),
                                  child: const Text('Fechar'))
                            ],
                          ))),
                  child: const Text('Sobre e licença')),
              if (mixTecnico && bind.mainIsInstalled())
                TextButton(
                    onPressed: DesktopTabPage.onAddSetting,
                    child: const Text('Configurações')),
            ]),
          ),
        ]),
      ),
    );
  }
}

Widget _logo([double altura = 88]) =>
    Image.asset('assets/logo.png', height: altura, semanticLabel: 'Mix Solução');

Widget _titulo(String t) => Text(t,
    textAlign: TextAlign.center,
    style: const TextStyle(fontSize: 20, fontWeight: FontWeight.w600, color: _texto));

Widget _paragrafo(String t, {Color cor = _textoFraco}) => Text(t,
    textAlign: TextAlign.center, style: TextStyle(fontSize: 14, height: 1.4, color: cor));

Widget _caixaDoTermo() => Container(
      decoration: BoxDecoration(
          color: Colors.white,
          border: Border.all(color: _borda),
          borderRadius: BorderRadius.circular(8)),
      child: SingleChildScrollView(
          padding: const EdgeInsets.all(12),
          child: SelectableText(mixInfo.termo,
              style: const TextStyle(fontSize: 13, height: 1.45, color: _texto))),
    );

// ---------------------------------------------------------------- instalação

class _Instalar extends StatefulWidget {
  const _Instalar();

  @override
  State<_Instalar> createState() => _InstalarState();
}

class _InstalarState extends State<_Instalar> {
  // Sempre começa desmarcado: o aceite é um ato da pessoa.
  bool _aceito = false;
  bool _instalando = false;

  Future<void> _instalar() async {
    setState(() => _instalando = true);
    if (mixCliente) await mixGuardarAceite(true);
    // O programa fecha sozinho ao terminar e abre a versão instalada.
    bind.installInstallMe(
        options: ' startmenu desktopicon', path: bind.installInstallPath());
  }

  @override
  Widget build(BuildContext context) => Column(
        mainAxisAlignment: MainAxisAlignment.center,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          _logo(64),
          const SizedBox(height: 12),
          _titulo(mixCliente ? 'Autorização de acesso' : 'Instalar o $mixNome'),
          const SizedBox(height: 12),
          if (mixCliente) ...[
            Expanded(child: _caixaDoTermo()),
            CheckboxListTile(
              value: _aceito,
              contentPadding: EdgeInsets.zero,
              controlAffinity: ListTileControlAffinity.leading,
              title: const Text('Li e autorizo o acesso a este computador',
                  style: TextStyle(fontSize: 14)),
              onChanged:
                  _instalando ? null : (v) => setState(() => _aceito = v == true),
            ),
          ] else
            _paragrafo(
                'A instalação registra os links do portal neste computador. Depois, clique em Conectar no portal.'),
          const SizedBox(height: 8),
          ElevatedButton(
              onPressed: _instalando || (mixCliente && !_aceito) ? null : _instalar,
              child: Text(_instalando
                  ? 'Instalando...'
                  : mixCliente
                      ? 'Autorizar e instalar'
                      : 'Instalar')),
          TextButton(
              onPressed: _instalando ? null : () => exit(0),
              child: Text(mixCliente ? 'Não autorizo' : 'Cancelar')),
        ],
      );
}

// ---------------------------------------------------------------- técnico

class _Tecnico extends StatelessWidget {
  const _Tecnico();

  @override
  Widget build(BuildContext context) => Obx(() => Column(
        mainAxisAlignment: MainAxisAlignment.center,
        mainAxisSize: MainAxisSize.min,
        children: [
          _logo(120),
          const SizedBox(height: 24),
          _titulo(mixAbrindo.value ? 'Abrindo o acesso...' : 'Pronto para conectar'),
          const SizedBox(height: 8),
          _paragrafo(
              'Escolha o computador no portal e clique em Conectar. A tela remota abre aqui.'),
          if (mixErroDoLink.value.isNotEmpty) ...[
            const SizedBox(height: 16),
            _paragrafo(mixErroDoLink.value, cor: mixCorErro),
          ],
          const SizedBox(height: 24),
          ElevatedButton.icon(
              onPressed: () => launchUrlString(mixInfo.portal),
              icon: const Icon(Icons.open_in_new, size: 18),
              label: const Text('Abrir o portal')),
        ],
      ));
}

// ---------------------------------------------------------------- cliente

class _Cliente extends StatefulWidget {
  const _Cliente();

  @override
  State<_Cliente> createState() => _ClienteState();
}

class _ClienteState extends State<_Cliente> {
  final _codigo = TextEditingController();
  Timer? _timer;
  MixEstado? _estado;
  bool _aceito = mixTermoAceito();
  bool _verTermo = false;
  bool _trocarCodigo = false;
  // Espera o serviço mostrar que recebeu o código.
  bool _enviando = false;

  @override
  void initState() {
    super.initState();
    _ler();
    _timer = Timer.periodic(const Duration(seconds: 1), (_) => _ler());
  }

  @override
  void dispose() {
    _timer?.cancel();
    _codigo.dispose();
    super.dispose();
  }

  Future<void> _ler() async {
    MixEstado? e;
    try {
      e = await MixEstado.ler();
    } catch (_) {
      e = null;
    }
    if (!mounted) return;
    setState(() {
      if (e != null && e.online) _trocarCodigo = false;
      _estado = e;
    });
  }

  Future<void> _ativar() async {
    final codigo = _codigo.text.trim();
    if (codigo.isEmpty) return;
    setState(() => _enviando = true);
    await mixGuardarAceite(true);
    await mixCadastrar(codigo);
    _codigo.clear();
    await Future.delayed(const Duration(seconds: 2));
    if (mounted) setState(() => _enviando = false);
  }

  Future<void> _revogar() async {
    final sim = await showDialog<bool>(
      context: context,
      builder: (c) => AlertDialog(
        title: const Text('Revogar o acesso?'),
        content: const Text(
            'Quem estiver conectado será desconectado agora, e a equipe da Mix Solução não poderá mais acessar este computador. Para voltar a usar, será preciso um novo código de instalação.'),
        actions: [
          TextButton(onPressed: () => Navigator.pop(c, false), child: const Text('Cancelar')),
          TextButton(
              onPressed: () => Navigator.pop(c, true),
              child: const Text('Revogar', style: TextStyle(color: mixCorErro))),
        ],
      ),
    );
    if (sim != true) return;
    await mixRevogar();
    // Uma nova ativação pede o aceite outra vez.
    await mixGuardarAceite(false);
    if (mounted) setState(() => (_aceito, _verTermo) = (false, false));
  }

  @override
  Widget build(BuildContext context) {
    final e = _estado;
    if (e == null) {
      return Column(mainAxisAlignment: MainAxisAlignment.center, children: [
        _logo(),
        const SizedBox(height: 24),
        const SizedBox(width: 24, height: 24, child: CircularProgressIndicator(strokeWidth: 3)),
        const SizedBox(height: 12),
        _paragrafo('Iniciando o serviço do MixRemote...'),
      ]);
    }
    return e.autorizado && !_trocarCodigo ? _painel(e) : _ativacao(e);
  }

  Widget _ativacao(MixEstado e) {
    final ocupado = e.ocupado || _enviando;
    final mostrarTermo = !mixTermoAceito() || _verTermo;
    return Column(
      mainAxisAlignment: MainAxisAlignment.center,
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        _logo(64),
        const SizedBox(height: 12),
        _titulo('Ativar este computador'),
        const SizedBox(height: 8),
        if (mostrarTermo) ...[
          Expanded(child: _caixaDoTermo()),
          CheckboxListTile(
            value: _aceito,
            contentPadding: EdgeInsets.zero,
            controlAffinity: ListTileControlAffinity.leading,
            title: const Text('Li e autorizo o acesso a este computador',
                style: TextStyle(fontSize: 14)),
            onChanged: ocupado ? null : (v) => setState(() => _aceito = v == true),
          ),
        ] else ...[
          _paragrafo('Digite o código de instalação informado pela equipe da Mix Solução.'),
          TextButton(
              onPressed: () => setState(() => _verTermo = true),
              child: const Text('Ver o termo aceito')),
        ],
        const SizedBox(height: 8),
        TextField(
          controller: _codigo,
          enabled: !ocupado,
          autocorrect: false,
          textAlign: TextAlign.center,
          textCapitalization: TextCapitalization.characters,
          inputFormatters: [LengthLimitingTextInputFormatter(40)],
          decoration: const InputDecoration(
              labelText: 'Código de instalação',
              border: OutlineInputBorder(),
              filled: true,
              fillColor: Colors.white),
          onSubmitted: (_) => _aceito && !ocupado ? _ativar() : null,
        ),
        if (e.erro.isNotEmpty) ...[
          const SizedBox(height: 8),
          _paragrafo(e.erro, cor: mixCorErro),
        ],
        const SizedBox(height: 12),
        ElevatedButton(
            onPressed: ocupado || !_aceito ? null : _ativar,
            child: Text(ocupado ? 'Ativando...' : 'Ativar')),
      ],
    );
  }

  Widget _painel(MixEstado e) {
    final emUso = e.tecnicos.isNotEmpty;
    final (cor, texto) = emUso
        ? (mixCorAviso, '${e.tecnicos.join(', ')} com acesso agora')
        : e.online
            ? (mixCorSucesso, 'Pronto para receber suporte')
            : (_textoFraco, 'Sem ligação com a plataforma. Tentando de novo...');
    return Column(
      mainAxisAlignment: MainAxisAlignment.center,
      children: [
        _logo(),
        const SizedBox(height: 24),
        const Text('NÚMERO DESTE COMPUTADOR',
            style: TextStyle(fontSize: 12, letterSpacing: 0.8, color: _textoFraco)),
        const SizedBox(height: 4),
        SelectableText(formatID(e.id),
            style: const TextStyle(
                fontSize: 30,
                fontWeight: FontWeight.w600,
                color: _texto,
                fontFeatures: [FontFeature.tabularFigures()])),
        const SizedBox(height: 16),
        Row(mainAxisAlignment: MainAxisAlignment.center, children: [
          Icon(Icons.circle, size: 10, color: cor),
          const SizedBox(width: 8),
          Flexible(child: _paragrafo(texto, cor: cor)),
        ]),
        if (e.empresa.isNotEmpty) ...[
          const SizedBox(height: 4),
          _paragrafo(e.empresa),
        ],
        if (e.erro.isNotEmpty) ...[
          const SizedBox(height: 12),
          _paragrafo(e.erro, cor: mixCorErro),
          TextButton(
              onPressed: () => setState(() => _trocarCodigo = true),
              child: const Text('Informar um novo código')),
        ],
        const SizedBox(height: 28),
        OutlinedButton(
            style: OutlinedButton.styleFrom(
                foregroundColor: mixCorErro,
                side: const BorderSide(color: mixCorErro),
                minimumSize: const Size(200, 44)),
            onPressed: _revogar,
            child: const Text('Revogar acesso')),
      ],
    );
  }
}

// ---------------------------------------------------------------- sobre

/// Avisos exigidos pela AGPL-3.0. Não retire os créditos do RustDesk.
class MixSobre extends StatelessWidget {
  const MixSobre({Key? key}) : super(key: key);

  Widget _link(String texto, String endereco) => Align(
        alignment: Alignment.centerLeft,
        child: InkWell(
          onTap: () => launchUrlString(endereco),
          child: Padding(
              padding: const EdgeInsets.symmetric(vertical: 6),
              child: Text(texto,
                  style: const TextStyle(
                      color: mixCorPrimaria, decoration: TextDecoration.underline))),
        ),
      );

  @override
  Widget build(BuildContext context) => FutureBuilder<String>(
        future: bind.mainGetVersion(),
        builder: (_, versao) => SingleChildScrollView(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            mainAxisSize: MainAxisSize.min,
            children: [
              Text('${mixInfo.nome} ${versao.data ?? ''}',
                  style: const TextStyle(fontSize: 18, fontWeight: FontWeight.w600)),
              const SizedBox(height: 12),
              const SelectableText(
                  'Programa de suporte da Mix Solução, baseado no RustDesk 1.5.5 e modificado a partir de dezembro de 2026.\n\n'
                  'Copyright © 2026 Purslane Tech Pte. Ltd. e colaboradores do RustDesk.\n'
                  'Modificações: Mix Solução.\n\n'
                  'Software livre sob a licença GNU AGPL-3.0: você pode usar, estudar, modificar e distribuir nos termos dela. '
                  'É fornecido sem nenhuma garantia.\n\n'
                  'Este programa não é um produto oficial do RustDesk nem tem o apoio da equipe dele.'),
              const SizedBox(height: 12),
              _link('Código-fonte deste programa', mixInfo.codigoFonte),
              _link('Texto da licença AGPL-3.0', 'https://www.gnu.org/licenses/agpl-3.0.html'),
              _link('Projeto original: RustDesk', 'https://github.com/rustdesk/rustdesk'),
            ],
          ),
        ),
      );
}
