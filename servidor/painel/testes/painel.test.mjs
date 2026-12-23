// Uso: node --test testes/painel.test.mjs  (depois de cargo build). Dados fictícios.
import { test, before, after } from "node:test";
import assert from "node:assert/strict";
import http from "node:http";
import { connect } from "node:net";
import { randomUUID } from "node:crypto";
import { codigoDe, fechar, nacl } from "./cofre.mjs";
import { spawn, spawnSync } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { networkInterfaces, tmpdir } from "node:os";
import { join } from "node:path";

const PORTA = 21914, pasta = mkdtempSync(join(tmpdir(), "painel-"));
const exe = process.env.PAINEL ?? `target/debug/mixremote-painel${process.platform === "win32" ? ".exe" : ""}`;
let programa, cookie = "";
function pedir(metodo, caminho, corpo, cab = {}, porta = PORTA) {
  return new Promise((ok, falha) => {
    const r = http.request({ host: "127.0.0.1", port: porta, method: metodo, path: caminho, headers: { host: `localhost:${PORTA}`, ...cab } }, (x) => {
      let t = ""; x.on("data", (p) => (t += p)); x.on("end", () => { let j; try { j = JSON.parse(t); } catch {} ok({ s: x.statusCode, t, j, h: x.headers }); });
    });
    r.on("error", falha); r.end(corpo === undefined ? undefined : typeof corpo === "string" ? corpo : JSON.stringify(corpo));
  });
}
const adm = (acao, v, cab = {}) => pedir("POST", `/adm/${acao}`, v, { "x-mixremote": "1", cookie, ...cab });
const api = (acao, v) => pedir("POST", `/api/${acao}`, v);
const chave = nacl.sign.keyPair(), publica = Buffer.from(chave.publicKey).toString("base64");
/** Como o programa faz: tudo cifrado para a chave do servidor. */
async function tecnico(acao, corpo = {}, token = "") {
  const x = fechar(publica, { acao, corpo, token }), r = x.abrir((await pedir("POST", "/tec/pedido", x.corpo)).t);
  return { s: r.s, j: r.v };
}
const aparelhos = {}; // por usuário, como o programa guarda
/** Entra como o programa: se faltar o código, lê o segredo e manda de novo. */
async function entrarTec(corpo) {
  const completo = { aparelho: aparelhos[corpo.usuario] ?? "", ...corpo };
  let r = await tecnico("entrar", completo);
  if (r.j.falta === "cadastro") r = await tecnico("entrar", { ...completo, codigo: codigoDe(r.j.segredo) });
  if (r.j.aparelho) aparelhos[corpo.usuario] = r.j.aparelho;
  return r;
}
/** Administrador, com os dois cookies. */
async function entrarAdm(acao, corpo) {
  cookie = "";
  let r = await adm(acao, corpo);
  if (r.j.falta === "cadastro") r = await adm("entrar", { ...corpo, codigo: codigoDe(r.j.segredo) });
  if (r.h["set-cookie"]) cookie = r.h["set-cookie"].map((x) => x.split(";")[0]).join("; ");
  return r;
}
/** O mesmo pedido gravado na rede, com a chave do programa escrita de outro jeito: a conta X25519 ignora o bit mais alto. */
const outroJeito = (x) => { const b = Buffer.from(x.corpo, "base64"); b[31] ^= 128; return b.toString("base64"); };
const tec = (token) => tecnico("lista", {}, token);
const perfil = async (nome) => (await adm("tudo")).j.perfis.find((p) => p.nome === nome).id;
const PC = { id: "123456789", uuid: "dXVpZC0x" };
const SENHA = randomUUID(); // sorteada a cada teste

async function ligar() {
  writeFileSync(join(pasta, "id_ed25519"), Buffer.from(chave.secretKey).toString("base64"));
  programa = spawn(exe, [join(pasta, "p.db"), String(PORTA)], { stdio: "inherit" });
  for (let i = 0; i < 50; i++) { try { await pedir("GET", "/"); return; } catch { await new Promise((r) => setTimeout(r, 100)); } }
  throw new Error("o painel não abriu");
}
async function desligar() { const fim = new Promise((r) => programa.on("exit", r)); programa.kill(); await fim; }
before(ligar);
after(async () => { await desligar(); rmSync(pasta, { recursive: true, force: true }); });

test("primeiro acesso cria um administrador só", async () => {
  assert.equal((await adm("estado")).j.primeira, true);
  assert.equal((await adm("tudo")).s, 401);
  assert.equal((await adm("criar", { nome: "Ana", usuario: "ana", senha: "curta" })).s, 400);
  const r = await entrarAdm("criar", { nome: "Ana Teste", usuario: "ana", senha: SENHA });
  assert.equal(r.s, 200);
  assert.match(r.h["set-cookie"][0], /HttpOnly; SameSite=Strict/);
  assert.equal((await adm("criar", { nome: "B", usuario: "b", senha: SENHA })).s, 400);
  assert.equal((await adm("tudo")).j.usuarios.length, 1);
});

test("a administração recusa outro site e outro endereço", async () => {
  assert.equal((await adm("tudo", undefined, { host: "outro.exemplo" })).s, 403);
  assert.equal((await pedir("GET", "/", undefined, { host: "10.0.0.5:21114" })).s, 403);
  assert.equal((await pedir("POST", "/adm/tudo", undefined, { cookie })).s, 403);
  assert.equal((await adm("tudo", undefined, { cookie: "mix=errado" })).s, 401);
});

test("o Cliente aparece sozinho e ninguém assume o lugar dele", async () => {
  assert.equal((await api("heartbeat", { ...PC, conns: [] })).j.sysinfo, true);
  assert.equal((await api("sysinfo", { ...PC, hostname: "CAIXA-02", os: "Windows / Windows 11 Pro", username: "loja" })).t, "SYSINFO_UPDATED");
  assert.deepEqual((await api("heartbeat", PC)).j, {});
  await api("sysinfo", { id: PC.id, uuid: "b3V0cm8=", hostname: "INVASOR" });
  const c = (await adm("tudo")).j.computadores[0];
  assert.equal(c.nome, "CAIXA-02"); assert.equal(c.ligado, true); assert.equal(c.empresa, null);
  assert.equal((await api("sysinfo", { id: "<b>", uuid: "x" })).s, 400);
  assert.equal((await api("heartbeat", "x".repeat(70_000))).s, 413);
});

