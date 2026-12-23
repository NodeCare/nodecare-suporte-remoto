#!/usr/bin/env python3
"""NodeCare fork (modified from RustDesk, AGPL-3.0) — #2151 r4.

The role of the application (`clinica` | `tecnico`) is fixed at build time. The Rust side reads NODECARE_PAPEL by
itself (src/nodecare.rs). This script rewrites the few NON-Rust files that carry the name of the executable and the
name shown to the user. For `clinica` it changes NOTHING (the tree stays exactly as committed). For `tecnico` every
replacement must hit, otherwise the build stops: a renamed line upstream can never produce a half-renamed application.

Usage: python3 nodecare/aplicar_papel.py <clinica|tecnico>      (no secrets, no network)
"""
import os
import sys

RAIZ = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

INTERNO = ("NodecareSuporte", "NodecareTecnico")
# resource strings stay ASCII (version resources and Cargo metadata); the UI shows the accented name
RECURSO = ("Nodecare Suporte Remoto", "NodeCare Suporte Remoto - Tecnico")
MOSTRADO = ("Nodecare Suporte Remoto", "NodeCare Suporte Remoto - Técnico")

# file -> list of (old, new, expected occurrences)
TROCAS = {
    "flutter/windows/CMakeLists.txt": [
        ('set(BINARY_NAME "%s")' % INTERNO[0], 'set(BINARY_NAME "%s")' % INTERNO[1], 1),
    ],
    "flutter/windows/runner/Runner.rc": [
        ('VALUE "FileDescription", "%s"' % RECURSO[0], 'VALUE "FileDescription", "%s"' % RECURSO[1], 1),
        ('VALUE "InternalName", "%s"' % INTERNO[0], 'VALUE "InternalName", "%s"' % INTERNO[1], 1),
        ('VALUE "OriginalFilename", "%s.exe"' % INTERNO[0], 'VALUE "OriginalFilename", "%s.exe"' % INTERNO[1], 1),
        ('VALUE "ProductName", "%s"' % RECURSO[0], 'VALUE "ProductName", "%s"' % RECURSO[1], 1),
    ],
    "flutter/windows/runner/main.cpp": [
        ('std::wstring app_name = L"%s";' % INTERNO[0], 'std::wstring app_name = L"%s";' % INTERNO[1], 1),
    ],
    "Cargo.toml": [
        ('ProductName = "%s"' % RECURSO[0], 'ProductName = "%s"' % RECURSO[1], 1),
        ('FileDescription = "%s"' % RECURSO[0], 'FileDescription = "%s"' % RECURSO[1], 1),
        ('OriginalFilename = "%s.exe"' % INTERNO[0], 'OriginalFilename = "%s.exe"' % INTERNO[1], 1),
        ('name = "%s"' % INTERNO[0], 'name = "%s"' % INTERNO[1], 1),
        ('identifier = "app.nodecare.suporte"', 'identifier = "app.nodecare.tecnico"', 1),
    ],
    "libs/portable/Cargo.toml": [
        ('ProductName = "%s"' % RECURSO[0], 'ProductName = "%s"' % RECURSO[1], 1),
        ('OriginalFilename = "%s.exe"' % INTERNO[0], 'OriginalFilename = "%s.exe"' % INTERNO[1], 1),
        ('FileDescription = "%s"' % RECURSO[0], 'FileDescription = "%s"' % RECURSO[1], 1),
    ],
    "flutter/lib/consts.dart": [
        ("const String kNodecareDisplayName = '%s';" % MOSTRADO[0], "const String kNodecareDisplayName = '%s';" % MOSTRADO[1], 1),
    ],
}


def aplicar(papel: str, raiz: str = RAIZ, gravar: bool = True) -> int:
    if papel == "clinica":
        print("papel clinica: nada a reescrever")
        return 0
    if papel != "tecnico":
        print("NODECARE_PAPEL deve ser clinica ou tecnico (recebido: %r)" % papel)
        return 1
    erros = 0
    for relativo, trocas in TROCAS.items():
        caminho = os.path.join(raiz, relativo)
        with open(caminho, encoding="utf-8", newline="") as f:
            texto = f.read()
        for velho, novo, esperado in trocas:
            achados = texto.count(velho)
            if achados != esperado:
                print("ERRO %s: esperava %d ocorrencia(s) de %r, achei %d" % (relativo, esperado, velho, achados))
                erros += 1
                continue
            texto = texto.replace(velho, novo)
        if gravar and not erros:
            with open(caminho, "w", encoding="utf-8", newline="") as f:
                f.write(texto)
        print("ok %s (%d troca(s))" % (relativo, len(trocas)))
    return 1 if erros else 0


if __name__ == "__main__":
    sys.exit(aplicar(sys.argv[1] if len(sys.argv) > 1 else os.environ.get("NODECARE_PAPEL", "")))
