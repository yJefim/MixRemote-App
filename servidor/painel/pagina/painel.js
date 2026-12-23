// Página do painel administrativo do MixRemote.
const $ = (s, em = document) => em.querySelector(s);
const esc = (t) => String(t ?? "").replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
const ic = (nome) => `<svg class="i" aria-hidden="true"><use href="/arquivos/icones.svg?v={versao}#${nome}"/></svg>`;
const plural = (n, um, varios) => `${n} ${n === 1 ? um : varios}`;
const iniciais = (nome) => (nome || "?").trim().split(/\s+/).filter((_, i, l) => i === 0 || i === l.length - 1).map((p) => p[0]).join("").toUpperCase();
const idBonito = (id) => (/^\d+$/.test(id) ? id.replace(/\B(?=(\d{3})+$)/g, " ") : id);
const nomePc = (c) => c.apelido || c.nome || idBonito(c.id);

let d = null; // dados do servidor
let pagina = "geral", aba = null; // aba: empresa aberta em #empresas/12
let busca = "", filtro = "todos", escolhido = null, historico = null, parte = "resumo", tipoHistorico = "conexoes";
let servicos = null, buscaServico = ""; // { id, ...resposta do painel } do computador escolhido
let abas = [];
try { abas = JSON.parse(localStorage.getItem("abas")) ?? []; } catch {}
function lerEndereco() {
  const [p, id] = location.hash.slice(1).split("/");
  pagina = MENU.some((m) => m[0] === p) ? p : "geral";
  aba = pagina === "empresas" && id ? Number(id) : null;
  if (aba && !abas.includes(aba)) guardarAbas([...abas, aba]);
}
function guardarAbas(novas) {
  abas = novas;
  try { localStorage.setItem("abas", JSON.stringify(abas)); } catch {}
}

async function pedir(acao, corpo) {
  const r = await fetch(`/adm/${acao}`, { method: "POST", headers: { "x-mixremote": "1" }, body: corpo ? JSON.stringify(corpo) : null });
  const v = await r.json().catch(() => ({}));
  if (r.status === 401 && !["entrar", "criar"].includes(acao)) { d = null; entrada(false, "O seu acesso venceu. Entre de novo."); throw null; }
  if (!r.ok) throw new Error(v.erro || "O painel não respondeu. Tente de novo.");
  return v;
}
let some;
function avisar(texto) {
  const a = $("#aviso");
  a.textContent = texto; a.hidden = false;
  clearTimeout(some); some = setTimeout(() => (a.hidden = true), 4000);
}

function quando(t) {
  if (!t) return "nunca";
  const s = d.agora - t;
  if (s < 60) return "agora";
  if (s < 3600) return `há ${Math.floor(s / 60)} min`;
  if (s < 86400) return `há ${Math.floor(s / 3600)} h`;
  return new Date(t * 1000).toLocaleDateString("pt-BR");
}
const hora = (t) => new Date(t * 1000).toLocaleString("pt-BR", { day: "2-digit", month: "2-digit", hour: "2-digit", minute: "2-digit" });
function duracao(s) {
  if (s < 60) return "menos de 1 min";
  const h = Math.floor(s / 3600), m = Math.floor((s % 3600) / 60);
  return h ? `${h} h ${m} min` : `${m} min`;
}

// ------------------------------------------------------------ entrada
function entrada(primeira, erro = "") {
  $("#janela").close();
  document.title = "MixRemote · Entrar";
  $("#raiz").innerHTML = `
  <main class="min-h-screen grid place-items-center p-lg">
    <form data-envio="${primeira ? "criar" : "entrar"}" class="cartao rounded-xl w-full max-w-md p-2xl flex flex-col gap-lg">
      <img src="/arquivos/logo.png" alt="Mix Solução" class="h-16 w-auto self-start">
      <div class="flex flex-col gap-xs">
        <h1 class="font-headline text-headline-lg">${primeira ? "Crie o seu acesso de administrador" : "Painel administrativo"}</h1>
        <p class="text-body-md text-on-surface-variant">${primeira ? "Só você entra aqui. Depois, você cadastra as empresas e os técnicos." : "Entre com o seu usuário de administrador."}</p>
      </div>
      ${primeira ? campo("nome", "Seu nome", "", 'required autocomplete="name"') : ""}
      ${campo("usuario", "Usuário", "", 'required autocomplete="username" autocapitalize="none"')}
      ${campo("senha", "Senha", "", `required type="password" ${primeira ? 'minlength="10" autocomplete="new-password"' : 'autocomplete="current-password"'}`, primeira ? "Pelo menos 10 caracteres." : "")}
      <p data-erro role="alert" class="text-body-md text-error" ${erro ? "" : "hidden"}>${esc(erro)}</p>
      <button class="bt-1">${primeira ? "Criar acesso" : "Entrar"}</button>
    </form>
  </main>`;
  $("form input").focus();
}
/** Segundo passo da entrada. No primeiro acesso, mostra o QR para o aplicativo do celular. */
let senhaDigitada = null; // só enquanto falta o código
function telaCodigo(v) {
  document.title = "MixRemote · Código";
  $("#raiz").innerHTML = `
  <main class="min-h-screen grid place-items-center p-lg">
    <form data-envio="codigo" class="cartao rounded-xl w-full max-w-md p-2xl flex flex-col gap-lg">
      <img src="/arquivos/logo.png" alt="Mix Solução" class="h-16 w-auto self-start">
      <div class="flex flex-col gap-xs"><h1 class="font-headline text-headline-lg">${v.segredo ? "Proteja o seu acesso" : "Código do autenticador"}</h1>
        <p class="text-body-md text-on-surface-variant">${v.segredo ? "No celular, abra o Google Autenticador, ou outro parecido, toque em adicionar e leia este código." : "Abra o aplicativo autenticador no celular e digite o código do MixRemote."}</p></div>
      ${v.segredo ? `<svg viewBox="0 0 ${Number(v.lado)} ${Number(v.lado)}" role="img" aria-label="Código QR para o aplicativo autenticador" class="w-52 h-52 self-center bg-white border border-outline-variant rounded"><path d="${esc(v.qr)}" fill="#000" shape-rendering="crispEdges"/></svg>
      <p class="text-body-sm text-on-surface-variant">Sem câmera? Digite esta chave no aplicativo: <span class="font-mono text-mono-md text-on-surface break-words">${esc(v.segredo.replace(/.{4}(?=.)/g, "$& "))}</span></p>` : ""}
      ${campo("codigo", "Código de 6 números", "", 'required inputmode="numeric" autocomplete="one-time-code" maxlength="7"', "Pedido uma vez por dia neste computador.")}
      <p data-erro role="alert" class="text-body-md text-error" hidden></p>
      <button class="bt-1">Entrar</button><button type="button" data-acao="voltar" class="bt-2">Voltar</button>
    </form>
  </main>`;
  $("form input").focus();
}
const campo = (nome, titulo, valor = "", extra = "", ajuda = "") => `
  <label class="flex flex-col gap-xs text-label-lg">${titulo}
    <input name="${nome}" value="${esc(valor)}" class="campo" ${extra}>
    ${ajuda ? `<span class="text-body-sm text-on-surface-variant">${ajuda}</span>` : ""}
  </label>`;

// ------------------------------------------------------------ estrutura
const MENU = [["geral", "Visão geral", ic("dashboard")], ["empresas", "Empresas", ic("domain")], ["tecnicos", "Técnicos", ic("support_agent")], ["perfis", "Perfis", ic("badge")], ["historico", "Histórico", ic("history")]];

