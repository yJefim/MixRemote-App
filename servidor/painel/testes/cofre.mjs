// Lado do MixRemote Técnico nos testes. nacl.min.cjs é o TweetNaCl 1.0.3 (domínio público).
// Uso direto: echo '{"acao":"entrar","corpo":{...}}' | node cofre.mjs <chave pública> [endereço]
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
export function fechar(publica, pedido) {
  const meu = nacl.box.keyPair(), chave = nacl.box.before(converter(Buffer.from(publica, "base64")), meu.secretKey), n = nacl.randomBytes(24);
  const corpo = Buffer.concat([meu.publicKey, n, nacl.box.after(new TextEncoder().encode(JSON.stringify(pedido)), n, chave)]).toString("base64");
  return { corpo, abrir: (r) => { const b = new Uint8Array(Buffer.from(r, "base64")), t = nacl.box.open.after(b.slice(24), b.slice(0, 24), chave); return t && JSON.parse(new TextDecoder().decode(t)); } };
}
if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  let t = ""; for await (const p of process.stdin) t += p;
  const x = fechar(process.argv[2], JSON.parse(t.replace(/^\uFEFF/, "")));
  const r = await fetch(`${process.argv[3] ?? "http://127.0.0.1:21114"}/tec/pedido`, { method: "POST", body: x.corpo });
  console.log(JSON.stringify(x.abrir(await r.text())));
}
