#!/usr/bin/env python3
"""앱이 Metal에 넘기는 셰이더를 iOS와 macOS용으로 미리 컴파일해 본다.

앱은 셰이더를 기기에서 소스로 컴파일한다. 같은 판의 Metal 언어라도 iOS와 macOS에서 되는 기능이 달라,
Mac이나 시뮬레이터에서 잘 돌아도 iPhone에서만 실패할 수 있다. Xcode의 Metal Toolchain이 필요하다
(xcodebuild -downloadComponent MetalToolchain).

이어서 파이프라인마다 iPhone의 GPU용 코드까지 만들어 본다. 기기에서 파이프라인을 만들 때의 마지막 단계에
해당한다. 도구에 든 GPU만 되고, 기기의 iOS에 든 컴파일러와 판이 다를 수 있다.

    python3 scripts/check-msl.py                    # 앱이 쓰는 판
    python3 scripts/check-msl.py ios-metal2.2 ...   # 다른 판을 시험할 때
"""
import concurrent.futures
import hashlib
import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
# 무게중심 좌표가 되는 가장 오래된 iPhone GPU(A14)와 도구에 든 가장 새것(A17 Pro).
GPUS = ["applegpu_g13p", "applegpu_g16p"]
# 그보다 오래된 iPhone GPU(A12, A13)는 무게중심 좌표 없이 번역한 셰이더를 쓴다.
OLD_GPUS = ["applegpu_g11p", "applegpu_g12p"]
EXTRA = ["src/ui/glass.wgsl", "src/app/screen.wgsl"]


def limits():
    """앱이 정한 상한. NEWEST에는 iOS, macOS의 차례로 적혀 있다. PLAIN은 무게중심 좌표를 읽지 않는 셰이더의 것이다."""
    text = (ROOT / "src/render/web/msl.rs").read_text()
    versions = {name: [".".join(v) for v in re.findall(r"(\d) << 16 \| (\d)", value)]
                for name, value in re.findall(r"^const (NEWEST|PLAIN): usize = (.*)$", text, re.M)}
    ios, mac = versions["NEWEST"]
    [plain] = versions["PLAIN"]
    return [f"ios-metal{ios}", f"macos-metal{mac}"], f"ios-metal{plain}"


def dump(*args):
    subprocess.run(
        ["cargo", "run", "--release", "--locked", "--target-dir", "target", "-p", "seoul-render", "--example", "dump-msl", "--",
         *args], cwd=ROOT, check=True)


def compile_one(item):
    standard, path = item
    sdk = "iphoneos" if standard.startswith("ios") else "macosx"
    target = "air64-apple-ios17.0" if sdk == "iphoneos" else "air64-apple-macos14.0"
    # wgpu가 켜는 설정과 같게 한다.
    command = ["xcrun", "-sdk", sdk, "metal", "-target", target, f"-std={standard}", "-fpreserve-invariance",
               "-w", "-c", str(path), "-o", os.devnull]
    result = subprocess.run(command, capture_output=True, text=True)
    return standard, path.name, result.returncode, result.stderr


def words(name):
    return "".join(w.capitalize() for w in name.split("-"))


def script(state):
    """wgpu가 MTLRenderPipelineDescriptor에 적는 것 가운데 코드에 영향을 주는 것."""
    pipeline = {"vertex_function": "alias:vertex#main_", "input_primitive_topology": "Triangle",
                "raster_sample_count": state["samples"]}
    if state["fragment"]:
        pipeline["fragment_function"] = "alias:fragment#main_"
    if state["depth"]:
        pipeline["depth_attachment_pixel_format"] = "Depth32Float"
    if state["color"]:
        color = {"pixel_format": {"rgba16float": "RGBA16Float", "rg16float": "RG16Float", "rgba8unorm": "RGBA8Unorm"}[state["color"]]}
        assert state["writes"] == 15
        if state["blend"]:
            color["blending_enabled"] = True
            for ours, theirs in [("color", "rgb"), ("alpha", "alpha")]:
                blend = state["blend"][ours]
                color[f"{theirs}_blend_operation"] = words(blend["operation"])
                for side, key in [("source", "srcFactor"), ("destination", "dstFactor")]:
                    factor = words(blend[key]).replace("Src", "Source").replace("Dst", "Destination")
                    color[f"{side}_{theirs}_blend_factor"] = factor
        pipeline["color_attachments"] = [color]
    return pipeline


