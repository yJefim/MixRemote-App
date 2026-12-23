// Lado do MixRemote Técnico nos testes. nacl.min.cjs é o TweetNaCl 1.0.3 (domínio público).
// Uso direto: echo '{"acao":"entrar","corpo":{...}}' | node cofre.mjs <chave pública> [endereço]
//             node cofre.mjs codigo <segredo>
import { createHmac } from "node:crypto";
import { createRequire } from "node:module";
import { pathToFileURL } from "node:url";
export const nacl = createRequire(import.meta.url)("./nacl.min.cjs");

const P = 2n ** 255n - 19n;
const elevar = (b, e) => { let r = 1n; for (b %= P; e; e >>= 1n, b = (b * b) % P) if (e & 1n) r = (r * b) % P; return r; };
/** Ed25519 para X25519: u = (1 + y) / (1 - y). */
function converter(ed) {
  const y = BigInt("0x" + Buffer.from(ed).reverse().toString("hex")) & ((1n << 255n) - 1n);
  const u = ((1n + y) * elevar((1n - y + P) % P, P - 2n)) % P;
  return new Uint8Array(Buffer.from(u.toString(16).padStart(64, "0"), "hex").reverse());
}
/** `quem`: par de chaves do computador, quando o pedido é do Cliente e vai assinado. */
export function fechar(publica, pedido, quem) {
  const meu = nacl.box.keyPair();
  if (quem) pedido = { ...pedido, pk: Buffer.from(quem.publicKey).toString("base64"), ass: Buffer.from(nacl.sign.detached(Buffer.concat([Buffer.from("MixRemote"), meu.publicKey]), quem.secretKey)).toString("base64") };
  const chave = nacl.box.before(converter(Buffer.from(publica, "base64")), meu.secretKey), n = nacl.randomBytes(24);
  const corpo = Buffer.concat([meu.publicKey, n, nacl.box.after(new TextEncoder().encode(JSON.stringify(pedido)), n, chave)]).toString("base64");
  return { corpo, abrir: (r) => { const b = new Uint8Array(Buffer.from(r, "base64")), t = nacl.box.open.after(b.slice(24), b.slice(0, 24), chave); return t && JSON.parse(new TextDecoder().decode(t)); } };
}
/** O que o aplicativo do celular mostra (TOTP). */
export function codigoDe(segredo, adiante = 0) {
  const bits = [...segredo].map((c) => "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567".indexOf(c).toString(2).padStart(5, "0")).join("");
  const passo = Buffer.alloc(8); passo.writeBigUInt64BE(BigInt(Math.floor(Date.now() / 30000) + adiante));
  const h = createHmac("sha1", Buffer.from(bits.match(/.{8}/g).map((b) => parseInt(b, 2)))).update(passo).digest();
  return String((h.readUInt32BE(h[19] & 15) & 0x7fffffff) % 1e6).padStart(6, "0");
}
if (process.argv[2] === "codigo") console.log(codigoDe(process.argv[3]));
else if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  let t = ""; for await (const p of process.stdin) t += p;
  const x = fechar(process.argv[2], JSON.parse(t.replace(/^\uFEFF/, "")));
  const r = await fetch(`${process.argv[3] ?? "http://127.0.0.1:21114"}/tec/pedido`, { method: "POST", body: x.corpo });
  console.log(JSON.stringify(x.abrir(await r.text())));
}
