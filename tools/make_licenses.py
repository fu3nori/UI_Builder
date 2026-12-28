"""exe に組み込まれるライブラリとフォントのライセンス一覧を作る。

使い方: python tools/make_licenses.py   (依存ライブラリを変えたら実行し直す)
"""
import html
import json
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TARGET = "x86_64-pc-windows-msvc"
NAMES = re.compile(r"^(licen[sc]e|copying|copyright|notice|unlicense|ofl|ufl)|licen[sc]e", re.I)


def cargo(*args):
    return subprocess.run(["cargo", *args], cwd=ROOT, check=True, capture_output=True, encoding="utf-8").stdout


def read(path):
    text = path.read_text(encoding="utf-8-sig", errors="replace")
    return "\n".join(line.rstrip() for line in text.splitlines()).strip("\n")


def rust_std():
    """Rust 標準ライブラリに付属する公式の著作権文書をテキストにする"""
    root = subprocess.run(["rustc", "--print", "sysroot"], check=True, capture_output=True, encoding="utf-8").stdout
    page = read(Path(root.strip()) / "share/doc/rust/COPYRIGHT-library.html")
    page = re.sub(r"(?s)<(style|script|title).*?</\1>", "", page)
    page = html.unescape(re.sub(r"<[^>]+>", "", page))
    return re.sub(r"\n\s*\n+", "\n\n", page).strip("\n")


def is_license(path, base):
    rel = path.relative_to(base)
    if not path.is_file() or rel.parts[0] in ("tests", "target"):
        return False
    if "fonts" in rel.parts and path.suffix == ".txt":
        return True
    return bool(NAMES.search(path.name)) and path.suffix.lower() in ("", ".txt", ".md")


def main():
    # ビルド時だけ使うもの（build-dependencies と手続きマクロ）は exe に入らないので除く
    tree = cargo("tree", "--locked", "--target", TARGET, "-e", "normal,no-proc-macro", "--prefix", "none", "-f", "{p}")
    used = {tuple(line.split()[:2]) for line in tree.splitlines() if line.strip()}
    meta = json.loads(cargo("metadata", "--locked", "--format-version", "1", "--filter-platform", TARGET))
    crates = [p for p in meta["packages"] if (p["name"], "v" + p["version"]) in used and p["source"]]
    crates.sort(key=lambda p: (p["name"].lower(), p["version"]))

    texts, missing = {}, []
    for p in crates:
        base = Path(p["manifest_path"]).parent
        files = sorted(f for f in base.rglob("*") if is_license(f, base))
        if not files:
            missing.append(p)
        for f in files:
            rel = f.relative_to(base).as_posix()
            texts.setdefault(read(f), []).append(f"{p['name']} {p['version']} ({rel})")

    # 文書が同梱されていないものには、宣言されているライセンスの標準全文を対応付ける
    marks = {"Apache-2.0": "END OF TERMS AND CONDITIONS", "BSL-1.0": "Boost Software License - Version 1.0"}
    chosen = {}
    for p in missing:
        lic = next((k for k in marks if k in p["license"]), None)
        if not lic:
            raise SystemExit(f"{p['name']} のライセンス文を手動で用意してください: {p['license']}")
        full = max((t for t in texts if marks[lic] in t), key=lambda t: len(texts[t]))
        texts[full].append(f"{p['name']} {p['version']} (used under {lic})")
        chosen[p["name"]] = lic
    texts[rust_std()] = ["The Rust Standard Library"]

    bar = "=" * 78
    out = [
        "UI Builder - Third-party licenses / 組み込みソフトウェアのライセンス一覧", "",
        "UI Builder 本体のライセンスは LICENSE.txt を参照してください。",
        "このファイルは、UI Builder に組み込まれている第三者のソフトウェアとフォントの",
        "ライセンスをまとめたものです。", "", bar, "Rust libraries (crates)", bar, "",
    ]
    for p in crates:
        out.append(f"{p['name']} {p['version']}  [{p['license'] or 'see license file'}]")
        if p.get("repository"):
            out.append(f"    {p['repository']}")
        if p in missing:
            out.append(f"    Authors: {', '.join(p['authors']) or 'see repository'} (used under {chosen[p['name']]})")
    for text, users in texts.items():
        out += ["", bar, *users, bar, "", text]
    dest = ROOT / "THIRD_PARTY_LICENSES.txt"
    # メモ帳でも文字化けしないよう BOM 付き・CRLF にする
    dest.write_bytes(("\n".join(out) + "\n").replace("\n", "\r\n").encode("utf-8-sig"))
    print(f"{len(crates)} crates, {len(texts)} license texts, {dest.stat().st_size} bytes")


if __name__ == "__main__":
    main()
