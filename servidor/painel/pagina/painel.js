// Página do painel administrativo do MixRemote.
const $ = (s, em = document) => em.querySelector(s);
const esc = (t) => String(t ?? "").replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
const ic = (nome) => `<svg class="i" aria-hidden="true"><use href="/arquivos/icones.svg#${nome}"/></svg>`;
const plural = (n, um, varios) => `${n} ${n === 1 ? um : varios}`;
const iniciais = (nome) => (nome || "?").trim().split(/\s+/).filter((_, i, l) => i === 0 || i === l.length - 1).map((p) => p[0]).join("").toUpperCase();
const idBonito = (id) => (/^\d+$/.test(id) ? id.replace(/\B(?=(\d{3})+$)/g, " ") : id);
const nomePc = (c) => c.apelido || c.nome || idBonito(c.id);

let d = null; // dados do servidor
let pagina = "geral", aba = null; // aba: empresa aberta em #empresas/12
let busca = "", filtro = "todos", escolhido = null, historico = null;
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
const campo = (nome, titulo, valor = "", extra = "", ajuda = "") => `
  <label class="flex flex-col gap-xs text-label-lg">${titulo}
    <input name="${nome}" value="${esc(valor)}" class="campo" ${extra}>
    ${ajuda ? `<span class="text-body-sm text-on-surface-variant">${ajuda}</span>` : ""}
  </label>`;