def translate_one(item):
    """셰이더 둘을 iOS용으로 컴파일하고 GPU마다 코드를 만든다."""
    folder, number, state, newest, plain, gpus = item
    stages = ["vertex", "fragment"] if state["fragment"] else ["vertex"]
    sources = {s: folder / f"{number}.{s}.metal" for s in stages}
    # 앱은 한쪽이라도 무게중심 좌표를 읽으면 둘 다 새 판으로 만든다.
    standard = newest if any("barycentric_coord" in p.read_text() for p in sources.values()) else plain
    with tempfile.TemporaryDirectory() as work:
        work = pathlib.Path(work)
        for stage, source in sources.items():
            command = ["xcrun", "-sdk", "iphoneos", "metal", "-target", "air64-apple-ios17.0", f"-std={standard}",
                       "-fpreserve-invariance", "-w", str(source), "-o", str(work / f"{stage}.metallib")]
            result = subprocess.run(command, capture_output=True, text=True)
            if result.returncode:
                return number, [(gpu, result.stderr) for gpu in gpus]
        libraries = [{"label": s, "path": str(work / f"{s}.metallib")} for s in stages]
        (work / "a.mtlp-json").write_text(json.dumps(
            {"libraries": {"paths": libraries}, "pipelines": {"render_pipelines": [script(state)]}}))
        failed = []
        for gpu in gpus:
            out = work / f"{gpu}.metallib"
            command = ["xcrun", "-sdk", "iphoneos", "metal-tt", "-arch", gpu, "-platform_version", "ios", "17.0", "27.0",
                       str(work / "vertex.metallib"), str(work / "a.mtlp-json"), "-o", str(out)]
            result = subprocess.run(command, capture_output=True, text=True)
            if result.returncode or not out.exists():
                failed.append((gpu, result.stderr))
        return number, failed


def translate(folder, newest, plain, gpus):
    """같은 셰이더와 상태는 한 번만 만든다. 실패한 수를 돌려준다."""
    unique = {}
    for path in sorted(folder.glob("*.json")):
        state = json.loads(path.read_text())
        sources = [p.read_bytes() for p in sorted(folder.glob(f"{path.stem}.*.metal"))]
        key = hashlib.sha256(b"\0".join([*sources, json.dumps(script(state)).encode()])).digest()
        unique.setdefault(key, (folder, path.stem, state, newest, plain, gpus))
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        results = list(pool.map(translate_one, unique.values()))
    for gpu in gpus:
        bad = [(n, text) for n, failed in results for g, text in failed if g == gpu]
        print(f"{gpu}: 파이프라인 {len(results)}개 중 {len(bad)}개 실패")
        for number, text in bad[:5]:
            print(f"  {number}: {text.strip()[:400]}")
    return sum(bool(failed) for _, failed in results) if results else 1


def main():
    standards, plain = (sys.argv[1:], None) if sys.argv[1:] else limits()
    with tempfile.TemporaryDirectory() as folder:
        dump("all", folder, *EXTRA)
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
        broken = 0
        if plain:
            broken = translate(pathlib.Path(folder), standards[0], plain, GPUS)
            with tempfile.TemporaryDirectory() as old:
                dump("old", old)
                assert not any("barycentric_coord" in p.read_text() for p in pathlib.Path(old).glob("*.metal"))
                broken += translate(pathlib.Path(old), plain, plain, OLD_GPUS)
    sys.exit(bool(failed or broken) or not files)


if __name__ == "__main__":
    main()