function moldura() {
  $("#raiz").innerHTML = `
  <div class="min-h-screen flex flex-col">
    <header class="h-16 bg-surface-container-lowest border-b border-outline-variant px-xl flex items-center justify-between gap-lg sticky top-0 z-20">
      <div class="flex items-center gap-xl">
        <img src="/arquivos/logo.png" alt="Mix Solução" class="h-10 w-auto">
        <span class="hidden sm:inline-flex items-center px-sm py-xs rounded bg-surface-container rotulo border border-outline-variant">Administração</span>
      </div>
      <label class="flex-1 max-w-md relative hidden md:flex items-center">
        <span class="absolute left-md text-on-surface-variant flex">${ic("search")}</span>
        <input id="busca" type="search" aria-label="Buscar" placeholder="Buscar máquina, empresa, IP, técnico ou ID..." class="w-full pl-[40px] pr-md py-sm rounded bg-surface-container-low border border-outline-variant text-body-md placeholder:text-on-surface-variant focus:border-primary focus:ring-1 focus:ring-primary">
      </label>
      <div class="flex items-center gap-sm">
        <div class="w-8 h-8 rounded-full bg-primary text-on-primary flex items-center justify-center font-mono text-label-sm">${esc(iniciais(d.nome))}</div>
        <div class="hidden sm:flex flex-col"><span class="text-title-sm">${esc(d.nome)}</span><span class="text-body-sm text-on-surface-variant">Administrador</span></div>
        <button type="button" data-acao="sair" class="bt-2 !px-sm ml-sm" aria-label="Sair" title="Sair">${ic("logout")}</button>
      </div>
    </header>
    <div class="flex-1 flex flex-col lg:flex-row">
      <aside class="lg:w-60 shrink-0 bg-surface-container-lowest border-b lg:border-b-0 lg:border-r border-outline-variant p-lg flex lg:flex-col justify-between gap-lg overflow-x-auto">
        <nav id="menu" aria-label="Menu" class="flex lg:flex-col gap-xs"></nav>
        <div class="hidden lg:flex bg-surface-container-low border border-outline-variant rounded-md p-md flex-col gap-xs">
          <span class="rotulo !text-secondary">Servidor ligado</span>
          <span class="text-body-sm text-on-surface-variant">Painel ${esc(d.versao)} · neste computador</span>
        </div>
      </aside>
      <main id="miolo" class="flex-1 p-xl flex flex-col gap-xl min-w-0"></main>
    </div>
  </div>`;
  $("#busca").value = busca;
}

function desenhar() {
  document.title = "MixRemote · Administração";
  // Empresa apagada: a aba e o endereço dela somem. O número pode voltar em uma empresa nova.
  if (abas.some((id) => !d.empresas.some((e) => e.id === id))) guardarAbas(abas.filter((id) => d.empresas.some((e) => e.id === id)));
  if (aba && !abas.includes(aba)) { aba = null; history.replaceState(null, "", "#empresas"); }
  trocar($("#menu"), `<span class="px-md py-xs rotulo hidden lg:block">Controle central</span>` + MENU.map(([k, nome, icone]) => `
    <a href="#${k}" ${k === pagina ? 'aria-current="page"' : ""} class="flex items-center gap-md px-md py-sm rounded text-label-lg whitespace-nowrap ${k === pagina ? "bg-surface-container text-primary border border-outline-variant" : "border border-transparent text-on-surface-variant hover:bg-surface-container-low hover:text-on-surface"}">${icone}<span>${nome}</span></a>`).join(""));
  $("#busca").placeholder = pagina === "empresas" && !aba ? "Buscar empresa, CNPJ, servidor ou computador..." : "Buscar máquina, empresa, CNPJ, IP ou ID...";
  trocar($("#miolo"), ({ geral, empresas, tecnicos, perfis, historico: telaHistorico })[pagina]());
}
/** Só mexe na página quando o conteúdo muda, e mantém o foco e a rolagem de quem está usando. */
function trocar(alvo, html) {
  if (alvo.html === html) return;
  const el = document.activeElement, { acao, id } = el.dataset;
  const mesmo = !alvo.contains(el) ? "" : el.id ? `[id="${CSS.escape(el.id)}"]` : acao ? `[data-acao="${acao}"]${id ? `[data-id="${CSS.escape(id)}"]` : ""}` : `[href="${el.getAttribute("href")}"]`;
  const posicao = mesmo ? [...alvo.querySelectorAll(mesmo)].indexOf(el) : 0;
  const rolagem = alvo.onde === location.hash ? [...alvo.querySelectorAll(".overflow-x-auto")].map((x) => x.scrollLeft) : null;
  const alturas = rolagem && Object.fromEntries([...alvo.querySelectorAll("[data-rola]")].map((x) => [x.dataset.rola, x.scrollTop]));
  const letra = el.selectionStart ?? null;
  alvo.innerHTML = alvo.html = html;
  if (alturas) alvo.querySelectorAll("[data-rola]").forEach((x) => (x.scrollTop = alturas[x.dataset.rola] ?? 0));
  alvo.onde = location.hash;
  const aberta = $("nav [aria-current]", alvo)?.parentElement;
  if (rolagem) alvo.querySelectorAll(".overflow-x-auto").forEach((x, i) => (x.scrollLeft = rolagem[i] ?? 0));
  else if (aberta) aberta.parentElement.scrollLeft = aberta.offsetLeft - aberta.parentElement.offsetLeft - 48;
  if (mesmo) {
    const iguais = alvo.querySelectorAll(mesmo);
    (iguais[posicao] ?? iguais[0] ?? $("nav [aria-current]", alvo))?.focus({ preventScroll: true });
    if (letra !== null) document.activeElement.setSelectionRange?.(letra, letra);
  }
}
const topo = (titulo, texto, botoes = "") => `
  <div class="flex flex-wrap items-center justify-between gap-lg">
    <div class="flex flex-col gap-xs min-w-0 break-words"><h1 class="font-headline text-headline-lg">${titulo}</h1><p class="text-body-md text-on-surface-variant">${texto}</p></div>
    <div class="flex items-center gap-sm">${botoes}</div>
  </div>`;
const vazio = (texto, botao = "") => `<div class="cartao p-2xl flex flex-col items-center gap-lg text-center"><p class="text-body-md text-on-surface-variant max-w-md">${texto}</p>${botao}</div>`;
const tabela = (colunas, linhas) => `<div class="bg-surface-container-lowest border border-outline-variant rounded-md overflow-x-auto"><table class="w-full text-left border-collapse">
  <thead class="bg-surface-container-low border-b border-outline-variant"><tr>${colunas.map((c, i) => `<th scope="col" class="px-md py-md ${c === "Ação" && i ? "text-right" : ""}"><span class="rotulo">${c}</span></th>`).join("")}</tr></thead>
  <tbody class="divide-y divide-outline-variant">${linhas.join("")}</tbody></table></div>`;
const duas = (a, b, classe = "text-body-sm text-on-surface-variant") => `<div class="flex flex-col"><span class="text-title-sm">${a}</span><span class="${classe}">${b}</span></div>`;

const empresaDe = (c) => d.empresas.find((e) => e.id === c.empresa);
const casa = (...t) => t.join(" ").toLocaleLowerCase("pt-BR").includes(busca.toLocaleLowerCase("pt-BR").trim());

