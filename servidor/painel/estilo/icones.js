// Junta em um arquivo só os ícones Material Symbols (licença Apache 2.0) usados na página.
const fs = require("fs");
const usados = [...new Set(fs.readFileSync("../pagina/painel.js", "utf8").match(/ic\("[a-z_]+"\)/g).map((x) => x.slice(4, -2)))].sort();
const partes = usados.map((n) => {
  const s = fs.readFileSync(`node_modules/@material-symbols/svg-400/outlined/${n}.svg`, "utf8");
  return `<symbol id="${n}" viewBox="0 -960 960 960">${s.match(/<path[^>]*>(?:<\/path>)?/g).join("")}</symbol>`;
});
fs.writeFileSync("../pagina/icones.svg", `<svg xmlns="http://www.w3.org/2000/svg">${partes.join("")}</svg>\n`);