test("a empresa cadastrada chega ao técnico, e só com senha", async () => {
  assert.equal((await adm("empresa", { nome: "Padaria Exemplo" })).s, 200);
  assert.equal((await adm("empresa", { nome: "padaria exemplo" })).s, 400);
  const empresa = (await adm("tudo")).j.empresas[0].id;
  assert.equal((await adm("usuario", { nome: "Lucas Teste", usuario: "lucas", senha: SENHA, perfil: await perfil("Técnico") })).s, 200);
  assert.equal((await tec("nada")).s, 401);
  assert.equal((await tecnico("entrar", { usuario: "lucas", senha: "errada" })).s, 401);
  const e = await entrarTec({ usuario: "lucas", senha: SENHA, programa: "987654321" });
  assert.equal(e.j.nome, "Lucas Teste");
  globalThis.token = e.j.token;
  assert.equal((await tec(token)).j.computadores.length, 0, "sem empresa não aparece");
  await adm("computador", { id: PC.id, apelido: "Caixa 02", empresa });
  const l = (await tec(token)).j;
  assert.equal(l.empresas[0].nome, "Padaria Exemplo"); assert.equal(l.computadores[0].apelido, "Caixa 02");
  assert.equal((await adm("tudo", undefined, { cookie: `mix=${token}` })).s, 401, "técnico não administra");
  assert.equal((await adm("entrar", { usuario: "lucas", senha: SENHA, perfil: await perfil("Técnico") })).s, 401);
});

test("a conexão mostra o técnico e pode ser encerrada", async () => {
  const conn = { ...PC, conn_id: 7 };
  assert.equal((await api("audit/conn", { ...conn, action: "new" })).t, "");
  assert.equal((await api("audit/conn", { ...conn, peer: ["987654321", "PC-DO-LUCAS"], type: 0 })).t, "");
  assert.equal((await adm("tudo")).j.computadores[0].tecnico, "Lucas Teste");
  assert.equal((await adm("encerrar", { id: PC.id })).s, 200);
  assert.deepEqual((await api("heartbeat", { ...PC, conns: [7] })).j, { disconnect: [7] });
  assert.deepEqual((await api("heartbeat", { ...PC, conns: [7] })).j, {});
  await api("audit/conn", { ...conn, action: "close" });
  assert.equal((await adm("tudo")).j.computadores[0].tecnico, null);
  const h = (await adm("historico")).j;
  assert.equal(h.length, 1); assert.ok(h[0].fim);
});

test("acesso desativado cai na hora e muitas tentativas bloqueiam", async () => {
  const u = (await adm("tudo")).j.usuarios.find((x) => x.usuario === "lucas");
  await adm("usuario", { id: u.id, nome: u.nome, usuario: u.usuario, perfil: u.perfil, ativo: false });
  assert.equal((await tec(token)).s, 401);
  const eu = (await adm("tudo")).j.eu;
  assert.equal((await adm("usuario-apagar", { id: eu })).s, 400);
  let s;
  for (let i = 0; i < 6; i++) s = (await tecnico("entrar", { usuario: "ana", senha: "x" })).s;
  assert.equal(s, 429);
});

test("apagar a empresa não apaga o computador", async () => {
  await adm("empresa-apagar", { id: (await adm("tudo")).j.empresas[0].id });
  const t = (await adm("tudo")).j;
  assert.equal(t.empresas.length, 0); assert.equal(t.computadores[0].empresa, null);
});

test("guarda uma cópia do cadastro por dia", () => {
  assert.match(readdirSync(join(pasta, "copias")).join(), /^painel-\d{4}-\d\d-\d\d\.db$/);
});

test("cópias com data errada não tiram a de hoje, e outros arquivos ficam", async () => {
  const outra = join(pasta, "outra"), copias = join(outra, "copias");
  mkdirSync(copias, { recursive: true });
  for (let dia = 10; dia < 24; dia++) writeFileSync(join(copias, `painel-2999-01-${dia}.db`), "");
  writeFileSync(join(copias, "painel-guardar.db"), "");
  const p = spawn(exe, [join(outra, "p.db"), String(PORTA + 1)], { stdio: "inherit" });
  const deHoje = () => readdirSync(copias).filter((n) => /^painel-2\d{3}-/.test(n) && !n.includes("2999"));
  for (let i = 0; i < 50 && readdirSync(copias).includes("painel-2999-01-10.db"); i++) await new Promise((r) => setTimeout(r, 100));
  const fim = new Promise((r) => p.on("exit", r)); p.kill(); await fim;
  assert.equal(deHoje().length, 1);
  assert.equal(readdirSync(copias).length, 15, "14 cópias e o arquivo que não é nosso");
  assert.ok(readdirSync(copias).includes("painel-guardar.db"));
});

test("salvar algo que outra janela apagou avisa, em vez de dizer que salvou", async () => {
  assert.match((await adm("empresa", { id: 999, nome: "Sumiu" })).j.erro, /não existe mais/);
  assert.match((await adm("computador", { id: "111222333", apelido: "Sumiu", empresa: null })).j.erro, /não está mais/);
  assert.match((await adm("usuario", { id: 999, nome: "Sumiu", usuario: "sumiu", perfil: await perfil("Técnico") })).j.erro, /não existe mais/);
});

test("a cópia do dia não leva as entradas abertas", async () => {
  const copias = join(pasta, "copias"), copia = join(pasta, "volta.db");
  const usar = async (arquivo, fazer) => {
    const p = spawn(exe, [arquivo, String(PORTA + 1)], { stdio: "inherit" }), fim = new Promise((r) => p.on("exit", r));
    try { for (let i = 0; i < 50; i++) { const r = await fazer().catch(() => null); if (r) return r; await new Promise((r) => setTimeout(r, 100)); } }
    finally { p.kill(); await fim; }
  };
  const [dia] = readdirSync(copias);
  rmSync(join(copias, dia));
  await usar(join(pasta, "p.db"), async () => readdirSync(copias).includes(dia));
  assert.deepEqual(readdirSync(copias), [dia]);
  copyFileSync(join(copias, dia), copia);
  assert.ok((await adm("estado")).j.nome, "no painel, a entrada continua valendo");
  const e = await usar(copia, () => pedir("POST", "/adm/estado", undefined, { "x-mixremote": "1", cookie, host: "localhost" }, PORTA + 1));
  assert.deepEqual(e.j, { primeira: false, nome: null });
});

