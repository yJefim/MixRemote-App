// Janelas em que o técnico cadastra e edita empresas e computadores. Excluir é só do administrador, no painel.
import 'package:flutter/material.dart';
import 'estilo.dart';
import 'tela_tecnico.dart' show Empresa;

class EditarComputador extends StatefulWidget {
  /// O ID só aparece no cadastro. Depois ele não muda.
  final String? id;
  final String nome;
  final int? empresa;
  final List<Empresa> empresas;

  /// Devolve o aviso de erro, ou vazio quando salvou.
  final Future<String?> Function(String id, String nome, int empresa) aoSalvar;
  const EditarComputador({super.key, this.id, this.nome = '', this.empresa, required this.empresas, required this.aoSalvar});
  @override
  State<EditarComputador> createState() => _EditarComputadorState();
}

class _EditarComputadorState extends State<EditarComputador> {
  late final _id = TextEditingController(text: widget.id);
  late final _nome = TextEditingController(text: widget.nome);
  late int? _empresa = widget.empresas.any((e) => e.id == widget.empresa) ? widget.empresa : null;
  String? _erro;
  bool _espera = false;

  @override
  void dispose() {
    _id.dispose();
    _nome.dispose();
    super.dispose();
  }

  Future<void> _salvar() async {
    if (_espera) return;
    final id = _id.text.replaceAll(' ', ''), empresa = _empresa;
    if (widget.id != null && id.isEmpty) return setState(() => _erro = 'Digite o ID do computador.');
    if (empresa == null) return setState(() => _erro = 'Escolha a empresa.');
    setState(() => _espera = true);
    final erro = await widget.aoSalvar(id, _nome.text.trim(), empresa);
    if (!mounted) return;
    if (erro == null) return Navigator.of(context).pop();
    setState(() {
      _erro = erro;
      _espera = false;
    });
  }

  @override
  Widget build(BuildContext context) => Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
        if (widget.id != null) ...[
          TextField(
              controller: _id,
              autofocus: widget.id!.isEmpty,
              style: Mix.mono(16),
              decoration: campo('ID que aparece no MixRemote Cliente'),
              onSubmitted: (_) => _salvar()),
          const SizedBox(height: 16),
        ],
        TextField(
            controller: _nome,
            autofocus: widget.id != '',
            maxLength: 80,
            style: Mix.corpo(14),
            decoration: campo('Nome para a equipe, como Caixa 02'),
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
        if (_erro != null) ...[const SizedBox(height: 12), Text(_erro!, style: Mix.corpo(14, cor: Mix.erro))],
        const SizedBox(height: 20),
        Botao(_espera ? 'Salvando...' : 'Salvar', aoClicar: _espera ? null : _salvar),
      ]);
}

class EditarEmpresa extends StatefulWidget {
  final Empresa? empresa;
  final Future<String?> Function(Map<String, String> dados) aoSalvar;
  const EditarEmpresa({super.key, this.empresa, required this.aoSalvar});
  @override
  State<EditarEmpresa> createState() => _EditarEmpresaState();
}

class _EditarEmpresaState extends State<EditarEmpresa> {
  late final _nome = TextEditingController(text: widget.empresa?.nome);
  late final _cnpj = TextEditingController(text: widget.empresa?.cnpj);
  late final _servidor = TextEditingController(text: widget.empresa?.servidor);
  late final _observacao = TextEditingController(text: widget.empresa?.observacao);
  String? _erro;
  bool _espera = false;

  @override
  void dispose() {
    _nome.dispose();
    _cnpj.dispose();
    _servidor.dispose();
    _observacao.dispose();
    super.dispose();
  }

  Future<void> _salvar() async {
    if (_espera) return;
    if (_nome.text.trim().isEmpty) return setState(() => _erro = 'Escreva o nome da empresa.');
    setState(() => _espera = true);
    final erro = await widget.aoSalvar({
      'nome': _nome.text.trim(),
      'cnpj': _cnpj.text.trim(),
      'servidor': _servidor.text.trim(),
      'observacao': _observacao.text.trim(),
    });
    if (!mounted) return;
    if (erro == null) return Navigator.of(context).pop();
    setState(() {
      _erro = erro;
      _espera = false;
    });
  }

  static Widget _titulo(String t) => Padding(
      padding: const EdgeInsets.only(bottom: 4), child: Text(t, style: Mix.corpo(12, peso: FontWeight.w500)));

  @override
  Widget build(BuildContext context) => Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
        _titulo('Nome da empresa'),
        TextField(
            controller: _nome,
            autofocus: true,
            maxLength: 80,
            style: Mix.corpo(14),
            decoration: campo(''),
            onSubmitted: (_) => _salvar()),
        const SizedBox(height: 12),
        _titulo('CNPJ (opcional)'),
        TextField(
            controller: _cnpj,
            style: Mix.corpo(14),
            decoration: campo('00.000.000/0000-00'),
            onSubmitted: (_) => _salvar()),
        const SizedBox(height: 16),
        _titulo('Servidor (opcional)'),
        TextField(
            controller: _servidor,
            maxLength: 80,
            style: Mix.corpo(14),
            decoration: campo('Nome ou IP'),
            onSubmitted: (_) => _salvar()),
        const SizedBox(height: 12),
        _titulo('Observação (opcional)'),
        TextField(
            controller: _observacao,
            maxLength: 400,
            minLines: 1,
            maxLines: 3,
            style: Mix.corpo(14),
            decoration: campo('')),
        if (_erro != null) ...[const SizedBox(height: 12), Text(_erro!, style: Mix.corpo(14, cor: Mix.erro))],
        const SizedBox(height: 20),
        Botao(_espera ? 'Salvando...' : 'Salvar', aoClicar: _espera ? null : _salvar),
      ]);
}
