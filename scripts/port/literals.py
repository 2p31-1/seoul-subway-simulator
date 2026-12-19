#!/usr/bin/env python3
"""웹 모듈과 Rust 이식의 숫자·문자열 리터럴을 나온 순서대로 맞춰 다른 곳을 보인다.

    python3 scripts/port/literals.py [--rust <port 폴더>] [--strings] src/train/cab.ts ...

치수·색·좌표를 잘못 옮긴 곳을 찾는 정적 검사다. 0, 1, 2처럼 언어 관용구에서
늘고 주는 값은 빼고 비교한다. 순서를 바꾼 코드도 나오므로 결과는 사람이 읽는다.
계산 순서나 좌표 부호는 보지 않는다. 그것은 모듈별 대조 시험이 맡는다.
"""
import argparse
import collections
import difflib
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
TOKEN = re.compile(
    r"//[^\n]*|/\*.*?\*/"
    r"|(?P<template>`(?:\\.|[^`\\])*`)"
    r"|(?P<raw>\br(?P<hash>#*)\".*?\"(?P=hash))"
    r"|(?P<string>\"(?:\\.|[^\"\\])*\"|'(?:\\.|[^'\\\n])*')"
    r"|(?P<word>[A-Za-z_$][\w$]*)"
    r"|(?P<number>0x[0-9a-fA-F_]+|(?:\d[\d_]*(?:\.(?!\.)\d*)?|\.\d+)(?:[eE][+-]?\d+)?)(?:f64|f32|[iu](?:8|16|32|64|size))?",
    re.S,
)
LIFETIME = re.compile(r"'(?=[a-z_]+\b(?!'))")
TRIVIAL = {0.0, 1.0, 2.0}


def tokens(path, rust):
    text = path.read_text()
    if rust:
        # `0..16`의 `.16`을 소수로 읽지 않게 한다. Rust에는 `.5` 꼴이 없다.
        text = re.sub(r"\.\.(?==?[\d(])", " .. ", text)
        text = re.split(r"\n#\[cfg\(test\)\]\s*\nmod tests", text)[0]
        text = LIFETIME.sub(" ", text)
        # 튜플 필드 `p.0`은 수가 아니다.
        text = re.sub(r"(\b[A-Za-z_]\w*|[)\]])\.\d+\b", r"\1", text)
    numbers, strings = [], []
    for m in TOKEN.finditer(text):
        line = text.count("\n", 0, m.start()) + 1
        if m["number"]:
            raw = m["number"].replace("_", "")
            value = float(int(raw, 16)) if raw.startswith("0x") else float(raw)
            if value not in TRIVIAL:
                numbers.append((value, line))
        elif m["string"] or m["raw"] or m["template"]:
            body = m["string"] or m["raw"] or m["template"]
            body = re.sub(r"^r?#*[\"'`]|[\"'`]#*$", "", body)
            # 틀 문자열의 끼움 자리는 두 언어의 표기가 달라 지운다.
            body = re.sub(r"\$\{[^}]*\}|\{[^}]*\}|\s+", " ", body).replace("\\", "").strip()
            if body:
                strings.append((body, line))
    return numbers, strings


def bag(name, a, b):
    count = 0
    for title, x, y in (("웹에만", a, b), ("Rust에만", b, a)):
        rest = collections.Counter(v for v, _ in y)
        left = []
        for value, line in x:
            if rest[value]:
                rest[value] -= 1
            else:
                left.append(f"{value:g}@{line}" if isinstance(value, float) else f"{value[:80]!r}@{line}")
        if left:
            print(f"  {name} {title}: {' '.join(left)[:1500]}")
        count += len(left)
    return count


def show(name, a, b):
    matcher = difflib.SequenceMatcher(None, [x[0] for x in a], [x[0] for x in b], autojunk=False)
    count = 0
    for op, i, j, k, l in matcher.get_opcodes():
        if op == "equal":
            continue
        count += 1
        left = " ".join(f"{v:g}" if isinstance(v, float) else repr(v) for v, _ in a[i:j])
        right = " ".join(f"{v:g}" if isinstance(v, float) else repr(v) for v, _ in b[k:l])
        at = (a[i][1] if i < len(a) else "끝", b[k][1] if k < len(b) else "끝")
        print(f"  {name} 웹 {at[0]}행 / Rust {at[1]}행: [{left[:300]}] -> [{right[:300]}]")
    return count


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--rust", type=pathlib.Path, default=ROOT / "native/metal/src/port")
    parser.add_argument("--bag", action="store_true", help="순서를 무시하고 개수가 다른 값만 보인다")
    parser.add_argument("--strings", action="store_true", help="문자열도 비교")
    parser.add_argument("files", nargs="+", type=pathlib.Path)
    args = parser.parse_args()
    for file in args.files:
        source = (ROOT / file).resolve()
        target = args.rust / source.relative_to(ROOT / "src").with_suffix(".rs")
        target = target.with_name(target.name.replace("-", "_"))
        if not target.exists() or len(target.read_text().splitlines()) < 5:
            print(f"{file}: 이식 없음")
            continue
        web, port = tokens(source, False), tokens(target, True)
        print(f"{file}: 수 {len(web[0])} / {len(port[0])}")
        compare = bag if args.bag else show
        count = compare("수", web[0], port[0])
        if args.strings:
            count += compare("글", web[1], port[1])
        print(f"  차이 {count}곳")


if __name__ == "__main__":
    main()