test("conexões: 20 abertas; por dia, 50 sem empresa e 500 com empresa", async () => {
  const pc = { id: "222333444", uuid: "dXVpZC0y" }, peer = ["111", "PC-TESTE"];
  const abrir = (n) => api("audit/conn", { ...pc, conn_id: n, peer, type: 0 }), fechar = (n) => api("audit/conn", { ...pc, conn_id: n, action: "close" });
  const dele = async () => (await adm("historico")).j.filter((h) => h.computador === pc.id);
  await api("sysinfo", { ...pc, hostname: "CAIXA-09" });
  for (let n = 1; n <= 60; n++) { await abrir(n); await fechar(n); }
  assert.equal((await dele()).length, 50, "sem empresa o limite é menor");
  await adm("empresa", { nome: "Mercado Exemplo" });
  await adm("computador", { id: pc.id, apelido: "", empresa: (await adm("tudo")).j.empresas[0].id });
  for (let n = 1; n <= 25; n++) assert.equal((await abrir(n)).t, "");
  assert.equal((await dele()).length, 70);
  for (let n = 1; n <= 20; n++) await fechar(n);
  assert.ok((await dele()).every((h) => h.fim));
  const sessao = async () => (await adm("tudo")).j.computadores.find((c) => c.id === pc.id).tecnico;
  for (let n = 71; n <= 499; n++) { await abrir(n); await fechar(n); }
  await abrir(500); assert.equal(await sessao(), "PC-TESTE"); await fechar(500);
  await abrir(501); assert.equal(await sessao(), null, "a de número 501 não entra");
});

test("a senha esquecida do administrador pode ser trocada no computador do servidor", async () => {
  const r = spawnSync(exe, [join(pasta, "p.db"), "nova-senha"], { encoding: "utf8" });
  const senha = /Nova senha: (\w{14})/.exec(r.stdout)[1];
  assert.equal((await adm("tudo")).s, 401, "quem estava dentro sai");
  assert.equal((await adm("entrar", { usuario: "ana", senha: SENHA })).s, 401);
  assert.equal((await entrarAdm("entrar", { usuario: "ana", senha })).s, 200);
});

test("tentativas ao mesmo tempo não passam do limite", async () => {
  const r = await Promise.all(Array.from({ length: 60 }, () => adm("entrar", { usuario: "ana", senha: "x" })));
  assert.equal(r.filter((x) => x.s === 401).length, 5);
  assert.equal(r.filter((x) => x.s === 429).length, 55);
});

test("o perfil define as empresas e o que o técnico pode fazer", async () => {
  await adm("sair"); cookie = "";
  await desligar();
  await ligar(); // as tentativas do teste anterior ficam na memória
  const senha = /Nova senha: (\w{14})/.exec(spawnSync(exe, [join(pasta, "p.db"), "nova-senha"], { encoding: "utf8" }).stdout)[1];
  await entrarAdm("entrar", { usuario: "ana", senha });
  for (const nome of ["Loja A", "Loja B"]) await adm("empresa", { nome });
  const t = (await adm("tudo")).j, [a, b] = ["Loja A", "Loja B"].map((n) => t.empresas.find((e) => e.nome === n).id);
  for (const [id, empresa] of [["300000001", a], ["300000002", b]]) assert.equal((await adm("computador", { id, apelido: "PC " + id, empresa, novo: true })).s, 200);
  assert.equal((await adm("usuario", { nome: "Bia", usuario: "bia", senha: SENHA })).s, 400, "sem perfil não cria");
  assert.equal((await adm("perfil", { nome: "Só A", conectar: true })).s, 400, "sem empresa não cria");
  assert.equal((await adm("perfil", { nome: "Só A", conectar: true, empresas: [a] })).s, 200);
  const soA = await perfil("Só A");
  assert.equal((await adm("usuario", { nome: "Bia", usuario: "bia", senha: SENHA, perfil: soA })).s, 200);
  const token = (await entrarTec({ usuario: "bia", senha: SENHA })).j.token;
  const mudar = (v) => tecnico("computador", v, token);
  let l = (await tec(token)).j;
  assert.deepEqual(l.pode, { conectar: true, editar: false, servicos: false });
  assert.deepEqual(l.empresas.map((e) => e.nome), ["Loja A"]); assert.deepEqual(l.computadores.map((c) => c.id), ["300000001"]);
  assert.equal((await mudar({ id: "300000001", apelido: "X", empresa: a })).s, 403);
  await adm("perfil", { id: soA, nome: "Só A", conectar: false, editar: true, empresas: [a] });
  assert.deepEqual((await tec(token)).j.pode, { conectar: false, editar: true, servicos: false }, "a mudança vale na hora");
  assert.equal((await mudar({ id: "300000001", apelido: "Caixa 1", empresa: a })).s, 200);
  assert.equal((await mudar({ id: "300000001", apelido: "Caixa 1", empresa: b })).s, 400, "não manda para empresa que não vê");
  assert.equal((await mudar({ id: "300000002", apelido: "X", empresa: a })).s, 400, "não mexe no que não vê");
  assert.equal((await mudar({ id: "300000001", apelido: "X", empresa: null })).s, 400);
  assert.equal((await tec(token)).j.computadores[0].apelido, "Caixa 1");
  assert.equal((await adm("perfil-apagar", { id: soA })).s, 400, "em uso não apaga");
  await adm("empresa-apagar", { id: a });
  assert.equal((await tec(token)).j.empresas.length, 0);
});

test("o desempenho chega limpo ao painel", async () => {
  const pc = { id: "300000009", uuid: "dXVpZC05" };
  await api("sysinfo", { ...pc, hostname: "PC-09" });
  const dele = async () => (await adm("tudo")).j.computadores.find((c) => c.id === pc.id).desempenho;
  assert.equal(await dele(), null);
  await api("heartbeat", { ...pc, desempenho: { cpu: { modelo: "Processador\u0000 X", nucleos: 4, logicos: 8, uso: 900 }, memoria: { total: 8, usada: -1, pentes: Array(99).fill({ modelo: "P" }) }, discos: [{ modelo: "SSD Y", tipo: "SSD", tamanho: 10, volumes: [{ letra: "C", total: 10, livre: 4, x: 1 }] }], extra: "x" } });
  const p = await dele();
  assert.equal(p.cpu.modelo, "Processador X"); assert.equal(p.cpu.uso, 100); assert.equal(p.memoria.usada, null);
  assert.equal(p.memoria.pentes.length, 16); assert.deepEqual(p.discos[0].volumes, [{ letra: "C", total: 10, livre: 4 }]); assert.equal(p.extra, undefined);
  await api("heartbeat", { ...pc, desempenho: "x" });
  assert.ok(await dele(), "um aviso sem desempenho não apaga o último");
});

