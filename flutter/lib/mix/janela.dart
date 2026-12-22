// Tamanho da janela principal para as telas da Mix Solução.
import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_hbb/models/platform_model.dart';
import 'package:window_manager/window_manager.dart';
import 'package:window_size/window_size.dart' as window_size;

const _feito = 'mix-janela';

/// Na primeira vez, troca o tamanho guardado pela versão antiga, pequeno demais para o layout novo.
Future<void> ajustarJanela(Size ideal) async {
  if (bind.mainGetLocalOption(key: _feito) == '1') return;
  var t = ideal;
  final tela = await window_size.getCurrentScreen();
  if (tela != null) {
    final v = tela.visibleFrame.size / tela.scaleFactor;
    t = Size(min(ideal.width, v.width - 16), min(ideal.height, v.height - 16));
  }
  await windowManager.setSize(t);
  await windowManager.center();
  await bind.mainSetLocalOption(key: _feito, value: '1');
}
