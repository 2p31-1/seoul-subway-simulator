#!/usr/bin/env python3
"""앱이 Metal에 넘기는 셰이더를 iOS와 macOS용으로 미리 컴파일해 본다.

앱은 셰이더를 기기에서 소스로 컴파일한다. 같은 판의 Metal 언어라도 iOS와 macOS에서 되는 기능이 달라,
Mac이나 시뮬레이터에서 잘 돌아도 iPhone에서만 실패할 수 있다. Xcode의 Metal Toolchain이 필요하다
(xcodebuild -downloadComponent MetalToolchain).

    python3 scripts/check-msl.py                    # 앱이 쓰는 판
    python3 scripts/check-msl.py ios-metal2.2 ...   # 다른 판을 시험할 때
"""
import concurrent.futures
import hashlib
import os
import pathlib
import re
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
EXTRA = ["src/ui/glass.wgsl", "src/app/live.wgsl"]


def limits():
    """앱이 정한 상한. NEWEST에는 iOS, macOS의 차례로 적혀 있다. PLAIN은 무게중심 좌표를 읽지 않는 셰이더의 것이다."""
    text = (ROOT / "src/render/web/msl.rs").read_text()
    versions = {name: [".".join(v) for v in re.findall(r"(\d) << 16 \| (\d)", value)]
                for name, value in re.findall(r"^const (NEWEST|PLAIN): usize = (.*)$", text, re.M)}
    ios, mac = versions["NEWEST"]
    [plain] = versions["PLAIN"]
    return [f"ios-metal{ios}", f"macos-metal{mac}"], f"ios-metal{plain}"


def compile_one(item):
    standard, path = item
    sdk = "iphoneos" if standard.startswith("ios") else "macosx"
    target = "air64-apple-ios17.0" if sdk == "iphoneos" else "air64-apple-macos14.0"
    # wgpu가 켜는 설정과 같게 한다.
    command = ["xcrun", "-sdk", sdk, "metal", "-target", target, f"-std={standard}", "-fpreserve-invariance",
               "-w", "-c", str(path), "-o", os.devnull]
    result = subprocess.run(command, capture_output=True, text=True)
    return standard, path.name, result.returncode, result.stderr


def main():
    standards, plain = (sys.argv[1:], None) if sys.argv[1:] else limits()
    with tempfile.TemporaryDirectory() as folder:
        subprocess.run(
            ["cargo", "run", "--release", "--locked", "--target-dir", "target", "-p", "seoul-render", "--example", "dump-msl", "--",
             "all", folder, *EXTRA], cwd=ROOT, check=True)
        files = sorted(pathlib.Path(folder).glob("*.metal"))
        # 파이프라인마다 같은 소스가 되풀이된다.
        unique = list({hashlib.sha256(p.read_bytes()).digest(): p for p in files}.values())
        jobs = [(s, p) for s in standards for p in unique]
        if plain:
            jobs += [(plain, p) for p in unique if "barycentric_coord" not in p.read_text()]
            standards = [*standards, plain]
        with concurrent.futures.ThreadPoolExecutor(4) as pool:
            results = list(pool.map(compile_one, jobs))
        failed = [r for r in results if r[2]]
        for standard in standards:
            bad = [r for r in failed if r[0] == standard]
            print(f"{standard}: {sum(r[0] == standard for r in results)}개 중 {len(bad)}개 실패")
            reasons = {}
            for _, name, _, text in bad:
                errors = [l.split("error: ", 1)[1] for l in text.splitlines() if "error: " in l]
                reasons.setdefault(errors[0] if errors else text[:300], []).append(name)
            for reason, names in reasons.items():
                print(f"  {len(names)}개: {reason} (예: {names[0]})")
    sys.exit(bool(failed) or not files)


if __name__ == "__main__":
    main()
