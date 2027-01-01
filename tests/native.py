"""The filter beside pandoc's own readers (SPEC.md, section 5): data that they
read, through both, has to be the same table.

    python3 tests/native.py [FILE.csv ...]    # these files too
"""

import argparse
import json
import pathlib
import random
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
VERSION = [1, 23, 1]
BLANK = ("Space", "LineBreak")
FIXED = {
    "csv": [
        "a,b\n1,2\n", "a,b\r\n1,2", "a\n", "a,b\n1\n,2\n", 'a,b\n"x\ny",z\n', 'a,b\n"say ""x""",\n',
        "a,b\n*x*,$y$ ...\n", "a,b\n x  y , z\n", 'a,b\n1, "x,y"\n', "a,b\nx\u00a0y,p\tq\n", "é,日本\n🎉,'\"'\n",
    ],
    "tsv": ["a\tb\n1\t2\n", 'a\tb\n"x\t2"\n', "a\tb\n1\n1\t2\n", "a\tb\n\t\n"],
}


def made_up(rng, delimiter):
    """Rows no longer than the first: what pandoc's reader keeps whole."""
    parts = ["a", "b c", "1", "  ", "é", "*", "-", "'"]
    quoted = delimiter == ","
    if quoted:
        parts += [",", '"', "\n", "\n\n"]

    def cell(filled=False):
        text = "".join(rng.choices(parts, k=rng.randint(int(filled), 4)))
        if quoted and (any(c in text for c in ',"\n') or (filled and not text.strip()) or rng.random() < 0.2):
            return '"' + text.replace('"', '""') + '"'
        return text if text.strip() or not filled else "x"

    width = rng.randint(1, 4)
    rows = []
    for i in range(rng.randint(1, 5)):
        count = width if i == 0 else rng.randint(1, width)
        rows.append(delimiter.join(cell(filled=j == 0) for j in range(count)))
    return "\n".join(rows) + "\n"


def trimmed(x):
    """Without the spaces and line breaks at the two ends of a cell, which the
    filter takes off."""
    if isinstance(x, list):
        return [z for z in map(trimmed, x) if z is not None or x == [None, []]]
    if not isinstance(x, dict):
        return x
    if x["t"] != "Plain":
        return {k: trimmed(v) for k, v in x.items()}
    inlines = list(x["c"])
    while inlines and inlines[0]["t"] in BLANK:
        del inlines[0]
    while inlines and inlines[-1]["t"] in BLANK:
        del inlines[-1]
    return {"t": "Plain", "c": inlines} if inlines else None


def native(reader, text):
    done = subprocess.run(["pandoc", "-f", reader, "-t", "json"], input=text.encode(), capture_output=True)
    return json.loads(done.stdout)["blocks"] if done.returncode == 0 else None


def ours(program, reader, texts):
    attributes = [["aligns", "d"]] + ([["delimiter", "tab"]] if reader == "tsv" else [])
    blocks = [{"t": "CodeBlock", "c": [["", ["csv-table"], attributes], text]} for text in texts]
    doc = json.dumps({"pandoc-api-version": VERSION, "meta": {}, "blocks": blocks})
    done = subprocess.run([program, "html"], input=doc.encode(), capture_output=True, check=True)
    return json.loads(done.stdout)["blocks"]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("files", nargs="*", type=pathlib.Path)
    parser.add_argument("--bin", type=pathlib.Path, default=HERE.parent / "target/debug")
    args = parser.parse_args()
    program = str(args.bin.resolve() / ("csv-table.exe" if sys.platform == "win32" else "csv-table"))
    rng = random.Random(4180)
    data = {reader: [*texts, *(made_up(rng, d) for _ in range(40))]
            for (reader, texts), d in zip(FIXED.items(), ",\t")}
    data["csv"] += [path.read_text(encoding="utf-8-sig") for path in args.files]
    same = unread = bad = 0
    for reader, texts in data.items():
        for text, table in zip(texts, ours(program, reader, texts)):
            want = native(reader, text)
            if want is None:
                unread += 1
            elif trimmed(want) == trimmed([table]):
                same += 1
            else:
                bad += 1
                print(f"{reader}: {text!r}\n  pandoc: {json.dumps(want)}\n  filter: {json.dumps(table)}")
    print(f"{same} the same, {bad} not, {unread} that pandoc's reader does not read")
    return bool(bad) or same < 50


if __name__ == "__main__":
    sys.exit(main())
