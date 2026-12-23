// Janela de entrada do MixRemote Técnico: usuário e senha e, uma vez por dia, o código do autenticador.
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:qr_flutter/qr_flutter.dart';
import 'estilo.dart';

/// O que o painel respondeu. Sem `erro` e sem `falta`: entrou.
class Passo {
  final String? erro;
  final bool falta;

  /// Só no primeiro acesso: o que o aplicativo do celular precisa.
  final String? segredo, endereco;
  const Passo({this.erro, this.falta = false, this.segredo, this.endereco});
}

class Entrada extends StatefulWidget {
  final Future<Passo> Function(String usuario, String senha, String codigo) aoEntrar;
  const Entrada({super.key, required this.aoEntrar});
  @override
  State<Entrada> createState() => _EntradaState();
}

class _EntradaState extends State<Entrada> {
  final _usuario = TextEditingController(), _senha = TextEditingController(), _codigo = TextEditingController();
  String? _erro;
  Passo? _passo;
  bool _espera = false;

  @override
  void dispose() {
    _usuario.dispose();
    _senha.dispose();
    _codigo.dispose();
    super.dispose();
  }

  Future<void> _enviar() async {
    if (_espera) return;
    if (_usuario.text.trim().isEmpty || _senha.text.isEmpty) {
      return setState(() => _erro = 'Preencha o usuário e a senha.');
    }
    if (_passo != null && _codigo.text.trim().isEmpty) {
      return setState(() => _erro = 'Digite os 6 números do aplicativo.');
    }
    setState(() => _espera = true);
    final r = await widget.aoEntrar(_usuario.text.trim(), _senha.text, _codigo.text.trim());
    if (!mounted) return;
    if (r.erro == null && !r.falta) return Navigator.of(context).pop();
    setState(() {
      _erro = r.erro;
      if (r.falta) _passo = r;
      _codigo.clear();
      _espera = false;
    });
  }

  @override
  Widget build(BuildContext context) {
    final p = _passo;
    final segredo = p?.segredo;
    return Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
      if (p == null) ...[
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
      ] else ...[
        Text(
            segredo == null
                ? 'Abra o aplicativo autenticador no celular e digite o código do MixRemote.'
                : 'No celular, abra o Google Autenticador, ou outro parecido, toque em adicionar e leia este código.',
            style: Mix.corpo(14, cor: Mix.suave)),
        const SizedBox(height: 16),
        if (segredo != null) ...[
          Center(
              child: QrImageView(
                  data: p.endereco ?? '',
                  size: 200,
                  backgroundColor: Mix.branco,
                  semanticsLabel: 'Código QR para o aplicativo autenticador')),
          const SizedBox(height: 12),
          Text('Sem câmera? Digite esta chave no aplicativo:', style: Mix.corpo(12, cor: Mix.suave)),
          const SizedBox(height: 4),
          SelectableText(segredo.replaceAllMapped(RegExp('.{4}(?=.)'), (m) => '${m[0]} '), style: Mix.mono(13)),
          const SizedBox(height: 16),
        ],
        TextField(
            controller: _codigo,
            autofocus: true,
            keyboardType: TextInputType.number,
            inputFormatters: [FilteringTextInputFormatter.allow(RegExp(r'[0-9 ]')), LengthLimitingTextInputFormatter(7)],
            style: Mix.mono(20),
            decoration: campo('Código de 6 números', erro: _erro),
            onSubmitted: (_) => _enviar()),
        const SizedBox(height: 8),
        Text('Pedido uma vez por dia, para começar o atendimento.', style: Mix.corpo(12, cor: Mix.suave)),
      ],
      const SizedBox(height: 20),
      Botao(_espera ? 'Entrando...' : 'Entrar', aoClicar: _espera ? null : _enviar),
    ]);
  }
}
