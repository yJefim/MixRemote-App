// Só para o teste em Windows: registra um ID no servidor de IDs desta máquina, como se fosse outro computador.
import { createSocket } from "node:dgram";
import { randomBytes } from "node:crypto";
const campo = (n, b) => Buffer.concat([Buffer.from([(n << 3) | 2, b.length]), b]);
// RendezvousMessage.register_pk (15) = RegisterPk { id = 1, uuid = 2, pk = 3 }
const pedido = campo(15, Buffer.concat([campo(1, Buffer.from(process.argv[2])), campo(2, randomBytes(16)), campo(3, randomBytes(32))]));
const s = createSocket("udp4");
setTimeout(() => { console.error("o servidor de IDs não respondeu"); process.exit(1); }, 5000);
s.on("message", (m) => { console.log("resposta", m.toString("hex")); process.exit(0); });
s.send(pedido, 21116, "127.0.0.1");