// ------------------------------------------------------------ visão geral
function geral() {
  const todos = d.computadores, sessoes = todos.filter((c) => c.tecnico !== null);
  const novos = todos.filter((c) => !c.empresa);
  const kpi = (nome, icone, n, texto, cor = "text-on-surface-variant") => `
    <article class="cartao p-lg flex flex-col justify-between gap-sm"><header class="flex items-center justify-between gap-sm"><span class="rotulo">${nome}</span><span class="text-primary flex">${icone}</span></header>
    <div class="flex items-baseline justify-between gap-sm"><p class="font-headline text-display-lg tabular-nums">${n}</p><span class="text-body-sm ${cor}">${texto}</span></div></article>`;
  return topo("Empresas e computadores", "Acompanhe os computadores dos clientes e os atendimentos em andamento.", `
      <button type="button" data-acao="novo-computador" class="bt-2">${ic("add_to_queue")}Adicionar pelo ID</button>
      <button type="button" data-acao="nova-empresa" class="bt-1">${ic("add_circle")}Nova empresa</button>`) + `
  <section aria-label="Resumo" class="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-4 gap-lg">
    ${kpi("Máquinas online", ic("computer"), todos.filter((c) => c.ligado).length, `de ${plural(todos.length, "cadastrada", "cadastradas")}`, "text-secondary")}
    ${kpi("Sessões ativas", ic("cast_connected"), sessoes.length, sessoes.length ? "acompanhe na lista" : "nenhuma agora")}
    ${kpi("Empresas", ic("domain"), d.empresas.length, novos.length ? `${plural(novos.length, "máquina", "máquinas")} sem empresa` : "tudo organizado", novos.length ? "text-warning" : "text-success")}
    ${kpi("Técnicos", ic("support_agent"), d.usuarios.filter((u) => u.ativo).length, "com acesso")}
  </section>` + listaPcs(todos, ["Os computadores aparecem aqui sozinhos, poucos segundos depois de instalar o MixRemote Cliente neles. Você também pode adicionar um pelo ID."]);
}
/** Filtros, tabela e detalhe de um grupo de computadores. */
function listaPcs(todos, nada) {
  if (!todos.length) return vazio(...nada);
  const FILTROS = [["todos", "Todos", () => true], ["ligados", "Online", (c) => c.ligado], ["sessao", "Em sessão", (c) => c.tecnico !== null], ["novos", "Sem empresa", (c) => !c.empresa], ["desligados", "Offline", (c) => !c.ligado]].filter((f) => !(aba && f[0] === "novos"));
  const lista = todos.filter(FILTROS.find((f) => f[0] === filtro)[2])
    .filter((c) => casa(nomePc(c), c.nome, c.id, idBonito(c.id), c.ip, c.usuario, c.tecnico ?? "", ...(aba ? [] : buscaDe(empresaDe(c)))));
  if (!lista.some((c) => c.id === escolhido)) escolhido = lista[0]?.id ?? null;
  return `
  <div class="grid grid-cols-1 xl:grid-cols-12 gap-xl items-start">
    <section class="xl:col-span-8 flex flex-col gap-md min-w-0">
      <div class="flex flex-wrap items-center gap-sm">${FILTROS.map(([k, nome, f]) => `<button type="button" id="f-${k}" data-acao="filtrar" data-id="${k}" aria-pressed="${filtro === k}" class="bt-p ${filtro === k ? "bg-primary text-on-primary" : "bg-surface-container-lowest border border-outline-variant text-on-surface-variant hover:text-on-surface"}">${nome} (${todos.filter(f).length})</button>`).join("")}
        <span class="ml-auto text-body-sm text-on-surface-variant">Clique em um computador para ver mais</span></div>
      ${lista.length ? `<ul class="grid grid-cols-[repeat(auto-fill,minmax(200px,1fr))] gap-md">${lista.map(cartaoPc).join("")}</ul>` : vazio("Nenhum computador encontrado com essa busca ou filtro.")}
    </section>
    ${inspetor(todos.find((c) => c.id === escolhido))}
  </div>`;
}
/** Um computador: sistema e nome em cima, situação e ID embaixo. O fundo colorido é só de quem está ligado. */
function cartaoPc(c) {
  const android = /android/i.test(c.sistema), e = empresaDe(c), id = esc(c.id);
  const fundo = !c.ligado ? "bg-surface-container-high text-on-surface-variant" : android ? "bg-secondary text-on-secondary" : "bg-primary text-on-primary";
  const [ponto, situacao] = c.tecnico !== null ? ["bg-primary", "Em sessão"] : c.ligado ? ["bg-success", "Online"] : c.visto ? ["bg-error", "Offline"] : ["bg-warning", "Aguardando"];
  return `<li data-acao="escolher" data-id="${id}" class="cartao overflow-hidden flex flex-col cursor-pointer hover:border-primary ${c.id === escolhido ? "ring-2 ring-primary border-primary" : ""}">
    <button type="button" id="c-${id}" data-acao="escolher" data-id="${id}" ${c.id === escolhido ? 'aria-current="true"' : ""} class="grande ${fundo} flex-1 min-h-[136px] p-md flex flex-col items-center justify-center gap-xs text-center min-w-0">
      ${android ? ic("android") : ic("desktop_windows")}<span class="w-full text-title-sm break-words">${esc(nomePc(c))}</span>
      ${aba ? "" : `<span class="w-full text-body-sm break-words">${e ? esc(e.nome) : "Sem empresa"}</span>`}</button>
    <div class="p-md flex items-center justify-between gap-sm"><div class="flex flex-col min-w-0">
      <span class="text-title-sm tabular-nums whitespace-nowrap">${esc(idBonito(c.id))}</span><span class="flex items-center gap-xs text-body-sm text-on-surface-variant"><span class="w-2 h-2 rounded-full shrink-0 ${ponto}"></span>${situacao}</span></div>
      <button type="button" id="e-${id}" data-acao="editar-computador" data-id="${id}" class="bt-p ${e ? "border border-outline-variant hover:bg-surface-container-low" : "bg-primary text-on-primary hover:bg-primary-container"}">${e ? "Editar" : "Organizar"}</button></div></li>`;
}
/** Como está a troca de ID pedida para este computador. */
function avisoTroca(c) {
  if (!c.troca) return "";
  return c.troca.erro ? `<p role="alert" class="text-body-sm text-error">O ID não mudou. ${esc(c.troca.erro)}</p>`
    : `<p role="status" class="text-body-sm text-on-surface-variant">Mudando o ID para <strong>${esc(idBonito(c.troca.novo))}</strong>. Pode levar até um minuto.</p>`;
}
function inspetor(c) {
  if (!c) return "";
  const caixa = (nome, valor, larga) => `<div class="${larga ? "col-span-2" : ""} bg-surface-container-low rounded p-md flex flex-col gap-xs min-w-0"><dt class="rotulo">${nome}</dt><dd class="${larga ? "text-body-md" : "font-mono text-mono-md"} break-words">${esc(valor || "—")}</dd></div>`;
  const aba = (k, nome) => `<button type="button" id="parte-${k}" data-acao="parte" data-id="${k}" aria-pressed="${parte === k}" class="flex-1 py-sm border-b-2 text-label-lg ${parte === k ? "border-primary text-primary" : "border-transparent text-on-surface-variant hover:text-on-surface"}">${nome}</button>`;
  return `<aside id="detalhe" aria-label="Computador escolhido" class="xl:col-span-4 xl:sticky xl:top-20 scroll-mt-20 cartao p-xl flex flex-col gap-lg min-w-0">
    <header class="flex items-start justify-between gap-md pb-md border-b border-outline-variant"><div class="flex flex-col gap-xs min-w-0">
      <span class="rotulo !text-primary">Dispositivo</span><h2 class="font-headline text-headline-md break-words">${esc(nomePc(c))}</h2><span class="text-body-sm text-on-surface-variant">${esc(c.sistema.replace(/^[^/]* \/ /, "") || "Ainda não enviou os dados")}</span></div><span class="text-primary flex">${ic("dns")}</span></header>
    <div class="flex -mt-md border-b border-outline-variant">${aba("resumo", "Resumo")}${aba("desempenho", "Desempenho")}${aba("servicos", "Serviços")}</div>
    ${parte === "desempenho" ? desempenho(c) : parte === "servicos" ? telaServicos(c) : `<dl class="grid grid-cols-2 gap-md">${caixa("Endereço IP", c.ip)}${caixa("Último sinal", quando(c.visto))}${caixa("Empresa", empresaDe(c)?.nome ?? "Sem empresa", 1)}
      ${caixa("Nome no Windows", [c.nome, c.usuario].filter(Boolean).join(" · "), 1)}${caixa("Memória", c.memoria)}${caixa("Programa", c.versao)}
      ${c.tecnico !== null ? caixa("Técnico conectado", c.tecnico || "Sem identificação", 1) : ""}</dl>${c.visto && !c.cifrado ? '<p class="text-body-sm text-warning">Este computador usa um MixRemote Cliente antigo, que envia os avisos sem cifra. Atualize-o.</p>' : ""}`}
    <footer class="flex flex-col gap-sm pt-md border-t border-outline-variant">
      <button type="button" data-acao="editar-computador" data-id="${esc(c.id)}" class="bt-1">${ic("edit")}Nome e empresa</button>
      ${c.tecnico !== null ? `<button type="button" data-acao="encerrar" data-id="${esc(c.id)}" class="bt-x">Encerrar sessão ativa</button>` : ""}
      ${avisoTroca(c)}
      <div class="grid grid-cols-2 gap-sm"><button type="button" data-acao="mudar-id" data-id="${esc(c.id)}" ${c.troca && !c.troca.erro ? "disabled" : ""} class="bt-2">Mudar o ID</button>
      <button type="button" data-acao="apagar-computador" data-id="${esc(c.id)}" class="bt-2 !text-error">Excluir</button></div>
    </footer></aside>`;
}

