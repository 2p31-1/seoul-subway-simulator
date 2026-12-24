#!/usr/bin/env python3
"""앱에 운영사의 이름이 남지 않았는지 본다: check-names.py <앱 묶음이나 실행 파일> ...

실행 파일과 자료의 글자를 UTF-8과 UTF-16으로 찾고, gzip으로 묶은 자료는 풀어서 본다.
출처와 이용 조건을 적은 문서(licenses 폴더와 .md, LICENSE)는 회사 이름을 밝혀야 하므로 뺀다.
운영사의 이름을 새로 적어야 하면 port/operators.rs를 거친다. 인자 없이 부르면 저장소의 자료를 본다."""
import re, shutil, subprocess, sys, tempfile, zlib
from pathlib import Path

NAMES = ['서울교통공사', '서울메트로', '서울도시철도공사', '한국철도공사', '코레일', '인천교통공사', '네오트랜스',
         '남서울경전철', '용인경량전철', '의정부경량전철', '지티엑스에이운영', '메트로9호선', '메트로 9호선', '에스알 주식회사']
# "Seoul Metropolitan Government"는 회사의 이름이 아니다.
LATIN = [r'Seoul Metro(?!politan)', r'KORAIL', r'Korea Railroad Corporation', r'Incheon Transit Corporation',
         r'NeoTrans', r"A'REX", r'METRO 9\b']


def pattern(encoding):
    parts = [re.escape(name.encode(encoding)) for name in NAMES]
    if encoding == 'utf-8':
        parts += [p.encode() for p in LATIN]
    else:
        plain = [re.sub(r'\(.*?\)|\\b', '', p) for p in LATIN]
        parts += [re.escape(p.encode(encoding)) for p in plain]
    return re.compile(b'|'.join(parts), re.I)


PATTERNS = {e: pattern(e) for e in ('utf-8', 'utf-16-le')}


def exempt(path):
    return path.suffix == '.md' or path.name == 'LICENSE' or 'licenses' in path.parts


def contents(path):
    """파일과, 그 안에 묶인 자료."""
    data = path.read_bytes()
    if data[:4] in (b'\xcf\xfa\xed\xfe', b'\xca\xfe\xba\xbe'):
        # 배포본처럼 기호를 뗀다. 함수의 이름은 앱에 남지 않는다.
        with tempfile.TemporaryDirectory() as folder:
            copy = Path(shutil.copy(path, folder))
            subprocess.run(['strip', '-S', '-x', copy], check=True, capture_output=True)
            data = copy.read_bytes()
    yield '', data
    # 실행 파일에도 gzip이 여럿 들어 있다.
    at = data.find(b'\x1f\x8b\x08')
    while at >= 0:
        try:
            yield f'+{at}', zlib.decompressobj(31).decompress(data[at:])
        except zlib.error:
            pass
        at = data.find(b'\x1f\x8b\x08', at + 1)


def main(paths):
    here = Path(__file__).resolve().parents[3]
    paths = [Path(p) for p in paths] or [here / 'native/assets', here / 'native/metal/src/port/data', here / 'native/metal/src/ui/native']
    files = sorted({f for p in paths for f in ([p] if p.is_file() else p.rglob('*')) if f.is_file() and not f.is_symlink()})
    if not files:
        sys.exit('볼 파일이 없습니다.')
    found = 0
    for file in files:
        if file.suffix == '.railmarks':
            print(f'{file}: 프리셋은 앱에 넣지 않습니다.')
            found += 1
        if exempt(file):
            continue
        for part, data in contents(file):
            for encoding, names in PATTERNS.items():
                for m in names.finditer(data):
                    around = data[max(0, m.start() - 24):m.end() + 24].decode(encoding, 'replace')
                    print(f'{file}{part}: {m.group().decode(encoding)}  …{around!r}…')
                    found += 1
    print(f'파일 {len(files)}개, 남은 이름 {found}개')
    sys.exit(found > 0)


if __name__ == '__main__':
    main(sys.argv[1:])
