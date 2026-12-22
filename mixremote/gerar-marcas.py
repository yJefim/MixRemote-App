#!/usr/bin/env python3
"""Cria os ícones das duas variantes a partir do logotipo. Só é preciso rodar se a marca mudar.
Uso: python3 mixremote/gerar-marcas.py logotipo.png   (precisa do Pillow)"""
import sys
from pathlib import Path
from PIL import Image, ImageDraw

DESTINO = Path(__file__).parent / "marcas"
FUNDO = {"tecnico": (17, 19, 27, 255), "cliente": (255, 255, 255, 255)}

# Salvar só os pontos da imagem descarta metadados do arquivo original.
logo = Image.open(sys.argv[1]).convert("RGBA")
logo = logo.crop(logo.getbbox())
# O símbolo ocupa a parte de cima, separado do nome por uma faixa transparente.
alfa = logo.getchannel("A")
vazia = next(y for y in range(logo.height) if y > 50 and alfa.crop((0, y, logo.width, y + 1)).getbbox() is None)
simbolo = logo.crop((0, 0, logo.width, vazia))
simbolo = simbolo.crop(simbolo.getbbox())

for variante, fundo in FUNDO.items():
    pasta = DESTINO / variante
    pasta.mkdir(parents=True, exist_ok=True)
    lado = 1024
    mascara = Image.new("L", (lado, lado), 0)
    ImageDraw.Draw(mascara).rounded_rectangle((0, 0, lado - 1, lado - 1), radius=200, fill=255)
    icone = Image.composite(Image.new("RGBA", (lado, lado), fundo), Image.new("RGBA", (lado, lado)), mascara)
    s = simbolo.copy()
    s.thumbnail((780, 780), Image.LANCZOS)
    icone.alpha_composite(s, ((lado - s.width) // 2, (lado - s.height) // 2))
    icone.resize((256, 256), Image.LANCZOS).save(pasta / "icon.png", optimize=True)
    icone.save(pasta / "icon.ico", sizes=[(n, n) for n in (16, 24, 32, 48, 64, 128, 256)])
    icone.save(pasta / "tray-icon.ico", sizes=[(32, 32)])
reduzido = logo.copy()
reduzido.thumbnail((480, 480), Image.LANCZOS)
reduzido.save(DESTINO / "logo.png", optimize=True)