const giga = (b) => (b >= 1024 ** 4 ? `${(b / 1024 ** 4).toLocaleString("pt-BR", { maximumFractionDigits: 1 })} TB` : `${Math.round(b / 1024 ** 3)} GB`);
/** Uma medida: nome, modelo, barra de uso e números. */
function medida(nome, modelo, uso, texto) {
  const cheio = uso >= 90;
  return `<div class="flex flex-col gap-xs"><div class="flex justify-between gap-md text-body-md"><span>${nome}</span><span class="font-mono text-mono-md ${cheio ? "text-error" : ""}">${uso === null ? "—" : `${uso}%`}</span></div>
    <svg viewBox="0 0 100 4" preserveAspectRatio="none" aria-hidden="true" class="w-full h-2 rounded bg-surface-container-high"><rect width="${uso ?? 0}" height="4" class="${cheio ? "fill-error" : "fill-primary"}"/></svg>
    <span class="text-body-sm text-on-surface-variant">${[modelo, texto].filter(Boolean).join(" · ")}</span></div>`;
}
function desempenho(c) {
  const p = c.desempenho;
  if (!p) return texto(c.ligado ? "Este computador ainda não envia o desempenho. Atualize o MixRemote Cliente dele." : "Os dados aparecem quando o computador estiver ligado, com o MixRemote Cliente atualizado.");
  const bloco = (titulo, corpo) => `<section class="bg-surface-container-low rounded p-md flex flex-col gap-md min-w-0 break-words"><h3 class="rotulo">${titulo}</h3>${corpo}</section>`;
  const parte = (a, b) => (b ? Math.min(100, Math.round((a / b) * 100)) : null);
  const { cpu, memoria: m, discos } = p;
  return `<div class="flex flex-col gap-md">
    ${c.ligado ? "" : `<p class="text-body-sm text-warning">Computador desligado. Estes dados são de ${quando(p.em)}.</p>`}
    ${bloco("Processador", medida("Em uso", "", cpu.uso, `${esc(cpu.modelo || "Modelo não informado")} · ${plural(cpu.nucleos ?? 0, "núcleo", "núcleos")}, ${cpu.logicos ?? 0} lógicos`))}
    ${bloco("Memória RAM", medida("Em uso", "", parte(m.usada, m.total), `${giga(m.usada)} de ${giga(m.total)}`)
      + `<ul class="text-body-sm text-on-surface-variant flex flex-col gap-xs">${m.pentes.map((x) => `<li>${[giga(x.tamanho), esc(x.tipo), x.mhz ? `${x.mhz} MHz` : "", esc(x.modelo || "modelo não informado")].filter(Boolean).join(" · ")}</li>`).join("") || "<li>Modelo não informado</li>"}</ul>`)}
    ${bloco(`Discos (${discos.length})`, discos.map((x) => `<div class="flex flex-col gap-sm"><span class="text-title-sm">${esc(x.modelo || "Modelo não informado")}</span><span class="text-body-sm text-on-surface-variant">${[esc(x.tipo), giga(x.tamanho)].filter(Boolean).join(" · ")}</span>
      ${x.volumes.map((v) => medida(`Unidade ${esc(v.letra)}:`, "", parte(v.total - v.livre, v.total), `${giga(v.livre)} livres de ${giga(v.total)}`)).join("") || '<span class="text-body-sm text-on-surface-variant">Sem unidade no Windows</span>'}</div>`).join('<hr class="border-outline-variant">') || texto("Nenhum disco informado."))}
  </div>`;
}

const FAZER = { iniciar: ["Iniciar", "iniciado"], parar: ["Parar", "parado"], reiniciar: ["Reiniciar", "reiniciado"] };
const ESTADOS = { ligado: "selo-ok", parado: "selo-no", pausado: "selo-at", mudando: "selo-at" };
function telaServicos(c) {
  if (!c.ligado) return texto("O computador está desligado. Os serviços só aparecem com ele ligado.");
  const s = servicos?.id === c.id ? servicos : null;
  if (!s?.lista) return texto(s?.erro ? esc(s.erro) : s?.demora ? "O computador não respondeu. Atualize o MixRemote Cliente dele." : "Buscando os serviços. Pode levar até 20 segundos...");
  const l = s.lista.filter((x) => `${x.titulo} ${x.nome}`.toLocaleLowerCase("pt-BR").includes(buscaServico.toLocaleLowerCase("pt-BR").trim()))
    .sort((a, b) => (a.titulo || a.nome).localeCompare(b.titulo || b.nome, "pt-BR"));
  const u = s.ultima, m = s.mudanca;
  return `<div class="flex flex-col gap-md min-w-0">
    ${m ? `<p role="status" class="bg-surface-container rounded p-md text-body-md break-words">${FAZER[m.fazer][0]} <strong>${esc(m.servico)}</strong>: ${m.entregue ? "o computador está executando..." : "esperando o computador receber..."}</p>`
      : u && s.agora - u.inicio < 600 ? `<p role="status" class="rounded p-md text-body-md break-words ${u.certo ? "bg-surface-container-low" : "bg-error-container text-error"}">${FAZER[u.fazer][0]} <strong>${esc(u.servico)}</strong>: ${esc(u.resultado)}</p>` : ""}
    <input id="busca-servico" type="search" value="${esc(buscaServico)}" aria-label="Buscar serviço" placeholder="Buscar serviço..." class="campo">
    <span class="text-body-sm text-on-surface-variant">${plural(l.length, "serviço", "serviços")} · lista de ${s.agora - s.em < 60 ? "agora" : quando(s.em)}</span>
    <ul data-rola="s-${esc(c.id)}" class="flex flex-col divide-y divide-outline-variant border border-outline-variant rounded max-h-96 overflow-y-auto">${l.map((x) => `
      <li class="p-md flex flex-col gap-sm min-w-0"><div class="flex items-start justify-between gap-md"><span class="min-w-0 break-words text-title-sm">${esc(x.titulo || x.nome)}</span><span class="selo ${ESTADOS[x.estado] ?? "selo-at"}">${esc(x.estado)}</span></div>
        <span class="text-body-sm text-on-surface-variant break-words">${[esc(x.nome), esc(x.inicio)].filter(Boolean).join(" · ")}</span>
        ${x.essencial && x.estado !== "parado" ? '<span class="text-body-sm text-on-surface-variant">Essencial: não pode ser parado</span>'
          : `<div class="flex gap-sm">${(x.estado === "parado" ? ["iniciar"] : ["reiniciar", "parar"]).map((f) => `<button type="button" data-acao="servico-${f}" data-id="${esc(x.nome)}" ${m || x.estado === "mudando" ? "disabled" : ""} class="bt-p border border-outline-variant hover:bg-surface-container-low disabled:opacity-50">${FAZER[f][0]}</button>`).join("")}</div>`}</li>`).join("") || `<li class="p-md text-body-md">Nenhum serviço com esse nome.</li>`}</ul></div>`;
}
function perguntarServico(nome, fazer) {
  const s = servicos.lista.find((x) => x.nome === nome), c = achar(d.computadores, servicos.id);
  abrir(`${FAZER[fazer][0]} serviço`, `<input type="hidden" name="id" value="${esc(c.id)}"><input type="hidden" name="servico" value="${esc(nome)}"><input type="hidden" name="fazer" value="${fazer}">`
    + texto(`${FAZER[fazer][0]} <strong>${esc(s?.titulo || nome)}</strong> em <strong>${esc(nomePc(c))}</strong>?${fazer === "iniciar" ? "" : " Os programas que usam esse serviço param de funcionar enquanto ele estiver parado, e os serviços que dependem dele também param. Avise quem está usando o computador."}`),
    "servico", FAZER[fazer][0], fazer === "parar");
}
let pedindo = false;
async function buscarServicos() {
  const id = escolhido;
  if (parte !== "servicos" || !d || !id || pedindo || document.hidden || $("#janela").open || !$("#detalhe") || !achar(d.computadores, id)?.ligado) return;
  pedindo = true;
  try { const r = await pedir("servicos", { id }); if (id === escolhido && d) { servicos = { id, ...r }; desenhar(); } } catch {} finally { pedindo = false; }
}
setInterval(buscarServicos, 2000);

