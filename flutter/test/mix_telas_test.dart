// Desenha as telas da Mix Solução com dados fictícios. Falha se algo estourar o espaço.
// flutter test --update-goldens test/mix_telas_test.dart   grava as fotos em test/fotos/
import 'dart:io';

import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_hbb/mix/cadastro.dart';
import 'package:flutter_hbb/mix/entrada.dart';
import 'package:flutter_hbb/mix/estilo.dart';
import 'package:flutter_hbb/mix/servicos.dart';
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

Future<Map<String, dynamic>?> _verServicos(String id) async => {
      'agora': 1000,
      'em': 995,
      'ultima': {'servico': 'MSSQLSERVER', 'fazer': 'reiniciar', 'certo': true, 'resultado': 'Feito. Também: SQLSERVERAGENT.', 'inicio': 900},
      'lista': [
        {'nome': 'Spooler', 'titulo': 'Spooler de Impressão', 'estado': 'ligado', 'inicio': 'automático', 'essencial': false},
        {'nome': 'BkpEx', 'titulo': 'Backup Exemplo', 'estado': 'parado', 'inicio': 'manual', 'essencial': false},
        {'nome': 'RpcSs', 'titulo': 'Chamada de Procedimento Remoto (RPC)', 'estado': 'ligado', 'inicio': 'automático', 'essencial': true},
      ],
    };
final _acoesTecnico = AcoesTecnico(
    conectar: (_, {arquivos = false}) {},
    favoritar: (_) {},
    editar: (_) {},
    novoComputador: (_) {},
    empresa: (_) {},
    verServicos: _verServicos,
    mudarServico: (_, __, ___) async => null,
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
    abrirInstalado: () {},
    reinstalar: () {},
    permitir: (_, __) {});

const _medidas = {
  'cpu': {'modelo': 'Intel(R) Core(TM) i5-10400 CPU @ 2.90GHz', 'nucleos': 6, 'logicos': 12, 'uso': 37},
  'memoria': {
    'total': 17179869184,
    'usada': 10093173145,
    'pentes': [
      {'modelo': 'Kingston KF426C16BB/8', 'tipo': 'DDR4', 'tamanho': 8589934592, 'mhz': 2666},
      {'modelo': '', 'tipo': '', 'tamanho': 8589934592, 'mhz': null},
    ]
  },
  'discos': [
    {
      'modelo': 'KINGSTON SA400S37240G',
      'tipo': 'SSD',
      'tamanho': 240057409536,
      'volumes': [
        {'letra': 'C', 'total': 238370684928, 'livre': 15032385536}
      ]
    },
    {'modelo': 'ST2000DM008', 'tipo': 'HD', 'tamanho': 2000398934016, 'volumes': []},
  ],
};
const _pcs = [
  Pc(id: '402881910', nome: 'Servidor', ip: '10.20.0.14', sistema: 'Windows Server 2022', usuario: 'admin', empresa: 1, empresaNome: 'Clínica Modelo', visto: 4, estado: Estado.sessao, tecnico: 'Lucas Mendes', desempenho: _medidas),
  Pc(id: '849210394', nome: 'Financeiro 04', ip: '192.168.10.42', sistema: 'Windows 11 Pro', usuario: 'financeiro', empresa: 1, empresaNome: 'Clínica Modelo', visto: 9, estado: Estado.online),
  Pc(id: '512904118', nome: 'Caixa 08 com um nome bem comprido para testar', ip: '172.16.4.88', sistema: 'Windows 10 IoT', empresa: 2, empresaNome: 'Padaria Exemplo', visto: 12, estado: Estado.online),
  Pc(id: '219775003', nome: 'Estação RH-03', ip: '192.168.10.77', empresa: 3, empresaNome: 'Mercado Teste', visto: 7300, estado: Estado.offline),
  Pc(id: '700100200', nome: 'Recepção', empresa: 2, empresaNome: 'Padaria Exemplo'),
];
const _consulta = DadosTecnico(
    tecnico: 'Bia Teste', podeConectar: false, podeEditar: true, empresas: [Empresa(1, 'Clínica Modelo')], pcs: _pcs, latencia: 11);
