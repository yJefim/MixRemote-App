// Desenha as telas da Mix Solução com dados fictícios. Falha se algo estourar o espaço.
// flutter test --update-goldens test/mix_telas_test.dart   grava as fotos em test/fotos/
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_hbb/mix/estilo.dart';
import 'package:flutter_hbb/mix/tela_cliente.dart';
import 'package:flutter_hbb/mix/tela_tecnico.dart';
import 'package:flutter_test/flutter_test.dart';

Future<void> _letras() async {
  Future<void> carregar(String nome, List<String> arquivos) async {
    final l = FontLoader(nome);
    for (final a in arquivos) {
      l.addFont(rootBundle.load(a));
    }
    await l.load();
  }

  await carregar('Alata', ['assets/mix/Alata.ttf']);
  await carregar('InstrumentSans', [for (final p in [400, 500, 600]) 'assets/mix/InstrumentSans-$p.ttf']);
  await carregar('SplineSansMono', [for (final p in [500, 600]) 'assets/mix/SplineSansMono-$p.ttf']);
  await carregar('MaterialIcons', ['fonts/MaterialIcons-Regular.otf']);
}

final _acoesTecnico = AcoesTecnico(
    conectar: (_, {arquivos = false}) {},
    favoritar: (_) {},
    guardarAbas: (_) {},
    entrar: () {},
    sair: () {},
    configurar: () {},
    configurarServidor: () {},
    instalar: () {},
    porId: () {});
final _acoesCliente = AcoesCliente(
    copiar: () {},
    novaSenha: () {},
    senhaFixa: () {},
    instalar: () {},
    ligar: () {},
    configurar: () {},
    permitir: (_, __) {});

const _pcs = [
  Pc(id: '402881910', nome: 'Servidor', ip: '10.20.0.14', sistema: 'Windows Server 2022', usuario: 'admin', empresa: 1, empresaNome: 'Clínica Modelo', visto: 4, estado: Estado.sessao, tecnico: 'Lucas Mendes'),
  Pc(id: '849210394', nome: 'Financeiro 04', ip: '192.168.10.42', sistema: 'Windows 11 Pro', usuario: 'financeiro', empresa: 1, empresaNome: 'Clínica Modelo', visto: 9, estado: Estado.online),
  Pc(id: '512904118', nome: 'Caixa 08 com um nome bem comprido para testar', ip: '172.16.4.88', sistema: 'Windows 10 IoT', empresa: 2, empresaNome: 'Padaria Exemplo', visto: 12, estado: Estado.online),
  Pc(id: '219775003', nome: 'Estação RH-03', ip: '192.168.10.77', empresa: 3, empresaNome: 'Mercado Teste', visto: 7300, estado: Estado.offline),
  Pc(id: '700100200', nome: 'Recepção', empresa: 2, empresaNome: 'Padaria Exemplo'),
];
const _cheio = DadosTecnico(
    tecnico: 'Lucas Mendes',
    empresas: [Empresa(1, 'Clínica Modelo', 'Contato: recepção'), Empresa(3, 'Mercado Teste'), Empresa(2, 'Padaria Exemplo')],
    pcs: _pcs,
    recentes: ['849210394'],
    favoritos: {'402881910'},
    latencia: 11,
    versao: '1.5.5');
const _id = DadosCliente(id: '849210394', computador: 'FINANCEIRO-04', versao: 'v1.5.5', senha: 'k7p2wq');

void main() {
  setUpAll(_letras);

  final fotos = <String, (Size, Widget)>{
    'tecnico': (const Size(1320, 792), TelaTecnico(dados: _cheio, acoes: _acoesTecnico)),
    'tecnico-aba': (const Size(1320, 792), TelaTecnico(dados: _cheio, acoes: _acoesTecnico, abas: const [1, 2])),
    'tecnico-estreito': (const Size(960, 700), TelaTecnico(dados: _cheio, acoes: _acoesTecnico)),
    'tecnico-minimo': (const Size(640, 480), TelaTecnico(dados: _cheio, acoes: _acoesTecnico)),
    'tecnico-sem-entrar': (
      const Size(1320, 792),
      TelaTecnico(dados: const DadosTecnico(temServidor: false, instalado: false, versao: '1.5.5'), acoes: _acoesTecnico)
    ),
    'cliente': (tamanhoCliente, TelaCliente(dados: _id, acoes: _acoesCliente)),
    'cliente-conectado': (
      tamanhoCliente,
      TelaCliente(
          dados: const DadosCliente(
              id: '1849210394', computador: 'DESKTOP-NOME-COMPRIDO-DEMAIS', versao: 'v1.5.5', tecnicos: 1, permissoes: {'enable-file-transfer': false}),
          acoes: _acoesCliente)
    ),
    'cliente-instalar': (
      tamanhoCliente,
      TelaCliente(
          dados: const DadosCliente(id: '849210394', senha: '742918', versao: 'v1.5.5', instalado: false, ligacao: Ligacao.semServidor),
          acoes: _acoesCliente)
    ),
  };
  for (final f in fotos.entries) {
    testWidgets(f.key, (t) async {
      t.view.physicalSize = f.value.$1;
      t.view.devicePixelRatio = 1;
      addTearDown(t.view.reset);
      await t.pumpWidget(MaterialApp(debugShowCheckedModeBanner: false, home: f.value.$2));
      await t.runAsync(() => precacheImage(const AssetImage('assets/mix/logo.png'), t.element(find.byType(Marca).first)));
      if (f.key == 'tecnico-aba') await t.tap(find.text('Clínica Modelo').first);
      await t.pumpAndSettle();
      expect(t.takeException(), isNull);
      if (autoUpdateGoldenFiles || File('test/fotos/${f.key}.png').existsSync()) {
        await expectLater(find.byType(MaterialApp), matchesGoldenFile('fotos/${f.key}.png'));
      }
    });
  }

  testWidgets('a empresa abre em uma aba só com os computadores dela, e a aba fecha', (t) async {
    t.view.physicalSize = const Size(1320, 792);
    t.view.devicePixelRatio = 1;
    addTearDown(t.view.reset);
    final guardadas = <List<int>>[];
    final acoes = AcoesTecnico(
        conectar: (_, {arquivos = false}) {},
        favoritar: (_) {},
        guardarAbas: (l) => guardadas.add([...l]),
        entrar: () {},
        sair: () {},
        configurar: () {},
        configurarServidor: () {},
        instalar: () {},
        porId: () {});
    await t.pumpWidget(MaterialApp(home: TelaTecnico(dados: _cheio, acoes: acoes)));
    expect(find.byTooltip('Fechar aba'), findsNothing);
    await t.tap(find.text('Mercado Teste').first);
    await t.pumpAndSettle();
    expect(find.text('Estação RH-03'), findsWidgets);
    expect(find.text('Financeiro 04'), findsNothing);
    await t.tap(find.text('Clínica Modelo').first);
    await t.pumpAndSettle();
    expect(find.byTooltip('Fechar aba'), findsNWidgets(2));
    expect(find.text('Financeiro 04'), findsWidgets);
    expect(find.text('Estação RH-03'), findsNothing);
    await t.tap(find.byTooltip('Fechar aba').last);
    await t.pumpAndSettle();
    expect(find.text('Estação RH-03'), findsWidgets);
    expect(guardadas, [
      [3],
      [3, 1],
      [3]
    ]);
  });
}