// ------------------------------------------------------------ outras telas
const pcsDe = (e) => d.computadores.filter((c) => c.empresa === e.id);
function contagem(l) {
  if (!l.length) return "Nenhum computador";
  const s = l.filter((c) => c.tecnico !== null).length;
  return [plural(l.length, "computador", "computadores"), `${l.filter((c) => c.ligado).length} online`, s ? `${s} em sessão` : ""].filter(Boolean).join(" · ");
}
function linhaDeAbas() {
  const uma = (href, nome, ativa, id) => `<div class="flex items-center shrink-0 border-r border-outline-variant border-t-2 ${ativa ? "bg-surface-container-lowest border-t-primary text-primary" : "border-t-transparent text-on-surface-variant hover:bg-surface-container"}">
    <a href="${href}" ${ativa ? 'aria-current="page"' : ""} title="${esc(nome)}" class="pl-lg ${id ? "pr-sm" : "pr-lg"} py-md text-label-lg max-w-[240px] truncate">${esc(nome)}</a>
    ${id ? `<button type="button" data-acao="fechar-aba" data-id="${id}" aria-label="Fechar aba ${esc(nome)}" title="Fechar aba" class="mr-sm w-6 h-6 rounded grid place-items-center hover:bg-surface-container-high">${ic("close")}</button>` : ""}</div>`;
  return `<nav aria-label="Empresas abertas" class="-mt-xl -mx-xl flex overflow-x-auto bg-surface-container-low border-b border-outline-variant">
    ${uma("#empresas", "Todas as empresas", !aba)}${abas.map((id) => d.empresas.find((e) => e.id === id)).filter(Boolean).map((e) => uma(`#empresas/${e.id}`, `${e.nome} (${pcsDe(e).length})`, aba === e.id, e.id)).join("")}</nav>`;
}
const soTexto = (cnpj) => cnpj.replace(/[^0-9A-Z]/gi, "");
/** Por onde se acha uma empresa. O CNPJ vale com ou sem pontos. */
const buscaDe = (e) => (e ? [e.nome, e.cnpj, soTexto(e.cnpj), e.servidor, e.observacao] : []);
const dadosDe = (e) => [e.cnpj && `CNPJ ${esc(e.cnpj)}`, e.servidor && `Servidor ${esc(e.servidor)}`].filter(Boolean).join(" · ");
function empresas() {
  const e = d.empresas.find((x) => x.id === aba);
  if (e) {
    const botao = `<button type="button" data-acao="juntar" data-id="${e.id}" class="bt-1">${ic("add_circle")}Adicionar computadores</button>`;
    return linhaDeAbas() + topo(esc(e.nome), [contagem(pcsDe(e)), dadosDe(e), esc(e.observacao)].filter(Boolean).join(" · "), `
      <button type="button" data-acao="editar-empresa" data-id="${e.id}" class="bt-2">${ic("edit")}Editar empresa</button>${botao}`) + listaPcs(pcsDe(e), ["Esta empresa ainda não tem computadores."]);
  }
  const lista = d.empresas.filter((x) => casa(...buscaDe(x), ...pcsDe(x).flatMap((c) => [nomePc(c), c.nome, c.id, idBonito(c.id), c.ip])));
  const botao = `<button type="button" data-acao="nova-empresa" class="bt-1">${ic("add_circle")}Nova empresa</button>`;
  return (d.empresas.length ? linhaDeAbas() : "") + topo("Empresas", "Abra uma empresa para ver os computadores dela. A mesma lista aparece no MixRemote Técnico.", d.empresas.length ? botao : "") + (lista.length ? `
    <section class="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-3 gap-lg">${lista.map((x) => `
      <article class="cartao p-lg flex flex-col gap-md">
        <a href="#empresas/${x.id}" class="flex items-center gap-md group"><span class="text-primary flex">${ic("domain")}</span>
          <span class="flex-1 min-w-0 flex flex-col"><span class="text-title-md truncate group-hover:text-primary">${esc(x.nome)}</span><span class="text-body-sm text-on-surface-variant">${contagem(pcsDe(x))}</span></span>
          <span class="text-on-surface-variant flex">${ic("chevron_right")}</span></a>
        ${dadosDe(x) ? `<p class="text-body-sm break-words">${dadosDe(x)}</p>` : ""}
        ${x.observacao ? `<p class="text-body-sm text-on-surface-variant break-words">${esc(x.observacao)}</p>` : ""}
        <footer class="mt-auto flex justify-end gap-sm"><button type="button" id="ee-${x.id}" data-acao="editar-empresa" data-id="${x.id}" class="bt-p border border-outline-variant hover:bg-surface-container-low">Editar</button>
          <button type="button" data-acao="apagar-empresa" data-id="${x.id}" class="bt-p text-error hover:bg-error-container">Apagar</button></footer>
      </article>`).join("")}</section>` : d.empresas.length ? vazio("Nenhuma empresa encontrada com essa busca.") : vazio("Cadastre a primeira empresa. Depois, abra a empresa e adicione os computadores.", botao));
}
function tecnicos() {
  const lista = d.usuarios.filter((u) => casa(u.nome, u.usuario));
  return topo("Técnicos", "Quem está aqui entra no MixRemote Técnico. O perfil define o que cada um vê e pode fazer.", `<button type="button" data-acao="novo-tecnico" class="bt-1">${ic("add_circle")}Novo técnico</button>`) + tabela(["Nome", "Acesso", "Autenticador", "Última atividade", "Ação"], lista.map((u) => `
    <tr><td class="px-md py-md">${duas(esc(u.nome), esc(u.usuario))}</td><td class="px-md py-md">${u.adm ? '<span class="selo selo-az">Administrador</span>' : u.ativo ? `<span class="selo selo-ok">${esc(perfilDe(u)?.nome ?? "Sem perfil")}</span>` : '<span class="selo selo-no">Desativado</span>'}</td><td class="px-md py-md">${u.codigo ? '<span class="selo selo-ok">Ativo</span>' : '<span class="selo selo-at">Falta cadastrar</span>'}</td><td class="px-md py-md font-mono text-mono-md">${quando(u.visto)}</td>
      <td class="px-md py-md text-right whitespace-nowrap"><button type="button" id="et-${u.id}" data-acao="editar-tecnico" data-id="${u.id}" class="bt-p border border-outline-variant hover:bg-surface-container-low">Editar</button>
      ${u.codigo ? `<button type="button" id="rc-${u.id}" data-acao="refazer-codigo" data-id="${u.id}" class="bt-p border border-outline-variant hover:bg-surface-container-low">Refazer autenticador</button>` : ""}
      ${u.id === d.eu || !u.ativo ? "" : `<button type="button" id="ct-${u.id}" data-acao="cortar-tecnico" data-id="${u.id}" class="bt-p border border-outline-variant text-error hover:bg-error-container">Cortar acesso</button>`}
      ${u.id === d.eu ? "" : `<button type="button" data-acao="apagar-tecnico" data-id="${u.id}" class="bt-p text-error hover:bg-error-container">Apagar</button>`}</td></tr>`));
}
const perfilDe = (u) => d.perfis.find((p) => p.id === u.perfil);
function perfis() {
  const lista = d.perfis.filter((p) => casa(p.nome));
  const pode = (sim, nome) => `<li class="flex items-center gap-sm ${sim ? "" : "text-on-surface-variant"}"><span class="flex ${sim ? "text-success" : ""}">${sim ? ic("check") : ic("close")}</span>${nome}${sim ? "" : '<span class="sr-only"> (não)</span>'}</li>`;
  const botao = `<button type="button" data-acao="novo-perfil" class="bt-1">${ic("add_circle")}Novo perfil</button>`;
  return topo("Perfis de acesso", "O que cada grupo de técnicos vê e pode fazer. A mudança vale na hora.", botao) + (lista.length ? `
    <section class="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-3 gap-lg">${lista.map((p) => { const n = d.usuarios.filter((u) => u.perfil === p.id).length; return `
      <article class="cartao p-lg flex flex-col gap-md min-w-0"><header class="flex flex-col"><h2 class="text-title-md break-words">${esc(p.nome)}</h2><span class="text-body-sm text-on-surface-variant">${n ? plural(n, "técnico", "técnicos") : "Nenhum técnico"}</span></header>
        <ul class="flex flex-col gap-xs text-body-md">${pode(true, "Ver computadores e desempenho")}${pode(p.conectar, "Conectar e enviar arquivos")}${pode(p.editar, "Cadastrar e editar empresas e computadores")}${pode(p.servicos, "Reiniciar serviços")}</ul>
        <p class="text-body-sm text-on-surface-variant break-words">${p.todas ? "Todas as empresas" : esc(d.empresas.filter((e) => p.empresas.includes(e.id)).map((e) => e.nome).join(", ")) || "Nenhuma empresa"}</p>
        <footer class="mt-auto flex justify-end gap-sm"><button type="button" id="ep-${p.id}" data-acao="editar-perfil" data-id="${p.id}" class="bt-p border border-outline-variant hover:bg-surface-container-low">Editar</button>
          <button type="button" data-acao="apagar-perfil" data-id="${p.id}" class="bt-p text-error hover:bg-error-container">Apagar</button></footer></article>`; }).join("")}</section>` : vazio("Nenhum perfil encontrado.", d.perfis.length ? "" : botao));
}
const TIPOS = ["Tela", "Arquivos", "Túnel", "Câmera", "Terminal"];
function telaHistorico() {
  const servico = tipoHistorico === "acoes";
  const abas = `<div class="flex gap-sm">${[["conexoes", "Conexões"], ["acoes", "Serviços"]].map(([k, nome]) => `<button type="button" id="h-${k}" data-acao="tipo-historico" data-id="${k}" aria-pressed="${tipoHistorico === k}" class="bt-p ${tipoHistorico === k ? "bg-primary text-on-primary" : "bg-surface-container-lowest border border-outline-variant text-on-surface-variant hover:text-on-surface"}">${nome}</button>`).join("")}</div>`;
  if (!historico) {
    const pedido = tipoHistorico;
    pedir(servico ? "acoes" : "historico").then((h) => { if (pedido === tipoHistorico) { historico = h; desenhar(); } }, avisarErro);
    return topo("Histórico", "Carregando...") + abas;
  }
  const lista = historico.filter((h) => casa(h.nome, h.empresa ?? "", h.tecnico ?? h.quem, h.servico ?? ""));
  const nada = vazio(historico.length ? "Nada encontrado com essa busca." : servico ? "Nenhum serviço mudado ainda." : "Nenhuma conexão registrada ainda.");
  if (servico) return topo("Histórico", "As 500 mudanças de serviço mais recentes.") + abas + (lista.length ? tabela(["Quando", "Quem", "Computador", "Pedido", "Resultado"], lista.map((h) => `
    <tr><td class="px-md py-md font-mono text-mono-md whitespace-nowrap">${hora(h.inicio)}</td><td class="px-md py-md text-title-sm">${esc(h.quem)}</td>
    <td class="px-md py-md">${duas(esc(h.nome), esc(h.empresa ?? "Sem empresa"))}</td><td class="px-md py-md">${duas(FAZER[h.fazer]?.[0] ?? "", esc(h.servico))}</td>
    <td class="px-md py-md text-body-md break-words">${h.fim ? `<span class="${h.certo ? "" : "text-error"}">${esc(h.resultado)}</span>` : '<span class="selo selo-az">Em andamento</span>'}</td></tr>`)) : nada);
  return topo("Histórico", "As 500 conexões mais recentes. A tela do cliente não é gravada.") + abas + (lista.length ? tabela(["Início", "Técnico", "Computador", "Tipo", "Duração"], lista.map((h) => `
    <tr><td class="px-md py-md font-mono text-mono-md whitespace-nowrap">${hora(h.inicio)}</td><td class="px-md py-md text-title-sm">${esc(h.tecnico || "Sem identificação")}</td>
    <td class="px-md py-md">${duas(esc(h.nome), esc(h.empresa ?? "Sem empresa"))}</td><td class="px-md py-md text-body-md">${TIPOS[h.tipo] ?? "Outro"}</td>
    <td class="px-md py-md text-body-md">${h.fim ? duracao(h.fim - h.inicio) : '<span class="selo selo-az">Em andamento</span>'}</td></tr>`)) : nada);
}