// ------------------------------------------------------------ estrutura
const MENU = [["geral", "Visão geral", ic("dashboard")], ["empresas", "Empresas", ic("domain")], ["tecnicos", "Técnicos", ic("support_agent")], ["historico", "Histórico", ic("history")]];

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
  trocar($("#miolo"), ({ geral, empresas, tecnicos, historico: telaHistorico })[pagina]());
}
/** Só mexe na página quando o conteúdo muda, e mantém o foco e a rolagem de quem está usando. */
function trocar(alvo, html) {
  if (alvo.html === html) return;
  const el = document.activeElement, { acao, id } = el.dataset;
  const mesmo = !alvo.contains(el) ? "" : el.id ? `[id="${el.id}"]` : acao ? `[data-acao="${acao}"]${id ? `[data-id="${id}"]` : ""}` : `[href="${el.getAttribute("href")}"]`;
  const posicao = mesmo ? [...alvo.querySelectorAll(mesmo)].indexOf(el) : 0;
  const rolagem = alvo.onde === location.hash ? [...alvo.querySelectorAll(".overflow-x-auto")].map((x) => x.scrollLeft) : null;
  alvo.innerHTML = alvo.html = html;
  alvo.onde = location.hash;
  const aberta = $("nav [aria-current]", alvo)?.parentElement;
  if (rolagem) alvo.querySelectorAll(".overflow-x-auto").forEach((x, i) => (x.scrollLeft = rolagem[i] ?? 0));
  else if (aberta) aberta.parentElement.scrollLeft = aberta.offsetLeft - aberta.parentElement.offsetLeft - 48;
  if (mesmo) {
    const iguais = alvo.querySelectorAll(mesmo);
    (iguais[posicao] ?? iguais[0] ?? $("nav [aria-current]", alvo))?.focus({ preventScroll: true });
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
const selo = (c) => (c.tecnico !== null ? '<span class="selo selo-az">Em sessão</span>' : c.ligado ? '<span class="selo selo-ok">Online</span>' : c.visto ? '<span class="selo selo-no">Offline</span>' : '<span class="selo selo-at">Aguardando</span>');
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
    .filter((c) => casa(nomePc(c), c.nome, c.id, idBonito(c.id), c.ip, c.usuario, c.tecnico ?? "", empresaDe(c)?.nome ?? ""));
  if (!lista.some((c) => c.id === escolhido)) escolhido = lista[0]?.id ?? null;
  return `
  <div class="grid grid-cols-1 xl:grid-cols-12 gap-xl items-start">
    <section class="xl:col-span-8 flex flex-col gap-md min-w-0">
      <div class="flex flex-wrap items-center gap-sm">${FILTROS.map(([k, nome, f]) => `<button type="button" id="f-${k}" data-acao="filtrar" data-id="${k}" aria-pressed="${filtro === k}" class="bt-p ${filtro === k ? "bg-primary text-on-primary" : "bg-surface-container-lowest border border-outline-variant text-on-surface-variant hover:text-on-surface"}">${nome} (${todos.filter(f).length})</button>`).join("")}
        <span class="ml-auto text-body-sm text-on-surface-variant">Clique em uma linha para ver mais</span></div>
      ${lista.length ? tabela(["Dispositivo", aba ? "IP" : "Empresa / IP", "Status", "Último sinal", "Ação"], lista.map((c) => `
        <tr data-acao="escolher" data-id="${esc(c.id)}" class="cursor-pointer hover:bg-surface-container-low ${c.id === escolhido ? "bg-surface-container-low" : ""}">
          <td class="px-md py-md"><button type="button" id="c-${esc(c.id)}" data-acao="escolher" data-id="${esc(c.id)}" ${c.id === escolhido ? 'aria-current="true"' : ""} class="text-left">${duas(esc(nomePc(c)), `ID ${esc(idBonito(c.id))}`, "text-body-sm text-on-surface-variant tabular-nums")}</button></td>
          <td class="px-md py-md"><div class="flex flex-col">${aba ? "" : empresaDe(c) ? `<a href="#empresas/${c.empresa}" class="text-body-sm text-primary hover:underline">${esc(empresaDe(c).nome)}</a>` : `<span class="text-body-sm text-warning">Escolha a empresa</span>`}<span class="font-mono text-mono-md text-on-surface-variant">${esc(c.ip || "—")}</span></div></td>
          <td class="px-md py-md">${selo(c)}</td>
          <td class="px-md py-md font-mono text-mono-md whitespace-nowrap">${quando(c.visto)}</td>
          <td class="px-md py-md text-right"><button type="button" id="e-${esc(c.id)}" data-acao="editar-computador" data-id="${esc(c.id)}" class="bt-p ${c.empresa ? "border border-outline-variant hover:bg-surface-container-low" : "bg-primary text-on-primary hover:bg-primary-container"}">${c.empresa ? "Editar" : "Organizar"}</button></td>
        </tr>`)) : vazio("Nenhum computador encontrado com essa busca ou filtro.")}
    </section>
    ${inspetor(todos.find((c) => c.id === escolhido))}
  </div>`;
}
function inspetor(c) {
  if (!c) return "";
  const caixa = (nome, valor, larga) => `<div class="${larga ? "col-span-2" : ""} bg-surface-container-low rounded p-md flex flex-col gap-xs min-w-0"><dt class="rotulo">${nome}</dt><dd class="${larga ? "text-body-md" : "font-mono text-mono-md"} break-words">${esc(valor || "—")}</dd></div>`;
  return `<aside id="detalhe" aria-label="Computador escolhido" class="xl:col-span-4 xl:sticky xl:top-20 scroll-mt-20 cartao p-xl flex flex-col gap-lg min-w-0">
    <header class="flex items-start justify-between gap-md pb-md border-b border-outline-variant"><div class="flex flex-col gap-xs min-w-0">
      <span class="rotulo !text-primary">Dispositivo</span><h2 class="font-headline text-headline-md break-words">${esc(nomePc(c))}</h2><span class="text-body-sm text-on-surface-variant">${esc(c.sistema.replace(/^[^/]* \/ /, "") || "Ainda não enviou os dados")}</span></div><span class="text-primary flex">${ic("dns")}</span></header>
    <dl class="grid grid-cols-2 gap-md">${caixa("Endereço IP", c.ip)}${caixa("Último sinal", quando(c.visto))}${caixa("Empresa", empresaDe(c)?.nome ?? "Sem empresa", 1)}
      ${caixa("Nome no Windows", [c.nome, c.usuario].filter(Boolean).join(" · "), 1)}${caixa("Memória", c.memoria)}${caixa("Programa", c.versao)}
      ${c.tecnico !== null ? caixa("Técnico conectado", c.tecnico || "Sem identificação", 1) : ""}</dl>
    <footer class="flex flex-col gap-sm pt-md border-t border-outline-variant">
      <button type="button" data-acao="editar-computador" data-id="${esc(c.id)}" class="bt-1">${ic("edit")}Nome e empresa</button>
      ${c.tecnico !== null ? `<button type="button" data-acao="encerrar" data-id="${esc(c.id)}" class="bt-x">Encerrar sessão ativa</button>` : ""}
      <button type="button" data-acao="apagar-computador" data-id="${esc(c.id)}" class="bt-2">Remover do painel</button>
    </footer></aside>`;
}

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
function empresas() {
  const e = d.empresas.find((x) => x.id === aba);
  if (e) {
    const botao = `<button type="button" data-acao="juntar" data-id="${e.id}" class="bt-1">${ic("add_circle")}Adicionar computadores</button>`;
    return linhaDeAbas() + topo(esc(e.nome), [contagem(pcsDe(e)), esc(e.observacao)].filter(Boolean).join(" · "), `
      <button type="button" data-acao="editar-empresa" data-id="${e.id}" class="bt-2">${ic("edit")}Editar empresa</button>${botao}`) + listaPcs(pcsDe(e), ["Esta empresa ainda não tem computadores."]);
  }
  const lista = d.empresas.filter((x) => casa(x.nome, x.observacao));
  const botao = `<button type="button" data-acao="nova-empresa" class="bt-1">${ic("add_circle")}Nova empresa</button>`;
  return (d.empresas.length ? linhaDeAbas() : "") + topo("Empresas", "Abra uma empresa para ver os computadores dela. A mesma lista aparece no MixRemote Técnico.", d.empresas.length ? botao : "") + (lista.length ? `
    <section class="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-3 gap-lg">${lista.map((x) => `
      <article class="cartao p-lg flex flex-col gap-md">
        <a href="#empresas/${x.id}" class="flex items-center gap-md group"><span class="text-primary flex">${ic("domain")}</span>
          <span class="flex-1 min-w-0 flex flex-col"><span class="text-title-md truncate group-hover:text-primary">${esc(x.nome)}</span><span class="text-body-sm text-on-surface-variant">${contagem(pcsDe(x))}</span></span>
          <span class="text-on-surface-variant flex">${ic("chevron_right")}</span></a>
        ${x.observacao ? `<p class="text-body-sm text-on-surface-variant break-words">${esc(x.observacao)}</p>` : ""}
        <footer class="mt-auto flex justify-end gap-sm"><button type="button" id="ee-${x.id}" data-acao="editar-empresa" data-id="${x.id}" class="bt-p border border-outline-variant hover:bg-surface-container-low">Editar</button>
          <button type="button" data-acao="apagar-empresa" data-id="${x.id}" class="bt-p text-error hover:bg-error-container">Apagar</button></footer>
      </article>`).join("")}</section>` : d.empresas.length ? vazio("Nenhuma empresa encontrada com essa busca.") : vazio("Cadastre a primeira empresa. Depois, abra a empresa e adicione os computadores.", botao));
}
function tecnicos() {
  const lista = d.usuarios.filter((u) => casa(u.nome, u.usuario));
  return topo("Técnicos", "Quem está aqui entra no MixRemote Técnico e vê as empresas.", `<button type="button" data-acao="novo-tecnico" class="bt-1">${ic("add_circle")}Novo técnico</button>`) + tabela(["Nome", "Acesso", "Última atividade", "Ação"], lista.map((u) => `
    <tr><td class="px-md py-md">${duas(esc(u.nome), esc(u.usuario))}</td><td class="px-md py-md">${u.adm ? '<span class="selo selo-az">Administrador</span>' : u.ativo ? '<span class="selo selo-ok">Técnico</span>' : '<span class="selo selo-no">Desativado</span>'}</td><td class="px-md py-md font-mono text-mono-md">${quando(u.visto)}</td>
      <td class="px-md py-md text-right whitespace-nowrap"><button type="button" id="et-${u.id}" data-acao="editar-tecnico" data-id="${u.id}" class="bt-p border border-outline-variant hover:bg-surface-container-low">Editar</button>
      ${u.id === d.eu ? "" : `<button type="button" data-acao="apagar-tecnico" data-id="${u.id}" class="bt-p text-error hover:bg-error-container">Apagar</button>`}</td></tr>`));
}
const TIPOS = ["Tela", "Arquivos", "Túnel", "Câmera", "Terminal"];
function telaHistorico() {
  if (!historico) { pedir("historico").then((h) => { historico = h; desenhar(); }, avisarErro); return topo("Histórico", "Carregando..."); }
  const lista = historico.filter((h) => casa(h.nome, h.empresa ?? "", h.tecnico));
  return topo("Histórico", "As 500 conexões mais recentes. A tela do cliente não é gravada.") + (lista.length ? tabela(["Início", "Técnico", "Computador", "Tipo", "Duração"], lista.map((h) => `
    <tr><td class="px-md py-md font-mono text-mono-md whitespace-nowrap">${hora(h.inicio)}</td><td class="px-md py-md text-title-sm">${esc(h.tecnico || "Sem identificação")}</td>
    <td class="px-md py-md">${duas(esc(h.nome), esc(h.empresa ?? "Sem empresa"))}</td><td class="px-md py-md text-body-md">${TIPOS[h.tipo] ?? "Outro"}</td>
    <td class="px-md py-md text-body-md">${h.fim ? duracao(h.fim - h.inicio) : '<span class="selo selo-az">Em andamento</span>'}</td></tr>`)) : vazio(historico.length ? "Nenhuma conexão encontrada com essa busca." : "Nenhuma conexão registrada ainda."));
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
  abrir(e ? "Editar empresa" : "Nova empresa", (e ? oculto(e.id) : "") + campo("nome", "Nome da empresa", e?.nome, 'required maxlength="80"') + campo("observacao", "Observação (opcional)", e?.observacao, 'maxlength="400"'), "empresa", "Salvar");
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
function janelaTecnico(u) {
  abrir(u ? "Editar técnico" : "Novo técnico", (u ? oculto(u.id) : "") + campo("nome", "Nome", u?.nome, 'required maxlength="60" autocomplete="off"', "É o nome que o cliente vê durante o atendimento.")
    + campo("usuario", "Usuário", u?.usuario, 'required maxlength="60" autocomplete="off" autocapitalize="none"')
    + campo("senha", u ? "Nova senha (opcional)" : "Senha", "", `type="password" minlength="10" autocomplete="new-password" ${u ? "" : "required"}`, "Pelo menos 10 caracteres.")
    + (u && u.id !== d.eu ? `<label class="flex items-center gap-sm text-body-md"><input type="checkbox" name="ativo" ${u.ativo ? "checked" : ""} class="rounded border-outline-variant text-primary focus:ring-primary">Pode entrar no MixRemote Técnico</label>` : '<input type="hidden" name="ativo" value="on">'), "usuario", "Salvar");
}

const achar = (lista, id) => lista.find((x) => String(x.id) === id);
const ACOES = {
  fechar: () => $("#janela").close(),
  sair: async () => { await pedir("sair"); d = null; entrada(false); },
  filtrar: (id) => { filtro = id; desenhar(); },
  escolher: (id) => {
    escolhido = id; desenhar();
    if (innerWidth < 1280) $("#detalhe").scrollIntoView({ block: "nearest" }); // tela estreita: o detalhe fica abaixo da lista
  },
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
  "apagar-computador": (id) => abrir("Remover do painel", oculto(id) + texto(`O histórico de <strong>${esc(nomePc(achar(d.computadores, id)))}</strong> também é apagado. Se o MixRemote Cliente continuar instalado, o computador volta a aparecer sem empresa.`), "computador-apagar", "Remover", 1),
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
document.addEventListener("input", (ev) => { if (ev.target.id === "busca") { busca = ev.target.value; desenhar(); } });
document.addEventListener("submit", async (ev) => {
  ev.preventDefault();
  const f = ev.target, envio = f.dataset.envio, v = Object.fromEntries(new FormData(f));
  const botao = $("button:not([type=button])", f), erro = $("[data-erro]", f);
  if (envio.startsWith("computador") || envio === "encerrar") v.id = v.id.replace(/\s/g, ""); else if (v.id && envio !== "juntar") v.id = Number(v.id);
  if (envio === "computador") { v.empresa = v.empresa ? Number(v.empresa) : null; v.novo = v.novo === "1"; }
  if (envio === "usuario") v.ativo = v.ativo === "on";
  botao.disabled = true; erro.hidden = true;
  try {
    if (envio === "juntar") {
      const ids = new FormData(f).getAll("pc"), empresa = Number(v.empresa), id = v.id.replace(/\s/g, "");
      if (!ids.length && !id) throw new Error("Marque um computador ou informe um ID.");
      d = await pedir("tudo"); // um computador pode ter aparecido com a janela aberta
      for (const pc of ids) await pedir("computador", { id: pc, apelido: achar(d.computadores, pc)?.apelido ?? "", empresa });
      if (id) { const c = achar(d.computadores, id); await pedir("computador", { id, apelido: c?.apelido ?? "", empresa, novo: !c }); }
    } else await pedir(envio, v);
    if (envio === "entrar" || envio === "criar") return await comecar();
    $("#janela").close();
    await atualizar(true);
    avisar({ encerrar: "Pedido enviado ao computador." }[envio] ?? "Salvo.");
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
