// Liga a tela do MixRemote Cliente ao programa.
import 'dart:async';
import 'dart:convert';
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_hbb/common.dart';
import 'package:flutter_hbb/consts.dart';
import 'package:flutter_hbb/desktop/pages/desktop_home_page.dart' show setPasswordDialog;
import 'package:flutter_hbb/desktop/pages/desktop_tab_page.dart';
import 'package:flutter_hbb/models/platform_model.dart';
import 'package:flutter_hbb/models/server_model.dart' show kUsePermanentPassword;
import 'package:flutter_hbb/models/state_model.dart';
import 'package:flutter_hbb/utils/multi_window_manager.dart';
import 'package:window_manager/window_manager.dart';

import 'estilo.dart';
import 'janela.dart';
import 'tela_cliente.dart';

const _permissoes = [kOptionEnableKeyboard, kOptionEnableClipboard, kOptionEnableFileTransfer];

class MixCliente extends StatefulWidget {
  const MixCliente({super.key});
  @override
  State<MixCliente> createState() => _MixClienteState();
}

class _MixClienteState extends State<MixCliente> {
  Timer? _relogio;
  Ligacao _ligacao = Ligacao.conectando;
  int _tecnicos = 0;
  String _versao = '', _erro = '';

  /// O programa instalado, quando esta janela foi aberta pelo arquivo de instalação. O serviço do Windows só
  /// conversa com o instalado, então aqui não dá para mostrar o ID nem a senha.
  String _instalado = '';

  @override
  void initState() {
    super.initState();
    gFFI.serverModel.addListener(_mudou);
    bind.mainGetVersion().then((v) => _versao = v);
    // Depois que o programa restaura a posição guardada: aqui o tamanho é fixo.
    Future.delayed(const Duration(milliseconds: 800), () async {
      if (isInHomePage()) await windowManager.setSize(getIncomingOnlyHomeSize());
      await ajustarJanela(getIncomingOnlyHomeSize());
    });
    _relogio = periodic_immediate(const Duration(seconds: 1), _atualizar);
  }

  @override
  void dispose() {
    _relogio?.cancel();
    gFFI.serverModel.removeListener(_mudou);
    super.dispose();
  }

  void _mudou() {
    if (mounted) setState(() {});
  }

  /// O mesmo que o aviso de situação da tela original (OnlineStatusWidget) fazia.
  Future<void> _atualizar() async {
    _instalado = bind.mainGetCommonSync(key: 'mix-instalado');
    final s = jsonDecode(await bind.mainGetConnectStatus()) as Map<String, dynamic>;
    final n = s['status_num'];
    stateGlobal.svcStatus.value = n == 1
        ? SvcStatus.ready
        : n == 0
            ? SvcStatus.connecting
            : SvcStatus.notReady;
    _tecnicos = s['video_conn_count'] is int ? s['video_conn_count'] : 0;
    stateGlobal.videoConnCount.value = _tecnicos;
    _ligacao = _instalado.isNotEmpty && n != 0 && n != 1
        ? Ligacao.arquivo
        : mainGetBoolOptionSync(kOptionStopService)
        ? Ligacao.parada
        : n == 1
            ? Ligacao.pronta
            : n == 0
                ? Ligacao.conectando
                : Ligacao.semServidor;
    _erro = await bind.mainGetError();
    _mudou();
  }

  /// No programa instalado, dar mais acesso pede a confirmação de administrador do Windows.
  Future<bool> _autorizado() async => !bind.mainIsInstalled() || await callMainCheckSuperUserPermission();

  Future<void> _permitir(String opcao, bool valor) async {
    if (valor && !await _autorizado()) return;
    await mainSetBoolOption(opcao, valor);
    _mudou();
  }

  void _copiar() {
    final senha = _senha;
    Clipboard.setData(
        ClipboardData(text: 'ID: ${idBonito(_id)}${senha.isEmpty ? '' : '\nSenha: $senha'}'));
    showToast('Código copiado');
  }

  String get _id {
    final id = gFFI.serverModel.serverId.text.replaceAll(' ', '');
    return RegExp(r'^[\w-]{6,}$').hasMatch(id) ? id : '';
  }

  String get _senha {
    final m = gFFI.serverModel;
    if (m.approveMode == 'click' || m.verificationMethod == kUsePermanentPassword) return '';
    final s = m.serverPasswd.text.trim();
    return s == '-' ? '' : s;
  }

  Future<void> _instalar() async {
    await rustDeskWinManager.closeAllSubWindows();
    if (bind.mainIsInstalled()) {
      bind.mainUpdateMe();
    } else {
      bind.mainGotoInstall();
    }
  }

  Future<void> _abrirInstalado() async {
    try {
      await Process.start(_instalado, [], mode: ProcessStartMode.detached);
      await windowManager.close();
    } catch (e) {
      showToast('Não abriu. Use o ícone do MixRemote no menu Iniciar.');
    }
  }

  @override
  Widget build(BuildContext context) => TelaCliente(
      dados: DadosCliente(
          id: _id,
          senha: _senha,
          computador: Platform.localHostname,
          versao: _versao.isEmpty ? '' : 'v$_versao',
          ligacao: _ligacao,
          tecnicos: _tecnicos,
          instalado: bind.mainIsInstalled(),
          atualizar: bind.mainIsInstalled() && bind.mainIsInstalledLowerVersion(),
          aviso: _erro.isEmpty ? null : translate(_erro),
          permissoes: {for (final p in _permissoes) p: mainGetBoolOptionSync(p)}),
      acoes: AcoesCliente(
          copiar: _copiar,
          novaSenha: () => bind.mainUpdateTemporaryPassword(),
          senhaFixa: () async {
            if (await _autorizado()) setPasswordDialog();
          },
          instalar: _instalar,
          abrirInstalado: _abrirInstalado,
          reinstalar: bind.mainGotoInstall,
          ligar: () => start_service(true),
          configurar: () => DesktopTabPage.onAddSetting(),
          permitir: _permitir));
}