// ------------------------------------------------------------ janelas
function abrir(titulo, corpo, envio, botao, perigo) {
  const j = $("#janela");
  j.innerHTML = `<form data-envio="${envio}" class="p-xl flex flex-col gap-lg"><h2 id="titulo" class="font-headline text-headline-md">${titulo}</h2>${corpo}
    <p data-erro role="alert" hidden class="text-body-md text-error"></p>
    <footer class="flex justify-end gap-md pt-lg border-t border-outline-variant"><button type="button" data-acao="fechar" class="bt-2">Cancelar</button><button class="${perigo ? "bt-x" : "bt-1"}">${botao}</button></footer></form>`;
  j.showModal();
  ($("input:not([type=hidden]),select", j) ?? $("[data-acao=fechar]", j)).focus();
}
const oculto = (id) => `<input type="hidden" name="id" value="${esc(id)}">`;
const texto = (t) => `<p class="break-words text-body-md text-on-surface-variant">${t}</p>`;
function janelaEmpresa(e) {
  abrir(e ? "Editar empresa" : "Nova empresa", (e ? oculto(e.id) : "") + campo("nome", "Nome da empresa", e?.nome, 'required maxlength="80"') + campo("cnpj", "CNPJ (opcional)", e?.cnpj, 'maxlength="24" autocomplete="off" placeholder="00.000.000/0000-00"')
    + campo("servidor", "Servidor (opcional)", e?.servidor, 'maxlength="80" autocomplete="off" placeholder="Ex.: SRV-LOJA ou 192.168.0.10"', "Nome ou IP do servidor da empresa. Serve para achar a empresa na busca.") + campo("observacao", "Observação (opcional)", e?.observacao, 'maxlength="400"'), "empresa", "Salvar");
}
function janelaComputador(c) {
  abrir(c ? "Nome e empresa" : "Adicionar pelo ID", (c ? oculto(c.id) : campo("id", "ID do computador", "", 'required inputmode="numeric"', "É o número grande que aparece no MixRemote Cliente.") + '<input type="hidden" name="novo" value="1">')
    + campo("apelido", "Nome para a equipe", c?.apelido, `maxlength="80" placeholder="${esc(c?.nome || "Ex.: Caixa 02")}"`)
    + `<label class="flex flex-col gap-xs text-label-lg">Empresa<select name="empresa" class="campo"><option value="">Sem empresa</option>${d.empresas.map((e) => `<option value="${e.id}" ${e.id === c?.empresa ? "selected" : ""}>${esc(e.nome)}</option>`).join("")}</select>
      <span class="text-body-sm text-on-surface-variant">${d.empresas.length ? "Sem empresa, o computador não aparece para os técnicos." : "Cadastre uma empresa antes, em Empresas."}</span></label>`, "computador", "Salvar");
}
function janelaJuntar(e) {
  const livres = d.computadores.filter((c) => !c.empresa);
  abrir("Adicionar computadores", texto(`Marque os que são de <strong>${esc(e.nome)}</strong>. Aqui aparecem só os que ainda não têm empresa.`)
    + `<input type="hidden" name="empresa" value="${e.id}">`
    + (livres.length ? `<div class="flex flex-col divide-y divide-outline-variant border border-outline-variant rounded max-h-64 overflow-y-auto">${livres.map((c) => `<label class="flex items-center gap-md px-md py-sm hover:bg-surface-container-low cursor-pointer"><input type="checkbox" name="pc" value="${esc(c.id)}" class="rounded border-outline-variant text-primary focus:ring-primary">${duas(esc(nomePc(c)), `ID ${esc(idBonito(c.id))}${c.usuario ? ` · ${esc(c.usuario)}` : ""}`)}</label>`).join("")}</div>`
      : texto("Nenhum computador livre agora. Instale o MixRemote Cliente ou informe o ID abaixo."))
    + campo("id", "Ou informe um ID", "", 'inputmode="numeric"', "É o número grande que aparece no MixRemote Cliente."), "juntar", "Adicionar");
}
const marca = (nome, valor, sim, titulo, ajuda = "") => `<label class="flex items-start gap-sm text-body-md"><input type="checkbox" name="${nome}" value="${valor}" ${sim ? "checked" : ""} class="mt-[3px] rounded border-outline-variant text-primary focus:ring-primary"><span class="flex flex-col min-w-0 break-words">${titulo}${ajuda ? `<span class="text-body-sm text-on-surface-variant">${ajuda}</span>` : ""}</span></label>`;
function janelaPerfil(p) {
  abrir(p ? "Editar perfil" : "Novo perfil", (p ? oculto(p.id) : "") + campo("nome", "Nome do perfil", p?.nome, 'required maxlength="40" autocomplete="off"')
    + `<fieldset class="flex flex-col gap-sm"><legend class="text-label-lg mb-sm">O que pode fazer</legend>${marca("conectar", 1, p?.conectar ?? true, "Conectar e enviar arquivos", "Sem isso, o técnico só consulta.")}${marca("editar", 1, p?.editar ?? true, "Cadastrar e editar empresas e computadores", "O que o técnico muda aparece aqui e para os outros técnicos. Excluir continua só neste painel.")}${marca("servicos", 1, p?.servicos, "Iniciar, parar e reiniciar serviços", "Parar o serviço errado pode derrubar o sistema do cliente. Todos veem a lista; só quem tem esta permissão muda.")}</fieldset>
    <fieldset class="flex flex-col gap-sm"><legend class="text-label-lg mb-sm">Empresas que vê</legend>${marca("todas", 1, p?.todas ?? true, "Todas as empresas", "Inclui as que forem cadastradas depois.")}
      ${d.empresas.length ? `<div class="flex flex-col gap-sm border border-outline-variant rounded p-md max-h-48 overflow-y-auto"><span class="text-body-sm text-on-surface-variant">Ou só estas:</span>${d.empresas.map((e) => marca("empresa", e.id, p?.empresas.includes(e.id), esc(e.nome))).join("")}</div>` : ""}</fieldset>`, "perfil", "Salvar");
}
function janelaTecnico(u) {
  abrir(u ? "Editar técnico" : "Novo técnico", (u ? oculto(u.id) : "") + campo("nome", "Nome", u?.nome, 'required maxlength="60" autocomplete="off"', "É o nome que o cliente vê durante o atendimento.")
    + campo("usuario", "Usuário", u?.usuario, 'required maxlength="60" autocomplete="off" autocapitalize="none"')
    + campo("senha", u ? "Nova senha (opcional)" : "Senha", "", `type="password" minlength="10" autocomplete="new-password" ${u ? "" : "required"}`, "Pelo menos 10 caracteres.")
    + (u?.adm ? "" : `<label class="flex flex-col gap-xs text-label-lg">Perfil de acesso<select name="perfil" required class="campo"><option value="">Escolha</option>${d.perfis.map((p) => `<option value="${p.id}" ${p.id === u?.perfil ? "selected" : ""}>${esc(p.nome)}</option>`).join("")}</select><span class="text-body-sm text-on-surface-variant">Os perfis são criados em Perfis.</span></label>`)
    + (u && u.id !== d.eu ? `<label class="flex items-center gap-sm text-body-md"><input type="checkbox" name="ativo" ${u.ativo ? "checked" : ""} class="rounded border-outline-variant text-primary focus:ring-primary">Pode entrar no MixRemote Técnico</label>` : '<input type="hidden" name="ativo" value="on">'), "usuario", "Salvar");
}

