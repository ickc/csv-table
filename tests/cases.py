"""The cases: each document of tests/cases through the filter, to each format,
against what is kept beside it.

    python3 tests/cases.py             # compare
    python3 tests/cases.py --update    # keep what comes out now; read the diff

A line `<!-- pandoc: ARGUMENTS -->` that starts a document adds arguments;
PANCLUDE in them is panclude.lua, at the commit below. What the filter warns
of is kept too, at the end.
"""

import argparse
import concurrent.futures
import difflib
import os
import pathlib
import shlex
import subprocess
import sys
import urllib.request

HERE = pathlib.Path(__file__).resolve().parent
FORMATS = {"native": "native", "html": "html"}
PANCLUDE = "ba9916b5b05d78adb64f239ae4e838d2cc2b2336"


def panclude():
    """panclude.lua: the one PANCLUDE names, or the pinned one, fetched once."""
    if given := os.environ.get("PANCLUDE"):
        return pathlib.Path(given).resolve()
    kept = HERE.parent / "target" / f"panclude-{PANCLUDE[:12]}.lua"
    if not kept.exists():
        url = f"https://raw.githubusercontent.com/ickc/panclude/{PANCLUDE}/panclude.lua"
        with urllib.request.urlopen(url, timeout=60) as answer:
            text = answer.read()
        kept.parent.mkdir(exist_ok=True)
        kept.write_bytes(text)
    return kept


def run(source, to, program, lua):
    text = source.read_text(encoding="utf-8")
    more = []
    if text.startswith("<!-- pandoc:"):
        # (taken out: YAML has to come first)
        first, _, text = text.partition("\n")
        more = [str(lua) if arg == "PANCLUDE" else arg for arg in shlex.split(first[12:-3])]
    args = ["pandoc", "-t", to, "--wrap=none", "--syntax-highlighting=none",
            *more, "-F", str(program)]
    done = subprocess.run(args, capture_output=True, text=True, encoding="utf-8", input=text, cwd=source.parent)
    if done.returncode:
        return f"pandoc failed ({done.returncode}): {done.stderr}"
    return done.stdout + "".join(f"%% {line}\n" for line in done.stderr.splitlines())


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--update", action="store_true")
    parser.add_argument("--bin", type=pathlib.Path, default=HERE.parent / "target/debug")
    args = parser.parse_args()
    program = args.bin.resolve() / ("csv-table.exe" if sys.platform == "win32" else "csv-table")
    lua = panclude()
    jobs = []
    for source in sorted((HERE / "cases").glob("*.md")):
        for to, extension in FORMATS.items():
            jobs.append((source, to, source.with_suffix(f".{extension}")))
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        got = list(pool.map(lambda job: run(job[0], job[1], program, lua), jobs))
    bad = 0
    for (_, _, kept), text in zip(jobs, got):
        want = kept.read_text(encoding="utf-8") if kept.exists() else ""
        if text == want:
            continue
        bad += 1
        if args.update:
            kept.write_text(text, encoding="utf-8", newline="\n")
        else:
            sys.stdout.writelines(difflib.unified_diff(
                want.splitlines(True), text.splitlines(True), str(kept.relative_to(HERE)), "now"))
    print(f"{len(jobs) - bad} of {len(jobs)} as kept" + (f"; {bad} updated" if args.update else ""))
    return not jobs or (bad and not args.update)


if __name__ == "__main__":
    sys.exit(main())