test("a senha antiga não abre nada depois da troca, nem com uma entrada em andamento", async () => {
  const dela = { nome: "Caio", usuario: "caio", perfil: await perfil("Técnico") };
  await adm("usuario", { ...dela, senha: SENHA });
  const id = (await adm("tudo")).j.usuarios.find((u) => u.usuario === "caio").id, abertos = [];
  let fim = false;
  const insistir = async () => { while (!fim) { const r = await tecnico("entrar", { usuario: "caio", senha: SENHA, aparelho: aparelhos.caio }); if (r.s !== 200) break; abertos.push(r.j.token); } };
  await entrarTec({ usuario: "caio", senha: SENHA });
  const lacos = [insistir(), insistir(), insistir()];
  for (let i = 0; i < 100 && !abertos.length; i++) await new Promise((r) => setTimeout(r, 100));
  assert.equal((await adm("usuario", { ...dela, id, senha: randomUUID() })).s, 200);
  setTimeout(() => (fim = true), 2000);
  await Promise.all(lacos);
  assert.ok(abertos.length);
  for (const t of abertos) assert.equal((await tec(t)).s, 401);
});

test("avisos de computadores sem empresa não escondem os atendimentos", async () => {
  const certo = { id: "300000002", uuid: "dXVpZC0z", conn_id: 1, peer: ["1", "ATENDIMENTO"], type: 0 };
  assert.equal((await api("audit/conn", certo)).t, "");
  await new Promise((r) => setTimeout(r, 1100)); // o histórico ordena por segundo
  for (let i = 0; i < 30; i++) {
    const pc = { id: `40000000${i}`, uuid: "eA==" };
    await api("sysinfo", { ...pc, hostname: "FALSO" });
    for (let n = 0; n < 20; n++) await api("audit/conn", { ...pc, conn_id: n, peer: ["1", "FALSO"], type: 0 });
  }
  const h = (await adm("historico")).j;
  assert.equal(h.filter((x) => x.tecnico === "FALSO").length, 100);
  assert.ok(h.some((x) => x.tecnico === "ATENDIMENTO"));
});

const daRede = Object.values(networkInterfaces()).flat().find((x) => x.family === "IPv4" && !x.internal)?.address;
test("um aparelho da rede não prende mais de 64 conexões", { skip: !daRede && "sem placa de rede" }, async () => {
  const presas = Array.from({ length: 80 }, () => connect(PORTA, daRede).on("error", () => {}));
  await new Promise((r) => setTimeout(r, 1500));
  assert.equal(presas.filter((s) => !s.closed && !s.readableEnded).length, 64);
  assert.equal((await adm("tudo")).s, 200, "o administrador continua entrando");
  presas.forEach((s) => s.destroy());
  await new Promise((r) => setTimeout(r, 500));
  assert.equal(await new Promise((ok, falha) => http.get({ host: daRede, port: PORTA, path: "/arquivos/logo.png" }, (x) => { x.resume(); ok(x.statusCode); }).on("error", falha)), 200, "ao soltar, volta a atender");
});

test("o pedido do técnico só abre com a chave do servidor", async () => {
  const x = fechar(publica, { acao: "entrar", corpo: { usuario: "bia", senha: SENHA, aparelho: aparelhos.bia } });
  assert.ok(!Buffer.from(x.corpo, "base64").includes(SENHA));
  const r = await pedir("POST", "/tec/pedido", x.corpo), v = x.abrir(r.t);
  assert.equal(v.s, 200); assert.ok(!r.t.includes(v.v.token));
  const errado = fechar(Buffer.from(nacl.sign.keyPair().publicKey).toString("base64"), { acao: "lista" });
  assert.equal((await pedir("POST", "/tec/pedido", errado.corpo)).s, 400);
  assert.equal((await pedir("POST", "/tec/pedido", "x")).s, 400);
  assert.equal((await pedir("POST", "/tec/entrar", { usuario: "bia", senha: SENHA })).s, 410, "o caminho antigo, sem cifrar, acabou");
  await adm("empresa", { nome: "Loja C" });
  const e = (await adm("tudo")).j.empresas.find((z) => z.nome === "Loja C").id;
  await adm("computador", { id: "300000003", empresa: e, novo: true });
  await adm("perfil", { id: await perfil("Só A"), nome: "Só A", editar: true, todas: true });
  const m = fechar(publica, { acao: "computador", token: v.v.token, corpo: { id: "300000003", apelido: "Um", empresa: e } });
  assert.equal(m.abrir((await pedir("POST", "/tec/pedido", m.corpo)).t).s, 200);
  assert.equal(m.abrir((await pedir("POST", "/tec/pedido", m.corpo)).t).s, 400, "repetir o mesmo pedido não vale");
  assert.equal(m.abrir((await pedir("POST", "/tec/pedido", outroJeito(m))).t).s, 400, "nem com a chave escrita de outro jeito");
  assert.equal(x.abrir((await pedir("POST", "/tec/pedido", x.corpo)).t).s, 400, "a entrada gravada não vale de novo");
  assert.equal((await tec(v.v.token)).s, 200, "e não tira o técnico de dentro");
  for (let i = 0; i < 9; i++) { await tecnico("entrar", { usuario: "bia", senha: "errada" }); await pedir("POST", "/tec/pedido", x.corpo); }
  assert.equal((await tecnico("entrar", { usuario: "bia", senha: SENHA })).s, 429, "nem zera a contagem de erros");
  const antes = cookie;
  await desligar(); await ligar();
  cookie = antes;
  assert.equal(m.abrir((await pedir("POST", "/tec/pedido", m.corpo)).t).s, 400, "nem depois de reiniciar o painel");
});

test("o código do autenticador é pedido por computador e não vale duas vezes", async () => {
  await adm("usuario", { nome: "Davi", usuario: "davi", senha: SENHA, perfil: await perfil("Técnico") });
  const davi = async () => (await adm("tudo")).j.usuarios.find((u) => u.usuario === "davi");
  const eu = { usuario: "davi", senha: SENHA }, id = (await davi()).id;
  const a = (await tecnico("entrar", eu)).j, b = (await tecnico("entrar", eu)).j;
  assert.equal(a.token, undefined, "só com a senha não entra"); assert.equal(a.falta, "cadastro");
  assert.notEqual(a.segredo, b.segredo, "quem só sabe a senha não fica com o segredo que a pessoa vai cadastrar"); assert.match(a.endereco, /^otpauth:\/\/totp\/MixRemote:davi\?secret=[A-Z2-7]{32}&/);
  assert.equal((await davi()).codigo, false);
  assert.equal((await tecnico("entrar", { ...eu, codigo: "000000" })).s, 401);
  assert.equal((await tecnico("entrar", { ...eu, codigo: codigoDe(a.segredo) })).s, 401, "o segredo anterior não vale mais");
  const codigo = codigoDe(b.segredo), r = await tecnico("entrar", { ...eu, codigo });
  assert.equal(r.s, 200); assert.equal((await tec(r.j.token)).s, 200); assert.equal((await davi()).codigo, true);
  const outro = (await tecnico("entrar", eu)).j;
  assert.deepEqual(outro, { falta: "codigo" }, "outro computador precisa do código, e o segredo não volta");
  assert.equal((await tecnico("entrar", { ...eu, codigo })).s, 401, "o mesmo código não vale de novo");
  assert.equal((await tecnico("entrar", { ...eu, aparelho: r.j.aparelho })).s, 200, "neste computador, o resto do dia sem código");
  assert.equal((await tecnico("entrar", { usuario: "bia", senha: SENHA, aparelho: r.j.aparelho })).j.falta, "codigo", "o computador confirmado é de uma pessoa só");
  assert.equal((await tecnico("entrar", { ...eu, codigo: codigoDe(b.segredo, 1) })).s, 200, "aceita o relógio 30 segundos adiantado");
  assert.equal((await adm("usuario-codigo", { id })).s, 200);
  assert.equal((await tec(r.j.token)).s, 401, "refazer o autenticador derruba as entradas");
  const novo = (await tecnico("entrar", { ...eu, aparelho: r.j.aparelho })).j;
  assert.equal(novo.falta, "cadastro"); assert.notEqual(novo.segredo, b.segredo);
});

