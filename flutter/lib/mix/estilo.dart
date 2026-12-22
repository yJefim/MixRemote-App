// Cores, letras e peças do modelo visual da Mix Solução. Não depende do RustDesk.
import 'package:flutter/material.dart';

class Mix {
  static const primaria = Color(0xFF0037B0);
  static const primariaClara = Color(0xFF1D4ED8);
  static const secundaria = Color(0xFF006A61);
  static const fundo = Color(0xFFF5F8FF);
  static const branco = Color(0xFFFFFFFF);
  static const superficie = Color(0xFFFAF8FF);
  static const baixa = Color(0xFFF3F2FE);
  static const media = Color(0xFFEDEDF9);
  static const texto = Color(0xFF1A1B23);
  static const suave = Color(0xFF434655);
  static const linha = Color(0xFFC4C5D7);
  static const ok = Color(0xFF15803D);
  static const okFundo = Color(0xFFDCFCE7);
  static const okTexto = Color(0xFF14532D);
  static const alerta = Color(0xFFB45309);
  static const alertaFundo = Color(0xFFFEF3C7);
  static const alertaTexto = Color(0xFF78350F);
  static const erro = Color(0xFFBA1A1A);
  static const erroFundo = Color(0xFFFFDAD6);
  static const erroTexto = Color(0xFF93000A);

  static TextStyle titulo(double tamanho, {Color cor = texto}) => TextStyle(
      fontFamily: 'Alata',
      fontSize: tamanho,
      height: 1.25,
      color: cor,
      fontWeight: FontWeight.w400,
      letterSpacing: 0,
      fontFeatures: const [FontFeature.tabularFigures()]);
  static TextStyle corpo(double tamanho,
          {Color cor = texto, FontWeight peso = FontWeight.w400, double altura = 1.43}) =>
      TextStyle(
          fontFamily: 'InstrumentSans',
          fontSize: tamanho,
          height: altura,
          color: cor,
          fontWeight: peso,
          letterSpacing: 0);
  static TextStyle mono(double tamanho,
          {Color cor = texto, FontWeight peso = FontWeight.w500, double espaco = 0}) =>
      TextStyle(
          fontFamily: 'SplineSansMono',
          fontSize: tamanho,
          height: 1.3,
          color: cor,
          fontWeight: peso,
          letterSpacing: espaco);

  /// As telas seguem o modelo claro mesmo quando o Windows está no modo escuro.
  static ThemeData tema(BuildContext context) => ThemeData(
        useMaterial3: true,
        brightness: Brightness.light,
        fontFamily: 'InstrumentSans',
        colorScheme: ColorScheme.fromSeed(seedColor: primaria, primary: primaria, surface: branco, error: erro),
        scaffoldBackgroundColor: fundo,
        dividerColor: linha,
        textSelectionTheme: const TextSelectionThemeData(cursorColor: primaria),
        tooltipTheme: const TooltipThemeData(waitDuration: Duration(milliseconds: 500)),
      );
}

String iniciais(String nome) {
  final p = nome.trim().split(RegExp(r'\s+')).where((x) => x.isNotEmpty).toList();
  if (p.isEmpty) return '?';
  final a = p.first.characters.first;
  return (p.length == 1 ? a : a + p.last.characters.first).toUpperCase();
}

String idBonito(String id) => RegExp(r'^\d+$').hasMatch(id)
    ? id.replaceAllMapped(RegExp(r'\B(?=(\d{3})+$)'), (_) => ' ')
    : id;

class Rotulo extends StatelessWidget {
  final String texto;
  final Color cor;
  const Rotulo(this.texto, {super.key, this.cor = Mix.suave});
  @override
  Widget build(BuildContext context) => Text(texto.toUpperCase(),
      maxLines: 1,
      overflow: TextOverflow.ellipsis,
      style: Mix.mono(12, cor: cor, peso: FontWeight.w600, espaco: .8));
}

class Cartao extends StatelessWidget {
  final Widget child;
  final EdgeInsets margem;
  final Color cor;
  final double raio;
  const Cartao(
      {super.key,
      required this.child,
      this.margem = const EdgeInsets.all(16),
      this.cor = Mix.branco,
      this.raio = 12});
  @override
  Widget build(BuildContext context) => Container(
      padding: margem,
      clipBehavior: Clip.antiAlias,
      decoration: BoxDecoration(
          color: cor, borderRadius: BorderRadius.circular(raio), border: Border.all(color: Mix.linha)),
      child: child);
}

enum TipoBotao { primario, secundario, perigo }