const achar = (lista, id) => lista.find((x) => String(x.id) === id);
const ACOES = {
  fechar: () => $("#janela").close(),
  voltar: () => { senhaDigitada = null; entrada(false); },
  "refazer-codigo": (id) => abrir("Refazer autenticador", oculto(id) + texto(`Use quando <strong>${esc(achar(d.usuarios, id).nome)}</strong> perder ou trocar o celular. As entradas abertas terminam, e o aplicativo é cadastrado de novo no próximo acesso.`), "usuario-codigo", "Refazer", 1),
  sair: async () => { await pedir("sair"); d = null; entrada(false); },
  filtrar: (id) => { filtro = id; desenhar(); },
  escolher: (id) => {
    escolhido = id; desenhar();
    if (innerWidth < 1280) $("#detalhe").scrollIntoView({ block: "nearest" }); // tela estreita: o detalhe fica abaixo da lista
  },
  parte: (id) => { parte = id; desenhar(); buscarServicos(); },
  "servico-iniciar": (n) => perguntarServico(n, "iniciar"), "servico-parar": (n) => perguntarServico(n, "parar"), "servico-reiniciar": (n) => perguntarServico(n, "reiniciar"),
  "tipo-historico": (id) => { tipoHistorico = id; historico = null; desenhar(); },
  "novo-perfil": () => janelaPerfil(), "editar-perfil": (id) => janelaPerfil(achar(d.perfis, id)),
  "apagar-perfil": (id) => abrir("Apagar perfil", oculto(id) + texto(`O perfil <strong>${esc(achar(d.perfis, id).nome)}</strong> deixa de existir. Só é possível apagar um perfil sem técnicos.`), "perfil-apagar", "Apagar perfil", 1),
  "nova-empresa": () => janelaEmpresa(), "editar-empresa": (id) => janelaEmpresa(achar(d.empresas, id)),
  juntar: (id) => janelaJuntar(achar(d.empresas, id)),
  "fechar-aba": (id) => {
    const onde = abas.indexOf(Number(id)), resto = abas.filter((x) => x !== Number(id));
    guardarAbas(resto);
    if (aba !== Number(id)) return desenhar();
    location.hash = resto.length ? `#empresas/${resto[Math.min(onde, resto.length - 1)]}` : "#empresas";
  },
  "novo-computador": () => janelaComputador(), "editar-computador": (id) => janelaComputador(achar(d.computadores, id)),
  "novo-tecnico": () => janelaTecnico(), "editar-tecnico": (id) => janelaTecnico(achar(d.usuarios, id)),
  "apagar-empresa": (id) => abrir("Apagar empresa", oculto(id) + texto(`<strong>${esc(achar(d.empresas, id).nome)}</strong> sai do menu dos técnicos. Os computadores dela não são apagados: ficam sem empresa.`), "empresa-apagar", "Apagar empresa", 1),
  "mudar-id": (id) => {
    const c = achar(d.computadores, id);
    abrir("Mudar o ID", oculto(id) + texto(`O ID atual de <strong>${esc(nomePc(c))}</strong> é <strong>${esc(idBonito(id))}</strong>. ${c.visto ? "O número muda também na tela do MixRemote Cliente. O nome, a empresa e o histórico continuam." : "Este computador ainda não apareceu: só o cadastro muda."}`)
      + campo("novo", "ID novo", "", 'required inputmode="numeric" autocomplete="off" maxlength="14"', "De 6 a 10 números, sem começar com zero.")
      + (c.visto ? texto("O computador precisa estar ligado e sem técnico conectado. Os técnicos digitam a senha de novo na próxima conexão.") : ""), "computador-id", "Mudar o ID");
  },
  "apagar-computador": (id) => abrir("Excluir computador", oculto(id) + texto(`<strong>${esc(nomePc(achar(d.computadores, id)))}</strong> sai do painel e da lista dos técnicos, e o histórico dele é apagado. Ninguém mais consegue conectar nele. O MixRemote Cliente continua instalado no computador.`)
    + marca("bloquear", 1, true, "Não deixar voltar sozinho", "Desmarcado, ele aparece de novo sem empresa enquanto o MixRemote Cliente estiver instalado. Para trazer de volta depois, use Adicionar pelo ID."), "computador-apagar", "Excluir", 1),
  "cortar-tecnico": (id) => abrir("Cortar acesso", oculto(id) + texto(`Use se o computador de <strong>${esc(achar(d.usuarios, id).nome)}</strong> for roubado ou invadido. As conexões abertas caem em poucos segundos e nenhuma nova é aceita. Para devolver o acesso, troque a senha em Editar e marque "Pode entrar no MixRemote Técnico".`), "usuario-cortar", "Cortar acesso", 1),
  "apagar-tecnico": (id) => abrir("Apagar técnico", oculto(id) + texto(`<strong>${esc(achar(d.usuarios, id).nome)}</strong> perde o acesso às empresas na hora. O histórico de atendimentos continua.`), "usuario-apagar", "Apagar técnico", 1),
  encerrar: (id) => abrir("Encerrar sessão", oculto(id) + texto(`O técnico é desconectado de <strong>${esc(nomePc(achar(d.computadores, id)))}</strong> em até 5 segundos.`), "encerrar", "Encerrar sessão", 1),
};
function avisarErro(e) { if (e) avisar(e.message); }