test("serviços: só quem pode, uma vez, e só o Cliente certo executa", async () => {
  const pc = { id: "300000077", uuid: "dXVpZDc3" };
  await api("sysinfo", { ...pc, hostname: "SRV-77" });
  await adm("empresa", { nome: "Loja S" });
  const empresa = (await adm("tudo")).j.empresas.find((e) => e.nome === "Loja S").id;
  await adm("computador", { id: pc.id, empresa });
  for (const [nome, servicos] of [["Vê", false], ["Mexe", true]]) {
    await adm("perfil", { nome, conectar: true, servicos, empresas: [empresa] });
    await adm("usuario", { nome, usuario: nome === "Vê" ? "ve" : "mexe", senha: SENHA, perfil: await perfil(nome) });
  }
  const [ve, mexe] = [(await entrarTec({ usuario: "ve", senha: SENHA })).j.token, (await entrarTec({ usuario: "mexe", senha: SENHA })).j.token];
  assert.equal((await tec(mexe)).j.pode.servicos, true);
  const meu = nacl.sign.keyPair(); let vez = Date.now(), gravado;
  const mandar = async (v, quem = pc) => { const x = gravado = fechar(publica, { ...quem, vez: ++vez, ...v }, meu), r = await pedir("POST", "/api/cliente", x.corpo); return r.s === 200 ? x.abrir(r.t).v : r.s; };
  const cliente = mandar;
  const lista = [{ nome: "Spooler", titulo: "Impressão", estado: "ligado", inicio: "automático", essencial: false }, { nome: "RpcSs", titulo: "RPC", estado: "ligado", essencial: true }];
  const ver = async (token) => (await tecnico("servicos", { id: pc.id }, token)).j;
  const mudar = (token, servico = "Spooler", fazer = "reiniciar") => tecnico("servico", { id: pc.id, servico, fazer }, token);

  await api("heartbeat", pc);
  assert.equal((await mudar(mexe)).s, 400, "sem a lista não muda");
  assert.equal((await ver(ve)).lista, null);
  assert.deepEqual((await api("heartbeat", pc)).j, { mix: true }, "o aviso aberto não diz o que é");
  assert.equal(await cliente({ acao: "buscar" }, { ...pc, uuid: "b3V0cm8=" }), 400, "outro programa não busca");
  assert.deepEqual(await cliente({ acao: "buscar" }), { listar: true });
  assert.deepEqual(await cliente({ acao: "buscar" }), {});
  await mandar({ acao: "resultado", lista: [], vez: 1 });
  assert.equal((await ver(ve)).lista, null, "uma lista gravada antes não vale");
  await cliente({ acao: "resultado", lista });
  assert.deepEqual(await cliente({ acao: "buscar" }), {});
  const velha = gravado;
  assert.equal((await ver(ve)).lista[0].titulo, "Impressão");

  assert.equal((await mudar(ve)).s, 403, "sem a permissão não muda");
  assert.equal((await mudar(mexe, "RpcSs", "parar")).s, 400, "essencial não para");
  assert.equal((await mudar(mexe, "NaoExiste")).s, 400);
  assert.equal((await mudar(mexe, "Spooler", "formatar")).s, 400);
  assert.equal((await mudar(mexe)).s, 200);
  assert.equal((await mudar(mexe)).s, 400, "um pedido por vez");
  await pedir("POST", "/api/cliente", velha.corpo); await pedir("POST", "/api/cliente", outroJeito(velha));
  assert.equal((await ver(ve)).mudanca.entregue, false, "uma busca gravada e repetida não gasta o pedido");
  const ordem = await cliente({ acao: "buscar" });
  assert.equal(ordem.servico, "Spooler"); assert.equal(ordem.fazer, "reiniciar");
  assert.equal((await cliente({ acao: "buscar" })).servico, undefined, "não entrega duas vezes");
  await cliente({ acao: "resultado", n: ordem.acao + 1, erro: "" });
  assert.equal((await ver(ve)).mudanca.entregue, true, "resultado de outro pedido não vale");
  await cliente({ acao: "resultado", n: ordem.acao, outros: "Fax", lista });
  const v = await ver(ve);
  assert.equal(v.mudanca, null); assert.equal(v.ultima.certo, true); assert.equal(v.ultima.resultado, "Feito.", "a tela não cita os dependentes reiniciados"); assert.equal(v.ultima.quem, "Mexe");
  const a = (await adm("acoes")).j[0];
  assert.equal(a.quem, "Mexe"); assert.equal(a.empresa, "Loja S"); assert.equal(a.fazer, "reiniciar");
  await adm("computador", { id: pc.id, empresa: null });
  assert.equal((await tecnico("servicos", { id: pc.id }, mexe)).s, 400, "fora da empresa ninguém vê");
  assert.equal((await adm("servico", { id: pc.id, servico: "Spooler", fazer: "parar" })).s, 200, "o administrador pode");
  await cliente({ acao: "buscar" }); await adm("computador-apagar", { id: pc.id }); await api("sysinfo", { ...pc, hostname: "SRV-77" });
  assert.equal((await adm("servicos", { id: pc.id })).j.mudanca, null, "apagar o computador esquece o pedido dele");
});