class Botao extends StatelessWidget {
  final String texto;
  final IconData? icone;
  final VoidCallback? aoClicar;
  final TipoBotao tipo;
  final bool pequeno;
  const Botao(this.texto,
      {super.key,
      this.icone,
      required this.aoClicar,
      this.tipo = TipoBotao.primario,
      this.pequeno = false});
  @override
  Widget build(BuildContext context) {
    final claro = tipo == TipoBotao.secundario;
    final cor = switch (tipo) {
      TipoBotao.primario => Mix.primaria,
      TipoBotao.secundario => Mix.branco,
      TipoBotao.perigo => Mix.erro,
    };
    return TextButton(
      onPressed: aoClicar,
      style: ButtonStyle(
        backgroundColor: WidgetStateProperty.resolveWith((s) => s.contains(WidgetState.disabled)
            ? Mix.media
            : s.contains(WidgetState.hovered)
                ? (claro ? Mix.baixa : tipo == TipoBotao.primario ? Mix.primariaClara : cor)
                : cor),
        foregroundColor: WidgetStateProperty.resolveWith((s) => s.contains(WidgetState.disabled)
            ? Mix.suave.withOpacity(.6)
            : claro
                ? Mix.texto
                : Mix.branco),
        overlayColor: const WidgetStatePropertyAll(Colors.transparent),
        padding: WidgetStatePropertyAll(EdgeInsets.symmetric(horizontal: pequeno ? 12 : 16)),
        minimumSize: WidgetStatePropertyAll(Size(0, pequeno ? 26 : 38)),
        maximumSize: WidgetStatePropertyAll(Size(double.infinity, pequeno ? 26 : 38)),
        tapTargetSize: MaterialTapTargetSize.shrinkWrap,
        visualDensity: VisualDensity.standard,
        shape: WidgetStateProperty.resolveWith((s) => RoundedRectangleBorder(
            borderRadius: BorderRadius.circular(6),
            side: s.contains(WidgetState.focused)
                ? const BorderSide(color: Mix.texto, width: 2)
                : claro
                    ? const BorderSide(color: Mix.linha)
                    : BorderSide.none)),
        textStyle: WidgetStatePropertyAll(Mix.corpo(pequeno ? 12 : 14, peso: FontWeight.w500, altura: 1.2)),
      ),
      child: Row(mainAxisSize: MainAxisSize.min, mainAxisAlignment: MainAxisAlignment.center, children: [
        if (icone != null) Icon(icone, size: 18),
        if (icone != null) const SizedBox(width: 8),
        Flexible(child: Text(texto, maxLines: 1, overflow: TextOverflow.ellipsis)),
      ]),
    );
  }
}

class BotaoIcone extends StatelessWidget {
  final IconData icone;
  final String nome;
  final VoidCallback? aoClicar;
  final Color cor;
  const BotaoIcone(this.icone, this.nome, {super.key, required this.aoClicar, this.cor = Mix.suave});
  @override
  Widget build(BuildContext context) => Tooltip(
      message: nome,
      child: IconButton(
          onPressed: aoClicar,
          icon: Icon(icone, size: 19, color: cor),
          style: IconButton.styleFrom(
              backgroundColor: Mix.branco,
              hoverColor: Mix.baixa,
              fixedSize: const Size(36, 36),
              minimumSize: const Size(36, 36),
              padding: EdgeInsets.zero,
              tapTargetSize: MaterialTapTargetSize.shrinkWrap,
              shape: RoundedRectangleBorder(
                  borderRadius: BorderRadius.circular(6), side: const BorderSide(color: Mix.linha)))));
}

class Selo extends StatelessWidget {
  final String texto;
  final Color fundo, letra, ponto;
  const Selo(this.texto, {super.key, required this.fundo, required this.letra, required this.ponto});
  const Selo.ok(this.texto, {super.key})
      : fundo = Mix.okFundo,
        letra = Mix.okTexto,
        ponto = Mix.ok;
  const Selo.azul(this.texto, {super.key})
      : fundo = const Color(0xFFDEE6FF),
        letra = Mix.primaria,
        ponto = Mix.primaria;
  const Selo.alerta(this.texto, {super.key})
      : fundo = Mix.alertaFundo,
        letra = Mix.alertaTexto,
        ponto = Mix.alerta;
  const Selo.erro(this.texto, {super.key})
      : fundo = Mix.erroFundo,
        letra = Mix.erroTexto,
        ponto = Mix.erro;
  @override
  Widget build(BuildContext context) => Container(
      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
      decoration: BoxDecoration(color: fundo, borderRadius: BorderRadius.circular(99)),
      child: Row(mainAxisSize: MainAxisSize.min, children: [
        Container(width: 8, height: 8, decoration: BoxDecoration(color: ponto, shape: BoxShape.circle)),
        const SizedBox(width: 5),
        Flexible(
            child: Text(texto,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: Mix.corpo(12, cor: letra, peso: FontWeight.w500, altura: 1.33))),
      ]));
}

