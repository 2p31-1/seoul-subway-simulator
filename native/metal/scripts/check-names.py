#!/usr/bin/env python3
"""앱에 운영사의 이름이 남지 않았는지 본다: check-names.py <앱 묶음이나 실행 파일> ...

실행 파일과 자료의 글자를 UTF-8과 UTF-16으로 찾고, gzip으로 묶은 자료는 풀어서 본다.
출처와 이용 조건을 적은 문서(licenses 폴더와 .md, LICENSE)는 회사 이름을 밝혀야 하므로 뺀다.
운영사의 이름을 새로 적어야 하면 port/operators.rs를 거친다. 인자 없이 부르면 저장소의 자료를 본다."""
import re, shutil, subprocess, sys, tempfile, zlib
from pathlib import Path

NAMES = ['서울교통공사', '서울메트로', '서울도시철도공사', '한국철도공사', '코레일', '인천교통공사', '네오트랜스',
         '남서울경전철', '용인경량전철', '의정부경량전철', '지티엑스에이운영', '메트로9호선', '메트로 9호선', '에스알 주식회사',
         '골드라인', '에버라인', '02-2656-0009', '1544-4009', '1599-7788',
         # 거리의 간판. port/operators.rs의 sign을 거친다.
         '스타벅스', '이디야', '투썸', '파리바게뜨', '뚜레쥬르', '빽다방', '던킨']
# "Seoul Metropolitan Government"는 회사의 이름이 아니다.
LATIN = [r'Seoul Metro(?!politan)', r'KORAIL', r'Korea Railroad Corporation', r'Incheon Transit Corporation',
         r'NeoTrans', r"A'REX", r'A’REX', r'METRO 9\b', r'METRO9\b',
         r'STARBUCKS', r'TWOSOME', r'TERAROSA', r'7-ELEVEN', r'ENTER6']
# 노선에 지어 붙인 이름. 재질의 이름(goldline-…)과 가르려고 대소문자까지 맞을 때만 센다.
EXACT = ['Goldline', 'GOLDLINE', 'EverLine', 'EVERLINE', 'U Line', 'U LINE', 'U-Line', 'AREX']


def pattern(encoding):
    """(먼저 찾을 소문자 글, 그 자리에 맞춰 볼 식)의 목록. 대소문자를 가리지 않는 식 하나로 큰 파일을 훑으면 몇 분이 걸린다."""
    out = [(name.encode(encoding), None) for name in NAMES]
    for name in LATIN:
        plain = re.sub(r'\(.*?\)|\\b', '', name).lower()
        out.append((plain.encode(encoding), re.compile(name.encode(), re.I) if encoding == 'utf-8' else None))
    out += [(name.lower().encode(encoding), re.compile(re.escape(name.encode(encoding)))) for name in EXACT]
    return out


PATTERNS = {e: pattern(e) for e in ('utf-8', 'utf-16-le')}


def find(data):
    """남은 이름의 (자리, 길이, 부호화)."""
    low = data.lower()
    for encoding, names in PATTERNS.items():
        for name, rule in names:
            at = low.find(name)
            while at >= 0:
                if rule is None or rule.match(data, at):
                    yield at, len(name), encoding
                at = low.find(name, at + 1)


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
    view = memoryview(data)
    at = data.find(b'\x1f\x8b\x08')
    while at >= 0:
        try:
            yield f'+{at}', zlib.decompressobj(31).decompress(view[at:])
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
            for at, long, encoding in find(data):
                around = data[max(0, at - 24):at + long + 24].decode(encoding, 'replace')
                print(f'{file}{part}: {data[at:at + long].decode(encoding)}  …{around!r}…')
                found += 1
    print(f'파일 {len(files)}개, 남은 이름 {found}개')
    sys.exit(found > 0)


if __name__ == '__main__':
    main(sys.argv[1:])
