#!/usr/bin/env python3
"""Põe a marca de uma variante nos arquivos que o Windows lê (ícones, nomes e descrição).
Altera a cópia de trabalho: rode só na hora de gerar e não grave o resultado no Git.
Uso: python3 mixremote/preparar.py tecnico|cliente"""
import re
import shutil
import sys
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
MARCAS = RAIZ / "mixremote" / "marcas"
NOMES = {"tecnico": ("MixRemoteTecnico", "MixRemote Técnico"), "cliente": ("MixRemoteCliente", "MixRemote Cliente")}


def trocar(arquivo, trocas):
    caminho = RAIZ / arquivo
    texto = caminho.read_bytes().decode("utf-8")
    for padrao, novo in trocas:
        texto, n = re.subn(padrao, lambda m: m.group(1) + novo + m.group(2), texto)
        if n != 1:
            sys.exit(f"{arquivo}: esperava 1 ocorrência de {padrao}, achei {n}")
    caminho.write_bytes(texto.encode("utf-8"))


def main():
    if len(sys.argv) != 2 or sys.argv[1] not in NOMES:
        sys.exit(__doc__)
    variante = sys.argv[1]
    interno, nome = NOMES[variante]

    for origem, destino in [
        (f"{variante}/icon.ico", "res/icon.ico"),
        (f"{variante}/icon.ico", "flutter/windows/runner/resources/app_icon.ico"),
        (f"{variante}/tray-icon.ico", "res/tray-icon.ico"),
        (f"{variante}/icon.png", "flutter/assets/icon.png"),
        ("logo.png", "flutter/assets/logo.png"),
    ]:
        shutil.copyfile(MARCAS / origem, RAIZ / destino)

    # O copyright original continua; a modificação é acrescentada.
    credito = " Modificado por Mix Solução. AGPL-3.0."
    trocar("flutter/windows/runner/Runner.rc", [
        (r'("CompanyName", ")[^"]*(")', "Mix Solução"),
        (r'("FileDescription", ")[^"]*(")', nome),
        (r'("InternalName", ")[^"]*(")', interno),
        (r'("LegalCopyright", "[^"]*)(")', credito),
        (r'("OriginalFilename", ")[^"]*(")', f"{interno}.exe"),
        (r'("ProductName", ")[^"]*(")', f"{nome} (baseado no RustDesk)"),
    ])
    trocar("libs/portable/Cargo.toml", [
        (r'(LegalCopyright = "[^"]*)(")', credito),
        (r'(\nProductName = ")[^"]*(")', f"{nome} (baseado no RustDesk)"),
        (r'(\nOriginalFilename = ")[^"]*(")', f"{interno}.exe"),
        (r'(\nFileDescription = ")[^"]*(")', nome),
    ])
    # Pasta onde o arquivo único se abre: não pode ser a do RustDesk nem a da outra variante.
    trocar("libs/portable/src/main.rs", [(r'(const APP_PREFIX: &str = ")[^"]*(")', interno.lower())])
    # Usado pelo workflow para dar nome aos arquivos.
    print(interno)


main()
