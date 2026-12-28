"""The limits that are quick to check. `tests/score.py` measures the others."""

import re
import subprocess

from repository import FILE_LINES, GENERATED, ROOT, against_the_design, sources

# What builds C or C++, or brings a library that was built from them.
C_BUILDERS = {"cc", "cmake", "bindgen", "pkg-config", "cxx", "vcpkg"}


def test_no_file_is_too_long():
    counts = {str(path.relative_to(ROOT)): path.read_text().count("\n") for path in sources(ROOT)}
    assert {name: count for name, count in counts.items() if count > FILE_LINES} == {}


def test_crates_use_only_what_the_design_allows():
    assert against_the_design(ROOT) == []


def test_nothing_builds_c():
    command = ["cargo", "tree", "--locked", "--workspace", "--all-features", "--prefix", "none"]
    done = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, check=True)
    names = {line.split()[0] for line in done.stdout.splitlines() if line.strip()}
    assert "ingot-core" in names
    assert names & C_BUILDERS == set()
    assert {name for name in names if name.endswith("-sys")} == set()


def test_only_the_python_crate_may_have_unsafe_code():
    allowed = [
        str(path.relative_to(ROOT))
        for path in ROOT.glob("crates/*/Cargo.toml")
        if not re.search(r"\[lints\]\s*workspace = true", path.read_text())
    ]
    assert allowed in ([], ["crates/ingot-python/Cargo.toml"])
    assert 'unsafe_code = "forbid"' in (ROOT / "Cargo.toml").read_text()


def test_the_style_hook_leaves_out_generated_files_only():
    excluded = re.search(r"exclude: (\S+)", (ROOT / ".pre-commit-config.yaml").read_text())
    assert excluded is not None
    written = {
        str(path.relative_to(ROOT))
        for path in ROOT.glob("crates/**/*.rs")
        if GENERATED.match(path.read_text())
    }
    everything = {str(path.relative_to(ROOT)) for path in ROOT.glob("crates/**/*.rs")}
    assert {name for name in everything if re.match(excluded[1], name)} == written
