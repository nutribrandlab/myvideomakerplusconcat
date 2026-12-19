#!/usr/bin/env python3
"""MyVideomaker (versão Duet): escreve biblioteca/audio/manifest.json.

A prateleira de Efeitos sonoros e Músicas do app lê essa lista. Este script
olha cada som da pasta biblioteca/audio/ e escreve o nome, a categoria, a
duração, o tamanho e a soma SHA-256 de cada um. Roda sozinho no GitHub
(.github/workflows/biblioteca.yml) quando um som entra ou sai da pasta.

- A categoria vem do começo do nome do arquivo: "musica-..." é Música;
  "whoosh-...", "impacto-...", "subida-..." e "ambiente-..." são os tipos
  de efeito; qualquer outro nome é um efeito sonoro.
- A licença de cada som vem de biblioteca/audio/licencas.txt, uma linha por
  arquivo: "arquivo | licença | fonte | autor". Um som sem linha fica como
  "uso próprio".

    python3 scripts/biblioteca_manifest.py          # escreve a lista
    python3 scripts/biblioteca_manifest.py --check  # só confere
"""
import hashlib
import json
import pathlib
import re
import subprocess
import sys
import unicodedata

ROOT = pathlib.Path(__file__).resolve().parent.parent
AUDIO = ROOT / "biblioteca" / "audio"
EXTENSIONS = {".mp3", ".wav", ".aac", ".m4a", ".flac", ".ogg", ".opus", ".aif", ".aiff"}
CATEGORIES = [
    (("musica", "music"), "Music"),
    (("whoosh", "swoosh"), "Whoosh"),
    (("impacto", "impact"), "Impact"),
    (("subida", "riser"), "Riser"),
    (("ambiente", "ambience"), "Ambience"),
]
REPO = "https://github.com/nutribrandlab/myvideomakerplusconcat"


def slug(text: str) -> str:
    text = unicodedata.normalize("NFKD", text).encode("ascii", "ignore").decode()
    return re.sub(r"[^a-z0-9]+", "-", text.lower()).strip("-") or "som"


def category(stem: str) -> str:
    low = slug(stem)
    for prefixes, name in CATEGORIES:
        if any(low == p or low.startswith(p + "-") for p in prefixes):
            return name
    return "Efeito"


def display(stem: str) -> str:
    words = re.sub(r"[-_]+", " ", stem).strip()
    return words[:1].upper() + words[1:]


def duration(path: pathlib.Path) -> float:
    out = subprocess.run(
        ["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", str(path)],
        capture_output=True, text=True, check=True,
    ).stdout.strip()
    return round(float(out), 2)


def licences() -> dict:
    table = {}
    path = AUDIO / "licencas.txt"
    if path.exists():
        for line in path.read_text(encoding="utf-8").splitlines():
            if not line.strip() or line.lstrip().startswith("#"):
                continue
            parts = [part.strip() for part in line.split("|")]
            parts += [""] * (4 - len(parts))
            table[parts[0]] = {"license": parts[1], "source": parts[2], "author": parts[3]}
    return table


def build() -> dict:
    known = licences()
    sounds, seen = [], set()
    for path in sorted(AUDIO.iterdir()):
        if path.suffix.lower() not in EXTENSIONS or not path.is_file():
            continue
        data = path.read_bytes()
        sound_id = slug(path.stem)
        while sound_id in seen:
            sound_id += "-2"
        seen.add(sound_id)
        row = known.get(path.name, {})
        sounds.append({
            "id": sound_id,
            "name": display(path.stem),
            "category": category(path.stem),
            "file": path.name,
            "duration": duration(path),
            "bytes": len(data),
            "license": row.get("license") or "uso próprio",
            "source": row.get("source") or REPO,
            "author": row.get("author", ""),
            "sha256": hashlib.sha256(data).hexdigest(),
        })
    return {"version": 1, "sounds": sounds}


def main() -> int:
    text = json.dumps(build(), ensure_ascii=False, indent=2) + "\n"
    target = AUDIO / "manifest.json"
    if "--check" in sys.argv:
        current = target.read_text(encoding="utf-8") if target.exists() else ""
        if current != text:
            print("biblioteca/audio/manifest.json está desatualizado")
            return 1
        print("ok")
        return 0
    target.write_text(text, encoding="utf-8")
    print(f"{len(json.loads(text)['sounds'])} sons na lista")
    return 0


if __name__ == "__main__":
    sys.exit(main())