test("depois do primeiro aviso assinado, o computador só fala cifrado, em ordem e com a mesma chave", async () => {
  const pc = { id: "300000088", uuid: "dXVpZDg4" }, meu = nacl.sign.keyPair(), outro = nacl.sign.keyPair();
  let vez = Date.now();
  const mandar = async (v, quem = meu) => { const x = fechar(publica, { ...pc, vez: ++vez, ...v }, quem), r = await pedir("POST", "/api/cliente", x.corpo); return { s: r.s, v: r.s === 200 ? x.abrir(r.t).v : null, x }; };
  const dele = async () => (await adm("tudo")).j.computadores.find((c) => c.id === pc.id);
  assert.deepEqual((await mandar({ acao: "sinal" })).v, { sysinfo: true });
  const dados = await mandar({ acao: "dados", hostname: "PC-88" });
  assert.equal(dados.v, "SYSINFO_UPDATED"); assert.ok(!Buffer.from(dados.x.corpo, "base64").includes("PC-88"));
  assert.equal((await dele()).nome, "PC-88"); assert.equal((await dele()).cifrado, true);
  assert.deepEqual((await mandar({ acao: "sinal", conns: [] })).v, {});
  await mandar({ acao: "conexao", conn_id: 5, peer: ["1", "Alguém"], type: 0 });
  assert.equal((await dele()).tecnico, "Alguém");

  await api("sysinfo", { ...pc, hostname: "INVASOR" });
  await api("audit/conn", { ...pc, conn_id: 5, action: "close" });
  await mandar({ acao: "dados", hostname: "INVASOR" }, outro);
  await mandar({ acao: "dados", hostname: "INVASOR" }, null);
  assert.equal((await dele()).nome, "PC-88"); assert.equal((await dele()).tecnico, "Alguém", "aviso aberto ou de outra chave não vale");
  const falsa = fechar(publica, { ...pc, vez: ++vez, acao: "dados", hostname: "INVASOR" }, { publicKey: meu.publicKey, secretKey: outro.secretKey });
  assert.equal((await pedir("POST", "/api/cliente", falsa.corpo)).s, 400, "assinatura trocada");

  const r = await mandar({ acao: "dados", hostname: "PC-88-B" }), ultima = vez;
  await mandar({ acao: "dados", hostname: "PC-88-C" });
  assert.deepEqual(r.x.abrir((await pedir("POST", "/api/cliente", r.x.corpo)).t).v, { vez: ultima + 1 }, "pedido gravado e repetido não vale");
  assert.equal((await dele()).nome, "PC-88-C");
});

/** MixRemote Cliente de mentira: assina, numera os pedidos e responde como o programa. */
function computador(n) {
  const pc = { id: String(n), uuid: Buffer.from(String(n)).toString("base64") }, meu = nacl.sign.keyPair();
  let vez = Date.now();
  const mandar = async (v) => { const x = fechar(publica, { ...pc, vez: ++vez, ...v }, meu), r = await pedir("POST", "/api/cliente", x.corpo); return r.s === 200 ? x.abrir(r.t).v : r.s; };
  return { ...pc, mandar, abrir: (bilhete, conexao) => mandar({ acao: "autorizar", bilhete, conexao }) };
}

test("cada conexão precisa de um bilhete do painel, que vale uma vez e para um computador", async () => {
  await adm("empresa", { nome: "Loja B1" }); await adm("empresa", { nome: "Loja B2" });
  const b1 = "Loja B1", b2 = "Loja B2";
  const t = (await adm("tudo")).j, emp = (n) => t.empresas.find((e) => e.nome === n).id;
  await adm("perfil", { nome: "Só B1", conectar: true, empresas: [emp(b1)] }); await adm("perfil", { nome: "Vê B1", conectar: false, empresas: [emp(b1)] });
  await adm("usuario", { nome: "Gabi", usuario: "gabi", senha: SENHA, perfil: await perfil("Só B1") });
  await adm("usuario", { nome: "Hugo", usuario: "hugo", senha: SENHA, perfil: await perfil("Vê B1") });
  const gabi = (await entrarTec({ usuario: "gabi", senha: SENHA })).j.token, hugo = (await entrarTec({ usuario: "hugo", senha: SENHA })).j.token;
  const a = computador(450000001), b = computador(450000002), novo = computador(450000003);
  for (const x of [a, b, novo]) await x.mandar({ acao: "dados", hostname: `PC-${x.id}` });
  const pedirBilhete = (token, id = a.id) => tecnico("conectar", { id }, token);
  assert.equal((await pedirBilhete(gabi)).s, 403, "computador sem empresa ainda não recebe técnico");
  await adm("computador", { id: a.id, empresa: emp(b1) }); await adm("computador", { id: b.id, empresa: emp(b2) });
  assert.equal((await pedirBilhete(gabi, b.id)).s, 403, "empresa de fora do perfil");
  assert.equal((await pedirBilhete(hugo)).s, 403, "perfil que só consulta");
  assert.equal((await pedirBilhete("inventado")).s, 401); assert.equal((await pedirBilhete(gabi, "999999999")).s, 403);

  const nao = { nao: true }, x = (await pedirBilhete(gabi)).j.bilhete;
  assert.deepEqual(await a.abrir("", 1), nao); assert.deepEqual(await a.abrir("inventado", 1), nao);
  assert.deepEqual(await a.abrir(x, 1), { nome: "Gabi" });
  assert.deepEqual(await a.abrir(x, 2), nao, "o mesmo bilhete não abre outra conexão");
  const y = (await pedirBilhete(gabi)).j.bilhete;
  assert.deepEqual(await b.abrir(y, 1), nao, "bilhete de um computador não abre outro");
  assert.deepEqual(await a.abrir(y, 2), nao, "e deixa de valer");

  // O nome do histórico é o do cadastro, mesmo que o programa informe outro.
  await a.mandar({ acao: "conexao", conn_id: 1, peer: ["1", "Outro Nome"], type: 0 });
  assert.equal((await adm("tudo")).j.computadores.find((c) => c.id === a.id).tecnico, "Gabi");
  assert.deepEqual(await a.mandar({ acao: "sinal", conns: [1] }), {}, "conexão em ordem continua");

  // Cortar: derruba o que está aberto e recusa o que já estava a caminho.
  const caminho = (await pedirBilhete(gabi)).j.bilhete, id = (await adm("tudo")).j.usuarios.find((u) => u.usuario === "gabi").id;
  assert.equal((await adm("usuario-cortar", { id })).s, 200);
  assert.equal((await pedirBilhete(gabi)).s, 401); assert.deepEqual(await a.abrir(caminho, 3), nao);
  assert.deepEqual(await a.mandar({ acao: "sinal", conns: [1] }), { disconnect: [1] });
  assert.equal((await adm("usuario-cortar", { id: (await adm("tudo")).j.eu })).s, 400, "não corta o próprio acesso");

  // Perder só o perfil também derruba; apagar o técnico não passa a conexão para quem herdar o número dele.
  await adm("usuario", { id, nome: "Gabi", usuario: "gabi", senha: "", perfil: await perfil("Só B1") });
  const g2 = (await entrarTec({ usuario: "gabi", senha: SENHA })).j;
  assert.equal(g2.falta, "codigo", "depois do corte, o código é pedido de novo");
});