class Avatar extends StatelessWidget {
  final String nome;
  final double tamanho;
  const Avatar(this.nome, {super.key, this.tamanho = 32});
  @override
  Widget build(BuildContext context) => Container(
      width: tamanho,
      height: tamanho,
      alignment: Alignment.center,
      decoration: const BoxDecoration(color: Mix.primaria, shape: BoxShape.circle),
      child: Text(iniciais(nome),
          style: Mix.mono(tamanho > 36 ? 14 : 12, cor: Mix.branco, peso: FontWeight.w600)));
}

class Marca extends StatelessWidget {
  final double altura;
  const Marca({super.key, this.altura = 40});
  @override
  Widget build(BuildContext context) => Image.asset('assets/mix/logo.png',
      height: altura, filterQuality: FilterQuality.medium, semanticLabel: 'Mix Solução');
}

class Etiqueta extends StatelessWidget {
  final String texto;
  final Color cor;
  const Etiqueta(this.texto, {super.key, this.cor = Mix.media});
  @override
  Widget build(BuildContext context) => Container(
      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
      decoration: BoxDecoration(
          color: cor, borderRadius: BorderRadius.circular(6), border: Border.all(color: Mix.linha)),
      child: Rotulo(texto));
}

/// Fundo com pontos e dois brilhos suaves, como no modelo.
class FundoPontilhado extends StatelessWidget {
  final Widget child;
  const FundoPontilhado({super.key, required this.child});
  @override
  Widget build(BuildContext context) =>
      CustomPaint(painter: _Pontos(), isComplex: true, child: RepaintBoundary(child: child));
}

class _Pontos extends CustomPainter {
  @override
  void paint(Canvas canvas, Size t) {
    final area = Offset.zero & t;
    canvas.drawRect(area, Paint()..color = Mix.fundo);
    void brilho(double x, double y, Color cor) => canvas.drawRect(
        area,
        Paint()
          ..shader = RadialGradient(
              center: Alignment(x * 2 - 1, y * 2 - 1),
              radius: .75,
              colors: [cor.withOpacity(.10), cor.withOpacity(0)]).createShader(area));
    brilho(.18, .22, Mix.primariaClara);
    brilho(.82, .78, Mix.secundaria);
    final ponto = Paint()..color = const Color(0x3D747686);
    for (double x = 10; x < t.width; x += 20) {
      for (double y = 10; y < t.height; y += 20) {
        canvas.drawCircle(Offset(x, y), 1, ponto);
      }
    }
  }

  @override
  bool shouldRepaint(_Pontos antigo) => false;
}

InputDecoration campo(String dica, {Widget? antes, String? erro}) {
  OutlineInputBorder borda(Color cor, [double largura = 1]) => OutlineInputBorder(
      borderRadius: BorderRadius.circular(6), borderSide: BorderSide(color: cor, width: largura));
  return InputDecoration(
      hintText: dica,
      hintStyle: Mix.corpo(14, cor: Mix.suave),
      prefixIcon: antes,
      prefixIconConstraints: const BoxConstraints(minWidth: 38, minHeight: 36),
      isDense: true,
      filled: true,
      fillColor: Mix.baixa,
      hoverColor: Mix.media,
      errorText: erro,
      errorMaxLines: 3,
      contentPadding: const EdgeInsets.symmetric(horizontal: 12, vertical: 11),
      border: borda(Mix.linha),
      enabledBorder: borda(Mix.linha),
      focusedBorder: borda(Mix.primaria, 1.5),
      errorBorder: borda(Mix.erro),
      focusedErrorBorder: borda(Mix.erro, 1.5));
}

/// Caixa de diálogo no estilo do painel.
Future<T?> abrirJanela<T>(BuildContext context, String titulo, WidgetBuilder corpo) => showDialog<T>(
    context: context,
    builder: (c) => Theme(
        data: Mix.tema(c),
        child: Dialog(
            backgroundColor: Mix.branco,
            surfaceTintColor: Colors.transparent,
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
            child: ConstrainedBox(
                constraints: const BoxConstraints(maxWidth: 420),
                child: SingleChildScrollView(
                    padding: const EdgeInsets.all(24),
                    child: Column(
                        mainAxisSize: MainAxisSize.min,
                        crossAxisAlignment: CrossAxisAlignment.stretch,
                        children: [
                          Text(titulo, style: Mix.titulo(20)),
                          const SizedBox(height: 16),
                          Builder(builder: corpo),
                        ]))))));