document.addEventListener("click", (ev) => {
  const b = ev.target.closest("[data-acao]");
  if (!b) return;
  const r = ACOES[b.dataset.acao]?.(b.dataset.id);
  r?.catch?.(avisarErro);
});
document.addEventListener("input", (ev) => {
  if (ev.target.id === "busca") { busca = ev.target.value; desenhar(); }
  if (ev.target.id === "busca-servico") { buscaServico = ev.target.value; desenhar(); }
});
document.addEventListener("submit", async (ev) => {
  ev.preventDefault();
  const f = ev.target, envio = f.dataset.envio, v = Object.fromEntries(new FormData(f));
  const botao = $("button:not([type=button])", f), erro = $("[data-erro]", f);
  if (envio.startsWith("computador") || ["encerrar", "servico"].includes(envio)) v.id = v.id.replace(/\s/g, ""); else if (v.id && envio !== "juntar") v.id = Number(v.id);
  if (envio === "computador-apagar") v.bloquear = "bloquear" in v;
  if (envio === "computador") { v.empresa = v.empresa ? Number(v.empresa) : null; v.novo = v.novo === "1"; }
  if (envio === "usuario") { v.ativo = v.ativo === "on"; v.perfil = v.perfil ? Number(v.perfil) : null; }
  if (envio === "perfil") {
    for (const k of ["conectar", "editar", "servicos", "todas"]) v[k] = k in v;
    v.empresas = new FormData(f).getAll("empresa").map(Number);
  }
  botao.disabled = true; erro.hidden = true;
  try {
    if (envio === "juntar") {
      const ids = new FormData(f).getAll("pc"), empresa = Number(v.empresa), id = v.id.replace(/\s/g, "");
      if (!ids.length && !id) throw new Error("Marque um computador ou informe um ID.");
      d = await pedir("tudo"); // um computador pode ter aparecido com a janela aberta
      for (const pc of ids) await pedir("computador", { id: pc, apelido: achar(d.computadores, pc)?.apelido ?? "", empresa });
      if (id) { const c = achar(d.computadores, id); await pedir("computador", { id, apelido: c?.apelido ?? "", empresa, novo: !c }); }
    } else if (["entrar", "criar", "codigo"].includes(envio)) {
      if (envio !== "codigo") senhaDigitada = { usuario: v.usuario, senha: v.senha };
      const r = await pedir(envio === "criar" ? "criar" : "entrar", envio === "codigo" ? { ...senhaDigitada, codigo: v.codigo } : v);
      if (r.falta) return telaCodigo(r);
      senhaDigitada = null;
      return await comecar();
    } else await pedir(envio, v);
    $("#janela").close();
    await atualizar(true);
    if (envio === "servico") buscarServicos();
    avisar({ encerrar: "Pedido enviado ao computador.", "computador-id": "Pedido enviado.", "computador-apagar": "Computador excluído.", servico: "Pedido enviado ao computador." }[envio] ?? "Salvo.");
  } catch (e) {
    if (e) { erro.textContent = e.message; erro.hidden = false; }
  } finally { botao.disabled = false; }
});
addEventListener("hashchange", () => {
  lerEndereco();
  historico = null; filtro = "todos"; busca = "";
  if ($("#busca")) $("#busca").value = "";
  if (d) { desenhar(); scrollTo(0, 0); }
});

let antes = "";
async function atualizar(forcar) {
  const novo = await pedir("tudo");
  // O computador escolhido acabou de mudar de ID: continua escolhido.
  const mudou = d?.computadores.find((c) => c.id === escolhido)?.troca?.novo;
  if (mudou && !achar(novo.computadores, escolhido) && achar(novo.computadores, mudou)) escolhido = mudou;
  d = novo;
  // Redesenha só quando algo mudou ou quando os horários precisam andar.
  const agora = JSON.stringify({ ...novo, agora: Math.floor(novo.agora / 60) });
  if (forcar || agora !== antes) { antes = agora; if ($("#miolo")) desenhar(); }
}
async function comecar() {
  d = await pedir("tudo");
  lerEndereco();
  moldura(); desenhar();
}
setInterval(() => { if (d && !document.hidden && !$("#janela").open) atualizar().catch(() => {}); }, 5000);

pedir("estado").then((e) => (e.nome ? comecar() : entrada(e.primeira)), (e) => entrada(false, e?.message));
