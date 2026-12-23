// Aba Serviços do MixRemote Técnico: lista os serviços do Windows do computador e, com permissão, muda um deles.
import 'dart:async';
import 'package:flutter/material.dart';
import 'estilo.dart';

const _fazer = {'iniciar': 'Iniciar', 'parar': 'Parar', 'reiniciar': 'Reiniciar'};

class Servicos extends StatefulWidget {
  final String id, nome;
  final bool podeMudar;

  /// O que o painel sabe agora. Vazio quando ele não respondeu.
  final Future<Map<String, dynamic>?> Function(String id) ver;

  /// Devolve o aviso de erro, ou vazio quando o pedido foi aceito.
  final Future<String?> Function(String id, String servico, String fazer) mudar;
  const Servicos(
      {super.key, required this.id, required this.nome, required this.podeMudar, required this.ver, required this.mudar});
  @override
  State<Servicos> createState() => _ServicosState();
}

class _ServicosState extends State<Servicos> {
  final _busca = TextEditingController(), _rolagem = ScrollController();
  Map<String, dynamic>? _dados;
  String? _erro;
  bool _buscando = false;
  late final Timer _relogio;

  @override
  void initState() {
    super.initState();
    _buscar();
    _relogio = Timer.periodic(const Duration(seconds: 2), (_) => _buscar());
  }

  @override
  void dispose() {
    _relogio.cancel();
    _busca.dispose();
    _rolagem.dispose();
    super.dispose();
  }

  Future<void> _buscar() async {
    if (_buscando) return;
    _buscando = true;
    final r = await widget.ver(widget.id);
    _buscando = false;
    if (mounted && r != null) setState(() => _dados = r);
  }