const _cheio = DadosTecnico(
    tecnico: 'Lucas Mendes',
    podeEditar: true,
    empresas: [Empresa(1, 'Clínica Modelo', 'Contato: recepção', '11.222.333/0001-81', 'SRV-CLINICA'), Empresa(3, 'Mercado Teste'), Empresa(2, 'Padaria Exemplo')],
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
    'tecnico-desempenho': (const Size(1320, 1100), TelaTecnico(dados: _cheio, acoes: _acoesTecnico, abas: const [1])),
    'tecnico-consulta': (const Size(1320, 792), TelaTecnico(dados: _consulta, acoes: _acoesTecnico, abas: const [1])),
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
    'cliente-arquivo': (
      tamanhoCliente,
      TelaCliente(dados: const DadosCliente(id: '', versao: 'v1.5.5', ligacao: Ligacao.arquivo), acoes: _acoesCliente)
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
      if (['tecnico-aba', 'tecnico-desempenho', 'tecnico-consulta'].contains(f.key)) await t.tap(find.text('Clínica Modelo').first);
      if (f.key == 'tecnico-desempenho') {
        await t.pumpAndSettle();
        await t.tap(find.text('Desempenho'));
        await t.pumpAndSettle();
        expect(find.text('94%'), findsOneWidget);
        expect(find.text('59%'), findsOneWidget);
        expect(find.text('Kingston KF426C16BB/8'), findsNothing); // vem junto do tamanho
        expect(find.textContaining('Kingston KF426C16BB/8'), findsOneWidget);
      }
      if (f.key == 'tecnico-consulta') {
        await t.pumpAndSettle();
        for (final x in ['Conectar', 'Conectar agora', 'Enviar arquivos', 'Conectar pelo ID']) {
          expect(find.text(x), findsNothing);
        }
        expect(find.byTooltip('Mudar nome e empresa'), findsOneWidget);
      }
      await t.pumpAndSettle();
      expect(t.takeException(), isNull);
      if (autoUpdateGoldenFiles || File('test/fotos/${f.key}.png').existsSync()) {
        await expectLater(find.byType(MaterialApp), matchesGoldenFile('fotos/${f.key}.png'));
      }
    });
  }

  testWidgets('serviços: pergunta antes de mudar, e quem não pode só vê a lista', (t) async {
    t.view.physicalSize = const Size(420, 760);
    t.view.devicePixelRatio = 1;
    addTearDown(t.view.reset);
    final pedidos = <String>[];
    Widget tela(bool pode) => MaterialApp(
        home: Scaffold(
            backgroundColor: Mix.branco,
            body: SingleChildScrollView(
                padding: const EdgeInsets.all(24),
                child: Servicos(
                    key: ValueKey(pode),
                    id: '402881910',
                    nome: 'Servidor',
                    podeMudar: pode,
                    ver: _verServicos,
                    mudar: (id, s, f) async {
                      pedidos.add('$id $s $f');
                      return 'Já há um pedido em andamento neste computador.';
                    }))));
    await t.pumpWidget(tela(false));
    await t.pump();
    expect(find.text('Backup Exemplo'), findsOneWidget);
    expect(find.text('Reiniciar'), findsNothing);
    await t.pumpWidget(tela(true));
    await t.pump();
    expect(find.text('Essencial: não pode ser parado'), findsOneWidget);
    expect(find.text('Reiniciar'), findsOneWidget); // o essencial não tem botão
    await expectLater(find.byType(MaterialApp), matchesGoldenFile('fotos/tecnico-servicos.png'));
    await t.tap(find.text('Reiniciar'));
    await t.pumpAndSettle();
    await t.tap(find.text('Cancelar'));
    await t.pumpAndSettle();
    expect(pedidos, isEmpty);
    await t.tap(find.text('Reiniciar'));
    await t.pumpAndSettle();
    await t.tap(find.text('Reiniciar').last);
    await t.pumpAndSettle();
    expect(pedidos, ['402881910 Spooler reiniciar']);
    expect(find.text('Já há um pedido em andamento neste computador.'), findsOneWidget);
    await t.enterText(find.byType(TextField), 'bkp');
    await t.pump();
    expect(find.text('Spooler de Impressão'), findsNothing);
    expect(find.text('Iniciar'), findsOneWidget);
    await t.pumpWidget(const SizedBox()); // para o relógio
  });

  testWidgets('a entrada pede o código do autenticador e mostra o QR no primeiro acesso', (t) async {
    t.view.physicalSize = const Size(700, 760);
    t.view.devicePixelRatio = 1;
    addTearDown(t.view.reset);
    final pedidos = <String>[];
    await t.pumpWidget(MaterialApp(
        home: Builder(
            builder: (c) => TextButton(
                onPressed: () => abrirJanela<void>(c, 'Entrar', (_) => Entrada(aoEntrar: (u, s, codigo) async {
                      pedidos.add('$u $codigo');
                      if (codigo.isEmpty) {
                        final chave = 'ABCD' * 8;
                        return Passo(falta: true, segredo: chave, endereco: 'otpauth://totp/MixRemote:bia?secret=$chave&issuer=MixRemote');
                      }
                      return codigo == '123456' ? const Passo() : const Passo(erro: 'Código incorreto.');
                    })),
                child: const Text('abrir')))));
    await t.tap(find.text('abrir'));
    await t.pumpAndSettle();
    await t.enterText(find.byType(TextField).first, 'bia');
    await t.enterText(find.byType(TextField).last, 'x');
    await t.tap(find.text('Entrar').last);
    await t.pumpAndSettle();
    expect(find.text(List.filled(8, 'ABCD').join(' ')), findsOneWidget);
    await expectLater(find.byType(MaterialApp), matchesGoldenFile('fotos/tecnico-codigo.png'));
    await t.enterText(find.byType(TextField), '999999');
    await t.tap(find.text('Entrar').last);
    await t.pumpAndSettle();
    expect(find.text('Código incorreto.'), findsOneWidget);
    await t.enterText(find.byType(TextField), '123456');
    await t.tap(find.text('Entrar').last);
    await t.pumpAndSettle();
    expect(find.byType(Entrada), findsNothing);
    expect(pedidos, ['bia ', 'bia 999999', 'bia 123456']);
  });

  testWidgets('o técnico cadastra um computador, e a janela mostra o que falta', (t) async {
    t.view.physicalSize = const Size(700, 560);
    t.view.devicePixelRatio = 1;
    addTearDown(t.view.reset);
    final pedidos = <String>[];
    await t.pumpWidget(MaterialApp(
        home: Builder(
            builder: (c) => TextButton(
                onPressed: () => abrirJanela<void>(
                    c,
                    'Novo computador',
                    (_) => EditarComputador(id: '', empresas: _cheio.empresas, aoSalvar: (id, nome, empresa) async {
                          pedidos.add('$id|$nome|$empresa');
                          return pedidos.length == 1 ? 'Esse computador já está cadastrado em Mercado Teste.' : null;
                        })),
                child: const Text('abrir')))));
    await t.tap(find.text('abrir'));
    await t.pumpAndSettle();
    await t.tap(find.text('Salvar'));
    await t.pump();
    expect(find.text('Digite o ID do computador.'), findsOneWidget);
    await t.enterText(find.byType(TextField).first, '610 000 001');
    await t.enterText(find.byType(TextField).last, 'Caixa 02');
    await t.tap(find.text('Salvar'));
    await t.pump();
    expect(find.text('Escolha a empresa.'), findsOneWidget);
    expect(pedidos, isEmpty);
    await t.tap(find.byType(DropdownButtonFormField<int>));
    await t.pumpAndSettle();
    await t.tap(find.text('Padaria Exemplo').last);
    await t.pumpAndSettle();
    await t.tap(find.text('Salvar'));
    await t.pumpAndSettle();
    expect(find.text('Esse computador já está cadastrado em Mercado Teste.'), findsOneWidget);
    await expectLater(find.byType(MaterialApp), matchesGoldenFile('fotos/tecnico-cadastro.png'));
    await t.tap(find.text('Salvar'));
    await t.pumpAndSettle();
    expect(find.byType(EditarComputador), findsNothing);
    expect(pedidos, ['610000001|Caixa 02|2', '610000001|Caixa 02|2']);
  });

  testWidgets('a empresa abre em uma aba só com os computadores dela, e a aba fecha', (t) async {
    t.view.physicalSize = const Size(1320, 792);
    t.view.devicePixelRatio = 1;
    addTearDown(t.view.reset);
    final guardadas = <List<int>>[];
    final acoes = AcoesTecnico(
        conectar: (_, {arquivos = false}) {},
        favoritar: (_) {},
        editar: (_) {},
        novoComputador: (_) {},
        empresa: (_) {},
        verServicos: _verServicos,
        mudarServico: (_, __, ___) async => null,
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

  Future<void> abrir(WidgetTester t, Size tamanho, Widget tela) async {
    t.view.physicalSize = tamanho;
    t.view.devicePixelRatio = 1;
    addTearDown(t.view.reset);
    await t.pumpWidget(MaterialApp(home: tela));
  }

  testWidgets('com muitas abas, a roda do mouse rola a linha e a aba aberta fica à vista', (t) async {
    final empresas = [for (var i = 1; i <= 12; i++) Empresa(i, i.isEven ? 'E$i' : 'Empresa fictícia $i com nome comprido')];
    await abrir(
        t,
        const Size(960, 1000),
        TelaTecnico(
            dados: DadosTecnico(tecnico: 'Lucas Mendes', empresas: empresas),
            acoes: _acoesTecnico,
            abas: [for (var i = 1; i <= 11; i++) i]));
    final fechar = find.byTooltip('Fechar aba');
    expect(t.getRect(fechar.last).left, greaterThan(960));
    await t.sendEventToBinding(const PointerScrollEvent(position: Offset(600, 85), scrollDelta: Offset(0, 9000)));
    await t.pumpAndSettle();
    expect(t.getRect(fechar.last).right, lessThanOrEqualTo(960));
    await t.tap(find.text(empresas.first.nome).first);
    await t.pumpAndSettle();
    expect(t.getRect(fechar.first).left, greaterThan(200));
    await t.tap(find.text('E12').first);
    await t.pumpAndSettle();
    expect(fechar, findsNWidgets(12));
    expect(t.getRect(fechar.last).right, lessThanOrEqualTo(960));
  });

  testWidgets('a empresa que saiu da lista fica guardada e não atrapalha ao fechar a aba', (t) async {
    final guardadas = <List<int>>[];
    final acoes = AcoesTecnico(
        conectar: (_, {arquivos = false}) {},
        favoritar: (_) {},
        editar: (_) {},
        novoComputador: (_) {},
        empresa: (_) {},
        verServicos: _verServicos,
        mudarServico: (_, __, ___) async => null,
        guardarAbas: (l) => guardadas.add([...l]),
        entrar: () {},
        sair: () {},
        configurar: () {},
        configurarServidor: () {},
        instalar: () {},
        porId: () {});
    Widget tela(DadosTecnico d) => TelaTecnico(dados: d, acoes: acoes, abas: const [1, 99, 3]);
    // A lista das empresas ainda não chegou.
    await abrir(t, const Size(1320, 792), tela(const DadosTecnico(tecnico: 'Lucas Mendes')));
    expect(guardadas, isEmpty);
    await t.pumpWidget(MaterialApp(home: tela(_cheio)));
    expect(find.byTooltip('Fechar aba'), findsNWidgets(2));
    await t.tap(find.text('Clínica Modelo').first);
    await t.pumpAndSettle();
    await t.tap(find.byTooltip('Fechar aba').first);
    await t.pumpAndSettle();
    expect(find.text('Estação RH-03'), findsWidgets);
    expect(find.text('Financeiro 04'), findsNothing);
    expect(guardadas, [
      [99, 3]
    ]);
  });

  testWidgets('fechar outra aba não desfaz o filtro da aba aberta', (t) async {
    await abrir(t, const Size(1320, 792), TelaTecnico(dados: _cheio, acoes: _acoesTecnico, abas: const [1, 3]));
    await t.tap(find.text('Clínica Modelo').first);
    await t.pumpAndSettle();
    await t.tap(find.text('Em sessão (1)'));
    await t.pumpAndSettle();
    expect(find.text('Financeiro 04'), findsNothing);
    await t.tap(find.byTooltip('Fechar aba').last);
    await t.pumpAndSettle();
    expect(find.byTooltip('Fechar aba'), findsOneWidget);
    expect(find.text('Financeiro 04'), findsNothing);
  });

  testWidgets('a aba da empresa abre no começo e não repete a empresa nos cartões', (t) async {
    final pcs = [
      for (var i = 0; i < 40; i++)
        Pc(id: '${500000000 + i}', nome: 'Caixa $i', ip: '192.168.10.$i', empresa: 1, empresaNome: 'Clínica Modelo')
    ];
    await abrir(t, const Size(1320, 792),
        TelaTecnico(dados: DadosTecnico(tecnico: 'Lucas Mendes', empresas: _cheio.empresas, pcs: pcs), acoes: _acoesTecnico));
    expect(find.text('Clínica Modelo'), findsAtLeastNWidgets(6));
    await t.dragFrom(const Offset(500, 600), const Offset(0, -500));
    await t.pumpAndSettle();
    expect(find.text('Conectar pelo ID'), findsNothing);
    await t.tap(find.text('Clínica Modelo').first);
    await t.pumpAndSettle();
    expect(find.text('Conectar pelo ID'), findsOneWidget);
    // Menu, aba, título e inspetor.
    expect(find.text('Clínica Modelo'), findsNWidgets(4));
  });

  testWidgets('a busca que não acha empresa não deixa o título Empresas sozinho', (t) async {
    await abrir(t, const Size(1320, 792), TelaTecnico(dados: _cheio, acoes: _acoesTecnico));
    final titulos = find.text('EMPRESAS').evaluate().length;
    await t.enterText(find.byType(TextField), 'financeiro');
    await t.pumpAndSettle();
    expect(find.text('EMPRESAS').evaluate().length, titulos - 1);
    expect(find.text('Financeiro 04'), findsWidgets);
  });

  testWidgets('a empresa tem CNPJ e servidor, e a busca acha pelos dois', (t) async {
    await abrir(t, const Size(1320, 792), TelaTecnico(dados: _cheio, acoes: _acoesTecnico));
    for (final x in ['11222333', '11.222.333/0001', 'srv-clinica']) {
      await t.enterText(find.byType(TextField), x);
      await t.pumpAndSettle();
      expect(find.text('Financeiro 04'), findsWidgets, reason: x);
      expect(find.text('Padaria Exemplo'), findsOneWidget, reason: '$x: só no menu');
    }
    Map<String, String>? salvo;
    await t.pumpWidget(MaterialApp(
        home: Builder(
            builder: (c) => TextButton(
                onPressed: () => abrirJanela<void>(
                    c,
                    'Editar empresa',
                    (_) => EditarEmpresa(
                        empresa: _cheio.empresas.first,
                        aoSalvar: (d) async {
                          final primeira = salvo == null;
                          salvo = d;
                          return primeira ? 'CNPJ inválido. Confira os números ou deixe em branco.' : null;
                        })),
                child: const Text('abrir')))));
    await t.tap(find.text('abrir'));
    await t.pumpAndSettle();
    await t.tap(find.text('Salvar'));
    await t.pumpAndSettle();
    await expectLater(find.byType(MaterialApp), matchesGoldenFile('fotos/tecnico-empresa.png'));
    await t.tap(find.text('Salvar'));
    await t.pumpAndSettle();
    expect(salvo, {'nome': 'Clínica Modelo', 'cnpj': '11.222.333/0001-81', 'servidor': 'SRV-CLINICA', 'observacao': 'Contato: recepção'});
  });

  testWidgets('no Cliente, o teclado não para na caixa de marcar, que não responde', (t) async {
    final mudadas = <String>[];
    await abrir(
        t,
        tamanhoCliente,
        TelaCliente(
            dados: _id,
            acoes: AcoesCliente(
                copiar: () {},
                novaSenha: () {},
                senhaFixa: () {},
                instalar: () {},
                ligar: () {},
                configurar: () {},
                abrirInstalado: () {},
                reinstalar: () {},
                permitir: (k, _) => mudadas.add(k))));
    for (var i = 0; i < 15; i++) {
      await t.sendKeyEvent(LogicalKeyboardKey.tab);
      await t.pump();
      final foco = FocusManager.instance.primaryFocus?.context;
      expect(foco?.findAncestorWidgetOfExactType<Checkbox>(), isNull);
      if (mudadas.isEmpty && foco?.findAncestorWidgetOfExactType<InkWell>() != null) {
        await t.sendKeyEvent(LogicalKeyboardKey.space);
      }
    }
    expect(mudadas, isNotEmpty);
  });
}
