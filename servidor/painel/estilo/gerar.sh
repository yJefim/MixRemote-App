#!/bin/sh
# Refaz pagina/painel.css e os ícones a partir das classes usadas na página. Precisa de Node.
cd "$(dirname "$0")" && npm ci --silent && npx tailwindcss -i entrada.css -o ../pagina/painel.css --minify && node icones.js