  Future<void> _perguntar(Map s, String fazer) async {
    final sim = await abrirJanela<bool>(
        context,
        '${_fazer[fazer]} serviço',
        (c) => Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
              Text(
                  '${_fazer[fazer]} "${s['titulo']}" em ${widget.nome}?'
                  '${fazer == 'iniciar' ? '' : ' Os programas que usam esse serviço param de funcionar enquanto ele estiver parado, e os serviços que dependem dele também param. Avise quem está usando o computador.'}',
                  style: Mix.corpo(14, cor: Mix.suave)),
              const SizedBox(height: 20),
              Row(children: [
                Expanded(
                    child: Botao('Cancelar',
                        tipo: TipoBotao.secundario, aoClicar: () => Navigator.of(c).pop(false))),
                const SizedBox(width: 12),
                Expanded(
                    child: Botao(_fazer[fazer]!,
                        tipo: fazer == 'parar' ? TipoBotao.perigo : TipoBotao.primario,
                        aoClicar: () => Navigator.of(c).pop(true))),
              ]),
            ]));
    if (sim != true || !mounted) return;
    final erro = await widget.mudar(widget.id, '${s['nome']}', fazer);
    if (!mounted) return;
    setState(() => _erro = erro);
    await _buscar();
  }

  Widget _faixa(String texto, {bool erro = false}) => Container(
      margin: const EdgeInsets.only(bottom: 12),
      padding: const EdgeInsets.all(12),
      decoration: BoxDecoration(color: erro ? Mix.erroFundo : Mix.baixa, borderRadius: BorderRadius.circular(6)),
      child: Semantics(liveRegion: true, child: Text(texto, style: Mix.corpo(14, cor: erro ? Mix.erroTexto : Mix.texto))));

  @override
  Widget build(BuildContext context) {
    final d = _dados;
    final lista = d?['lista'] as List?;
    if (d == null || lista == null) {
      final aviso = d?['desligado'] == true
          ? 'O computador está desligado. Os serviços só aparecem com ele ligado.'
          : '${d?['erro'] ?? ''}'.isNotEmpty
              ? '${d!['erro']}'
              : d?['demora'] == true
                  ? 'O computador não respondeu. Atualize o MixRemote Cliente dele.'
                  : 'Buscando os serviços. Pode levar até 20 segundos...';
      return Text(aviso, style: Mix.corpo(14, cor: Mix.suave));
    }
    final termo = _busca.text.trim().toLowerCase();
    final mostra = [
      for (final Map s in lista)
        if ('${s['titulo']} ${s['nome']}'.toLowerCase().contains(termo)) s
    ]..sort((a, b) => '${a['titulo']}'.toLowerCase().compareTo('${b['titulo']}'.toLowerCase()));
    final Map? mudanca = d['mudanca'], ultima = d['ultima'];
    final recente = ultima != null && (d['agora'] as int) - (ultima['inicio'] as int) < 600;
    return Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
      if (_erro != null) _faixa(_erro!, erro: true),
      if (mudanca != null)
        _faixa('${_fazer[mudanca['fazer']]} ${mudanca['servico']}: '
            '${mudanca['entregue'] == true ? 'o computador está executando...' : 'esperando o computador receber...'}')
      else if (recente)
        _faixa('${_fazer[ultima['fazer']]} ${ultima['servico']}: ${ultima['resultado']}', erro: ultima['certo'] != true),
      TextField(
          controller: _busca,
          style: Mix.corpo(14),
          decoration: campo('Buscar serviço', antes: const Icon(Icons.search, size: 18, color: Mix.suave)),
          onChanged: (_) => setState(() {})),
      const SizedBox(height: 8),
      Text(mostra.length == 1 ? '1 serviço' : '${mostra.length} serviços', style: Mix.corpo(12, cor: Mix.suave)),
      const SizedBox(height: 8),
      Container(
          constraints: const BoxConstraints(maxHeight: 380),
          clipBehavior: Clip.antiAlias,
          decoration: BoxDecoration(borderRadius: BorderRadius.circular(6), border: Border.all(color: Mix.linha)),
          child: Scrollbar(
              controller: _rolagem,
              child: ListView.separated(
                  controller: _rolagem,
                  shrinkWrap: true,
                  itemCount: mostra.length,
                  separatorBuilder: (_, __) => const Divider(height: 1, color: Mix.linha),
                  itemBuilder: (_, i) => _linha(mostra[i], mudanca != null)))),
    ]);
  }

  Widget _linha(Map s, bool ocupado) {
    final ligado = s['estado'] != 'parado'; // pausado também se para e reinicia
    final (cor, fundo) = switch (s['estado']) {
      'ligado' => (Mix.okTexto, Mix.okFundo),
      'parado' => (Mix.erroTexto, Mix.erroFundo),
      _ => (Mix.alertaTexto, Mix.alertaFundo),
    };
    return Padding(
        padding: const EdgeInsets.all(12),
        child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
          Row(crossAxisAlignment: CrossAxisAlignment.start, children: [
            Expanded(
                child: Text('${s['titulo']}'.isEmpty ? '${s['nome']}' : '${s['titulo']}',
                    style: Mix.corpo(14, peso: FontWeight.w600))),
            const SizedBox(width: 8),
            Container(
                padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 2),
                decoration: BoxDecoration(color: fundo, borderRadius: BorderRadius.circular(10)),
                child: Text('${s['estado']}', style: Mix.corpo(12, cor: cor, peso: FontWeight.w500))),
          ]),
          Text(['${s['nome']}', '${s['inicio'] ?? ''}'].where((x) => x.isNotEmpty).join(' · '),
              style: Mix.corpo(12, cor: Mix.suave)),
          if (s['essencial'] == true && ligado)
            Text('Essencial: não pode ser parado', style: Mix.corpo(12, cor: Mix.suave))
          else if (widget.podeMudar) ...[
            const SizedBox(height: 8),
            Wrap(spacing: 8, children: [
              for (final f in ligado ? const ['reiniciar', 'parar'] : const ['iniciar'])
                Botao(_fazer[f]!,
                    pequeno: true,
                    tipo: TipoBotao.secundario,
                    aoClicar: ocupado || s['estado'] == 'mudando' ? null : () => _perguntar(s, f)),
            ]),
          ],
        ]));
  }
}
