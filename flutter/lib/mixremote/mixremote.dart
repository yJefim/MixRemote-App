// Ligação das telas do MixRemote com o lado Rust (src/mixremote.rs).
import 'dart:async';
import 'dart:convert';
import 'dart:ffi' show Uint32, Uint32Pointer, nullptr;
import 'dart:io';

import 'package:ffi/ffi.dart';
import 'package:flutter/material.dart';
import 'package:flutter_hbb/common.dart';
import 'package:flutter_hbb/models/platform_model.dart';
import 'package:flutter_hbb/utils/multi_window_manager.dart';
import 'package:get/get.dart';
import 'package:win32/win32.dart' as win32;
import 'package:window_manager/window_manager.dart';
import 'package:window_size/window_size.dart' as window_size;

import 'variante.dart';

class MixInfo {
  final String variante, nome, portal, codigoFonte, termo, termoVersao;
  MixInfo._(Map<String, dynamic> v)
      : variante = v['variante'] ?? '',
        nome = v['nome'] ?? '',
        portal = v['portal'] ?? '',
        codigoFonte = v['codigoFonte'] ?? '',
        termo = v['termo'] ?? '',
        termoVersao = v['termoVersao'] ?? '';
}

final MixInfo mixInfo = MixInfo._(
    jsonDecode(bind.mainGetCommonSync(key: 'mixremote-info')));

/// Os dois lados precisam ter sido gerados para a mesma variante.
void mixConferirGeracao() {
  if (mixInfo.variante != mixVariante) {
    stderr.writeln('MixRemote: interface e biblioteca de variantes diferentes');
    exit(1);
  }
}

// ---------------------------------------------------------------- técnico

final RxString mixErroDoLink = ''.obs;
final RxBool mixAbrindo = false.obs;

/// Substitui os links do RustDesk. Só o portal inicia conexões.
bool mixAbrirLink({List<String>? cmdArgs, Uri? uri, String? uriString}) {
  final argumento =
      cmdArgs != null && cmdArgs.isNotEmpty ? cmdArgs.first : '';
  final link = (uri?.toString() ?? uriString ?? argumento).trim();
  final prefixo = bind.mainUriPrefixSync();
  if (!link.toLowerCase().startsWith(prefixo)) return false;
  if (link.substring(prefixo.length).replaceAll('/', '').isEmpty) {
    windowOnTop(null);
    return true;
  }
  if (!mixTecnico) return false;
  Future.delayed(Duration.zero, () => _conectar(link));
  return true;
}

Future<void> _conectar(String link) async {
  if (mixAbrindo.value) return;
  mixErroDoLink.value = '';
  mixAbrindo.value = true;
  try {
    final r = jsonDecode(await bind.mainGetCommon(key: 'mixremote-bilhete:$link'));
    final erro = r['erro'];
    if (erro == null) {
      // `ref` não é a senha: é uma referência de uso único que só o lado Rust resolve.
      await rustDeskWinManager.newRemoteDesktop(r['id'], password: r['ref']);
      return;
    }
    mixErroDoLink.value = erro.toString();
  } catch (e) {
    // O erro pode citar o link: não vai para o log.
    debugPrint('MixRemote: falha ao abrir o link (${e.runtimeType})');
    mixErroDoLink.value = 'Não foi possível abrir o acesso. Tente de novo pelo portal';
  } finally {
    mixAbrindo.value = false;
  }
  windowOnTop(null);
}

// ---------------------------------------------------------------- cliente

class MixEstado {
  final bool autorizado, online, ocupado;
  final String empresa, erro, id;
  final List<String> tecnicos;
  MixEstado._(Map<String, dynamic> v)
      : autorizado = v['autorizado'] == true,
        online = v['online'] == true,
        ocupado = v['ocupado'] == true,
        empresa = v['empresa'] ?? '',
        erro = v['erro'] ?? '',
        id = v['id'] ?? '',
        tecnicos = List<String>.from(v['tecnicos'] ?? const []);

  /// `null`: o serviço ainda não respondeu.
  static Future<MixEstado?> ler() async {
    final t = await bind.mainGetCommon(key: 'mixremote-estado');
    return t.isEmpty ? null : MixEstado._(jsonDecode(t));
  }
}

Future<void> mixCadastrar(String codigo) =>
    bind.mainSetCommon(key: 'mixremote-cadastrar', value: codigo);

Future<void> mixRevogar() =>
    bind.mainSetCommon(key: 'mixremote-revogar', value: '');

const _opcaoTermo = 'mixremote-termo';
bool mixTermoAceito() =>
    bind.mainGetLocalOption(key: _opcaoTermo) == mixInfo.termoVersao;
Future<void> mixGuardarAceite(bool aceito) => bind.mainSetLocalOption(
    key: _opcaoTermo, value: aceito ? mixInfo.termoVersao : '');

/// O aviso de conexão fica sempre na tela enquanto houver um técnico conectado:
/// se for minimizado, coberto ou arrastado para fora, volta.
void mixVigiarAviso() {
  if (!mixCliente) return;
  var ocupado = false;
  Timer.periodic(const Duration(seconds: 1), (_) async {
    if (ocupado || !gFFI.serverModel.clients.any((c) => !c.disconnected)) return;
    ocupado = true;
    try {
      if (await windowManager.isMinimized()) await windowManager.restore();
      if (!await windowManager.isVisible()) {
        await windowManager.show(inactive: true);
      }
      if (await windowManager.getOpacity() != 1) {
        await windowManager.setOpacity(1);
      }
      if (!await windowManager.isAlwaysOnTop()) {
        await windowManager.setAlwaysOnTop(true);
      }
      _trazerAvisoSemFoco();
      final janela = await windowManager.getBounds(ignoreDevicePixelRatio: true);
      final telas = await window_size.getScreenList();
      final visivel = telas.any((t) =>
          t.visibleFrame.contains(janela.topLeft + const Offset(20, 10)) &&
          t.visibleFrame.contains(janela.bottomRight - const Offset(20, 10)));
      if (telas.isNotEmpty && !visivel) {
        await windowManager.setAlignment(Alignment.topRight);
      }
    } catch (e) {
      debugPrint('MixRemote: aviso: $e');
    } finally {
      ocupado = false;
    }
  });
}

/// `setAlwaysOnTop` ativa a janela: repetido a cada segundo, tiraria o foco de quem está digitando.
void _trazerAvisoSemFoco() {
  if (!isWindows) return;
  const naFrente = -1; // HWND_TOPMOST
  const semMoverNemAtivar = 0x0001 | 0x0002 | 0x0010; // NOSIZE | NOMOVE | NOACTIVATE
  // Classe definida em windows/runner/win32_window.cpp; o título muda durante o acesso.
  final classe = 'FLUTTER_RUNNER_WIN32_WINDOW'.toNativeUtf16();
  final processo = calloc<Uint32>();
  try {
    var janela = 0;
    while ((janela = win32.FindWindowEx(0, janela, classe, nullptr)) != 0) {
      win32.GetWindowThreadProcessId(janela, processo);
      if (processo.value == pid) {
        win32.SetWindowPos(janela, naFrente, 0, 0, 0, 0, semMoverNemAtivar);
        break;
      }
    }
  } finally {
    malloc.free(classe);
    calloc.free(processo);
  }
}