test("um técnico abre 30 computadores ao mesmo tempo", async () => {
  await adm("empresa", { nome: "Loja Grande" });
  const empresa = (await adm("tudo")).j.empresas.find((e) => e.nome === "Loja Grande").id;
  await adm("usuario", { nome: "Ivo", usuario: "ivo", senha: SENHA, perfil: await perfil("Técnico") });
  const token = (await entrarTec({ usuario: "ivo", senha: SENHA })).j.token;
  const pcs = Array.from({ length: 30 }, (_, i) => computador(500000000 + i));
  for (const x of pcs) { await x.mandar({ acao: "dados", hostname: `CX-${x.id}` }); await adm("computador", { id: x.id, empresa }); }
  const nomes = await Promise.all(pcs.map(async (x) => {
    const r = await x.abrir((await tecnico("conectar", { id: x.id }, token)).j.bilhete, 1);
    await x.mandar({ acao: "conexao", conn_id: 1, peer: ["1", "?"], type: 0 });
    return r.nome;
  }));
  assert.deepEqual(new Set(nomes), new Set(["Ivo"]));
  const abertos = async () => (await adm("tudo")).j.computadores.filter((c) => c.tecnico === "Ivo").length;
  assert.equal(await abertos(), 30);
  for (const x of pcs) assert.deepEqual(await x.mandar({ acao: "sinal", conns: [1] }), {}, "nenhuma cai");
  assert.equal(await abertos(), 30);
  const id = (await adm("tudo")).j.usuarios.find((u) => u.usuario === "ivo").id;
  await adm("usuario-apagar", { id });
  assert.deepEqual(await pcs[0].mandar({ acao: "sinal", conns: [1] }), { disconnect: [1] }, "técnico apagado sai das conexões abertas");
});

test("o técnico cadastra e edita, os outros recebem, e excluir é só do administrador", async () => {
  for (const nome of ["Rede Sul", "Rede Norte"]) await adm("empresa", { nome });
  const emp = async (n) => (await adm("tudo")).j.empresas.find((e) => e.nome === n)?.id;
  const [sul, norte] = [await emp("Rede Sul"), await emp("Rede Norte")];
  await adm("perfil", { nome: "Equipe Sul", conectar: true, editar: true, empresas: [sul] });
  for (const [nome, perfilDele] of [["Jana", "Equipe Sul"], ["Kaio", "Equipe Sul"], ["Lia", "Técnico"], ["Moa", "Consulta"]])
    await adm("usuario", { nome, usuario: nome.toLowerCase(), senha: SENHA, perfil: await perfil(perfilDele) });
  const token = {};
  for (const u of ["jana", "kaio", "lia", "moa"]) token[u] = (await entrarTec({ usuario: u, senha: SENHA })).j.token;
  const faz = (u, acao, v) => tecnico(acao, v, token[u]);
  const veEmpresa = async (u, n) => (await tec(token[u])).j.empresas.some((e) => e.nome === n);
  const vePc = async (u, id) => (await tec(token[u])).j.computadores.find((c) => c.id === id);

  // Empresa nova: aparece no painel, para quem criou, para o colega e para quem vê todas.
  const nova = await faz("jana", "empresa", { nome: "Rede Nova", observacao: "Centro" });
  assert.equal(nova.s, 200); assert.equal(await emp("Rede Nova"), nova.j.id);
  for (const u of ["jana", "kaio", "lia"]) assert.ok(await veEmpresa(u, "Rede Nova"), u);
  assert.equal((await faz("jana", "empresa", { nome: "rede norte" })).s, 400, "nome repetido, mesmo de empresa que não vê");
  assert.equal((await faz("jana", "empresa", { nome: " " })).s, 400);
  assert.equal((await faz("kaio", "empresa", { id: nova.j.id, nome: "Rede Nova 2" })).s, 200, "o colega edita");
  assert.ok(await veEmpresa("jana", "Rede Nova 2"));
  assert.equal((await faz("jana", "empresa", { id: norte, nome: "X" })).s, 400, "não mexe na empresa que não vê");
  assert.equal((await faz("moa", "empresa", { nome: "Y" })).s, 403); assert.equal((await faz("moa", "computador", { novo: true, id: "610000001", empresa: sul })).s, 403);

  // Computador novo, digitado com espaços, e o que já apareceu sozinho sem empresa.
  assert.equal((await faz("jana", "computador", { novo: true, id: "610 000 001", apelido: "Caixa 01", empresa: sul })).s, 200);
  for (const u of ["jana", "kaio", "lia"]) assert.equal((await vePc(u, "610000001")).apelido, "Caixa 01", u);
  assert.equal(await vePc("moa", "999"), undefined);
  await computador(610000002).mandar({ acao: "dados", hostname: "PDV-02" });
  assert.equal((await faz("jana", "computador", { novo: true, id: "610000002", apelido: "", empresa: nova.j.id })).s, 200);
  assert.equal((await vePc("kaio", "610000002")).nome, "PDV-02", "completa o cadastro sem perder os dados");
  assert.equal((await faz("kaio", "computador", { id: "610000001", apelido: "Caixa 07", empresa: sul })).s, 200);
  assert.equal((await vePc("jana", "610000001")).apelido, "Caixa 07");
  assert.equal((await adm("tudo")).j.computadores.find((c) => c.id === "610000001").apelido, "Caixa 07");

  // Não toma computador de outra empresa, nem tira um da lista.
  await adm("computador", { novo: true, id: "610000003", apelido: "Norte 1", empresa: norte });
  const r = await faz("jana", "computador", { novo: true, id: "610000003", empresa: sul });
  assert.equal(r.s, 400); assert.doesNotMatch(r.j.erro, /Norte/, "não conta de quem é");
  assert.match((await faz("jana", "computador", { novo: true, id: "610000001", empresa: sul })).j.erro, /Rede Sul/);
  assert.equal((await faz("jana", "computador", { novo: true, id: "610000004", empresa: norte })).s, 400);
  assert.equal((await faz("jana", "computador", { novo: true, id: "610000004" })).s, 400); assert.equal((await faz("jana", "computador", { novo: true, id: "1", empresa: sul })).s, 400);
  assert.equal((await faz("jana", "computador", { id: "610000001", apelido: "x", empresa: null })).s, 400);
  for (const acao of ["empresa-apagar", "computador-apagar"]) assert.equal((await faz("jana", acao, { id: acao === "empresa-apagar" ? sul : "610000001" })).s, 404);
  assert.ok(await emp("Rede Sul")); assert.ok(await vePc("jana", "610000001"));
});

