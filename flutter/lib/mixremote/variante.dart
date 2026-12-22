// Escolhas feitas na geração: flutter build ... --dart-define=MIXREMOTE_VARIANTE=tecnico|cliente
// O mesmo valor entra no lado Rust por variável de ambiente; `mixConferirGeracao` compara os dois.
import 'dart:ui';

const String mixVariante = String.fromEnvironment('MIXREMOTE_VARIANTE');
const bool mixCliente = mixVariante == 'cliente';
const bool mixTecnico = mixVariante == 'tecnico';

const String mixNome = mixCliente ? 'MixRemote Cliente' : 'MixRemote Técnico';

// Cores do modelo aprovado: primary-container e secondary.
const int mixCor = mixCliente ? 0x006A61 : 0x1D4ED8;
const Color mixCorPrimaria = Color(0xFF000000 | mixCor);
const Color mixCorErro = Color(0xFFBA1A1A);
const Color mixCorSucesso = Color(0xFF15803D);
const Color mixCorAviso = Color(0xFFB45309);

// Barra da sessão.
const Color mixBarraFundo = Color(0xFF11131B);
const Color mixBarraCaixa = Color(0xFF1E1F27);
const Color mixBarraCaixaAtiva = Color(0xFF2E3039);
const Color mixBarraTexto = Color(0xFFE2E1ED);
const Color mixBarraNumero = Color(0xFFB7C4FF);
const double mixAlturaBarra = mixTecnico ? 56 : 0;
