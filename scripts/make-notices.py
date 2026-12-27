#!/usr/bin/env python3
"""Write THIRD-PARTY-NOTICES.txt: the Rust libraries built into Umfa's programs.

Their licences ask that these words go wherever the programs go. Run again after
adding or updating a library: python3 -I scripts/make-notices.py
"""
import json
import subprocess
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
CARGO = "/snap/bin/cargo" if Path("/snap/bin/cargo").exists() else "cargo"

crates = {}
for manifest in sorted(REPO.glob("apps/*/Cargo.toml")):
    found = subprocess.run(
        [CARGO, "metadata", "--locked", "--offline", "--format-version", "1",
         "--filter-platform", "x86_64-unknown-linux-gnu", "--manifest-path", str(manifest)],
        capture_output=True, text=True, check=True)
    for package in json.loads(found.stdout)["packages"]:
        if package["source"]:  # our own have none
            crates[package["name"], package["version"]] = package

texts = {}  # the words, and who they are for
without = []
for (name, version), package in sorted(crates.items()):
    folder = Path(package["manifest_path"]).parent
    files = sorted(f for f in folder.iterdir()
                   if f.is_file() and f.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "COPYRIGHT", "NOTICE", "UNLICENSE")))
    if not files:
        without.append(f"{name} {version}")
    for f in files:
        texts.setdefault(f.read_text(errors="replace").strip(), []).append(f"{name} {version}")

rule = "-" * 78
out = ["Rust libraries built into Umfa's programs", "",
       "The Rust standard library is built in as well: Copyright the Rust Project",
       "Developers, MIT or Apache-2.0, in the words below.", ""]
for (name, version), package in sorted(crates.items()):
    by = ", ".join(a.split(" <")[0] for a in package["authors"])
    out.append(f"{name} {version}: {package['license'] or 'see its text below'}" + (f". By {by}" if by else ""))
if without:
    out += ["", "These come without a licence file of their own; their licence is named above",
            "and its words are among those below:", "  " + ", ".join(without)]
for text, users in sorted(texts.items(), key=lambda item: item[1]):
    out += ["", rule, "For: " + ", ".join(dict.fromkeys(users)), rule, "", text]
(REPO / "THIRD-PARTY-NOTICES.txt").write_text("\n".join(out) + "\n")
print(f"{len(crates)} libraries, {len(texts)} texts, without a file of their own: {without}")
