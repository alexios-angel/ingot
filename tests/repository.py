"""What several scripts and tests here know about the repository: its files, and what the design
says about them.

From Ferrule, tests/repository.py, commit a96bf15 (https://github.com/alexios-angel/ferrule).
"""

import filecmp
import json
import os
import re
import shutil
import subprocess
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parent.parent
SKIPPED = {".git", ".venv", "scratch", "target"}
# The first line of a file that ingot-tables has written says so.
GENERATED = re.compile(r"\A.*@generated")
FILE_LINES = 500


def files(folder: Path) -> set[Path]:
    """Gives every file that matters, relative to the folder."""
    found = set()
    for place, folders, names in os.walk(folder):
        folders[:] = [name for name in folders if name not in SKIPPED]
        # A link to a folder is among the names.
        found |= {(Path(place) / name).relative_to(folder) for name in names if name not in SKIPPED}
    return found


def copy_to(tree: Path) -> None:
    """Brings a copy up to date. What is the same keeps its date, so cargo builds little."""
    tree.mkdir(parents=True, exist_ok=True)
    wanted = files(ROOT)
    for name in files(tree) - wanted:
        (tree / name).unlink()
    for name in wanted:
        source, copy = ROOT / name, tree / name
        if not copy.exists() or not filecmp.cmp(source, copy, shallow=False):
            copy.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(source, copy)
            shutil.copymode(source, copy)


def sources(root: Path) -> list[Path]:
    """The files of Rust and Python that people write, tests among them."""
    found = [*root.glob("crates/**/*.rs"), *root.glob("python/**/*.py")]
    return sorted(path for path in found if not GENERATED.match(path.read_text()))


def packages(root: Path) -> list[dict[str, Any]]:
    """What cargo knows about every crate of ours."""
    command = ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"]
    done = subprocess.run(command, cwd=root, stdout=subprocess.PIPE, text=True, check=True)
    found: list[dict[str, Any]] = json.loads(done.stdout)["packages"]
    return found


def allowed_uses(design: str) -> dict[str, set[str]]:
    """What each crate may use by the table in the design: what it names, and what that uses."""
    table = design.split("\n## Crates\n")[1].split("\n## ")[0]
    allowed: dict[str, set[str]] = {}
    for row in re.findall(r"^\| `ingot.*$", table, re.MULTILINE):
        crates, _, uses = (cell.strip() for cell in row.strip("|").split("|")[:3])
        words = re.findall(r"\b[a-z]+\b", uses.split("F:")[0])
        named = {word if word == "ingot" else f"ingot-{word}" for word in words}
        ours = set(allowed) if uses.startswith("all") else named & set(allowed)
        theirs = set(re.findall(r"`(forklift-\w+)`", uses))
        everything = (ours | theirs).union(*(allowed[name] for name in ours))
        allowed |= dict.fromkeys(re.findall(r"`(ingot[\w-]*)`", crates), everything)
    return allowed


def against_the_design(root: Path) -> list[str]:
    """Crates that use more of the others, or of Forklift, than they may."""
    allowed = allowed_uses((root / "docs/design.md").read_text())
    wrong = []
    for package in packages(root):
        name = package["name"]
        # Those of tests have another kind.
        needed = {each["name"] for each in package["dependencies"] if each["kind"] is None}
        counted = {each for each in needed if each in allowed or each.startswith("forklift-")}
        if name not in allowed:
            wrong.append(f"{name} has no row in the design")
        wrong += [
            f"{name} may not use {other}" for other in sorted(counted - allowed.get(name, set()))
        ]
    return wrong