test("mudar o ID: o Cliente troca, confirma, e o cadastro acompanha", async () => {
  const pc = computador(300000120), novo = "300000121";
  const dele = async (id) => (await adm("tudo")).j.computadores.find((c) => c.id === id);
  const mudar = (n, id = pc.id) => adm("computador-id", { id, novo: n });
  await pc.mandar({ acao: "dados", hostname: "TROCA" });
  await adm("empresa", { nome: "Loja Troca" });
  const empresa = (await adm("tudo")).j.empresas.find((e) => e.nome === "Loja Troca").id;
  await adm("computador", { id: pc.id, apelido: "Caixa T", empresa });
  await pc.mandar({ acao: "conexao", conn_id: 7, peer: ["1", "Lia"], type: 0 });
  assert.match((await mudar(novo)).j.erro, /técnico conectado/);
  await pc.mandar({ acao: "conexao", conn_id: 7, action: "close" });
  for (const ruim of ["12345", "012345678", "abcdefg", "12345678901", ""]) assert.equal((await mudar(ruim)).s, 400, ruim);
  assert.match((await mudar(PC.id)).j.erro, /já é do computador/);
  assert.equal((await mudar("300 000 121")).s, 200);
  assert.match((await mudar("300000122")).j.erro, /em andamento/);
  assert.equal((await dele(pc.id)).troca.novo, novo);
  assert.deepEqual(await pc.mandar({ acao: "sinal" }), { mix: true });
  assert.deepEqual(await pc.mandar({ acao: "buscar" }), { trocar: novo });
  assert.deepEqual(await pc.mandar({ acao: "buscar" }), {}, "entregue uma vez só");
  await pc.mandar({ acao: "troca-falhou", erro: "ID ocupado." });
  assert.equal((await dele(pc.id)).troca.erro, "ID ocupado.");
  // De novo, agora com sucesso. Enquanto o computador experimenta o número, o painel não cria outro cadastro.
  assert.equal((await mudar(novo)).s, 200); await pc.mandar({ acao: "buscar" });
  assert.deepEqual(await pc.mandar({ acao: "sinal", id: novo }), {}); await pc.mandar({ acao: "dados", id: novo });
  assert.equal(await dele(novo), undefined);
  const intruso = computador(novo); await intruso.mandar({ acao: "trocado", de: pc.id });
  assert.equal(await dele(novo), undefined, "outro computador não confirma a troca");
  await pc.mandar({ acao: "trocado", id: novo, de: pc.id });
  const c = await dele(novo);
  assert.equal(c.apelido, "Caixa T"); assert.equal(c.empresa, empresa); assert.equal(c.troca, null); assert.equal(await dele(pc.id), undefined);
  assert.equal((await adm("historico")).j.find((h) => h.computador === novo).tecnico, "Lia");
  assert.deepEqual(await pc.mandar({ acao: "sinal", id: novo }), {});
  // Cadastrado à mão e nunca visto: muda na hora.
  await adm("computador", { id: "300000130", novo: true, empresa: null });
  assert.equal((await mudar("300000131", "300000130")).j.feito, true); assert.ok(await dele("300000131"));
});

test("excluir: o computador não volta sozinho, só quando o administrador adiciona", async () => {
  const pc = computador(300000140), dele = async () => (await adm("tudo")).j.computadores.find((c) => c.id === pc.id);
  await pc.mandar({ acao: "dados", hostname: "FORA" });
  await pc.mandar({ acao: "conexao", conn_id: 3, peer: ["1", "Lia"], type: 0 });
  assert.equal((await adm("computador-apagar", { id: pc.id, bloquear: true })).s, 400, "com técnico conectado, não");
  await pc.mandar({ acao: "conexao", conn_id: 3, action: "close" });
  assert.equal((await adm("computador-apagar", { id: pc.id, bloquear: true })).s, 200);
  assert.deepEqual(await pc.mandar({ acao: "sinal" }), {}, "nem pede os dados");
  await pc.mandar({ acao: "dados", hostname: "FORA" }); await pc.mandar({ acao: "dados", hostname: "FORA", id: "300000141" });
  assert.equal(await dele(), undefined); assert.ok(!(await adm("tudo")).j.computadores.some((c) => c.nome === "FORA"));
  await adm("computador", { id: pc.id, novo: true, empresa: null });
  await pc.mandar({ acao: "dados", hostname: "FORA" });
  assert.equal((await dele()).nome, "FORA");
  await adm("computador-apagar", { id: pc.id });
  assert.deepEqual(await pc.mandar({ acao: "sinal" }), { sysinfo: true }, "sem a marca, volta como novo");
});

test("CNPJ e servidor da empresa", async () => {
  const dela = async (nome) => (await adm("tudo")).j.empresas.find((e) => e.nome === nome);
  assert.match((await adm("empresa", { nome: "Com CNPJ", cnpj: "11.222.333/0001-82" })).j.erro, /CNPJ inválido/);
  assert.equal((await adm("empresa", { nome: "Com CNPJ", cnpj: "11222333000181", servidor: "SRV-LOJA" })).s, 200);
  const e = await dela("Com CNPJ"); assert.equal(e.cnpj, "11.222.333/0001-81"); assert.equal(e.servidor, "SRV-LOJA");
  assert.match((await adm("empresa", { nome: "Outra", cnpj: "11.222.333/0001-81" })).j.erro, /esse CNPJ/);
  assert.match((await adm("empresa", { nome: "com cnpj" })).j.erro, /esse nome/);
  for (const nome of ["Sem 1", "Sem 2"]) assert.equal((await adm("empresa", { nome, cnpj: "", servidor: "" })).s, 200, "sem CNPJ pode repetir");
  // Um Técnico antigo não manda os campos novos: eles não podem sumir.
  await adm("usuario", { nome: "Nina", usuario: "nina", senha: SENHA, perfil: await perfil("Técnico") });
  const nina = (await entrarTec({ usuario: "nina", senha: SENHA })).j.token;
  assert.equal((await tecnico("empresa", { id: e.id, nome: "Com CNPJ", observacao: "nova" }, nina)).s, 200);
  assert.deepEqual([(await dela("Com CNPJ")).cnpj, (await dela("Com CNPJ")).servidor], ["11.222.333/0001-81", "SRV-LOJA"]);
  assert.equal((await tec(nina)).j.empresas.find((x) => x.id === e.id).cnpj, "11.222.333/0001-81");
  assert.equal((await tecnico("empresa", { id: e.id, nome: "Com CNPJ", cnpj: "12.abc.345/01de-35", servidor: "" }, nina)).s, 200);
  assert.deepEqual([(await dela("Com CNPJ")).cnpj, (await dela("Com CNPJ")).servidor], ["12.ABC.345/01DE-35", ""]);
});
