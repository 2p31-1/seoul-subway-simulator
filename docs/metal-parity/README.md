# Metal판의 구현 문서

macOS와 iOS 앱(`native/`)의 구조, 시험, 측정 결과를 적은 문서의 목록이다. 앱은 [웹판](https://github.com/2p31-1/seoul-subway-simulator/tree/feature/web)의 코드를 Rust로 옮겨 시작했고, 지금은 실제 역과 열차의 사진에 맞춰 고친다.

문서와 코드의 주석에 나오는 `src/…`, `js/…`와 웹판의 `tests/…`, `scripts/…` 경로는 이 가지에 없다. 웹판은 `feature/web` 가지에 있고, 앱을 옮길 때 기준으로 삼은 마지막 판과 비교 도구는 커밋 `eefe6a58a`에 있다. 문서에 적힌 비교 결과는 그때의 기록이다.

## 검사

```sh
cd native/metal
cargo test --release --locked --target-dir target
./scripts/check.sh
```

## 문서

- 현황: [작업 현황](status.md), [시험이 확인하는 것](test-coverage.md)
- 캡처와 측정: [화면 캡처와 포즈](harness.md), [단계별 성능 측정](perf-native.md), [메모리](memory.md)
- 화면과 소리: [화면 UI와 캔버스](native-ui.md), [터치 조작계](touch-ui.md), [음향](audio.md), [iOS 장면과 화면](ios-scene.md)
- 렌더러: [장면을 그리는 경로](native-renderer.md), [셰이더 번역](web-shaders.md), [장면 묶음 형식](scn-format.md)
- 옮긴 원칙과 대조 시험: [이식 방법](rust-port.md), [장면 조립](world-port.md), [운행과 앱](port-game.md), [운행 규칙](operations.md), [탈선 연출](derailment.md), [자막과 계속하기](saved-ride.md)
- 장면
  - 선로: [선로](port-track.md), [전차선](port-catenary.md), [교량과 터널](port-bridges.md), [선로변과 신호](port-wayside.md), [복잡한 구내와 차량기지](yards.md), [국철 구간의 신호기](rail-signals.md)
  - 역: [공통 역사](station-port.md), [표지](station-signs.md), [용산·서부](port-west.md), [광역·공항 노선](port-station-lines.md), [동부·2호선과 한강공원](port-station-east.md)
  - 도시와 지형: [건물과 원경](port-city.md), [동네](town.md), [도로](port-roads.md), [교차로와 도로 밑의 땅](road-junctions.md), [지형](port-terrain.md), [거리와 보행자](port-street.md), [식재](port-flora.md), [자연물](nature.md), [소품과 도로 차량](props.md)
  - 차량과 승객: [차체와 객실](rust-port-train.md), [운전실](rust-port-cab.md), [와이퍼와 앞유리](cabin.md), [승객](passengers.md), [재질과 빛](look.md)
- [운영사의 이름과 마크, 프리셋 파일](operators.md), [App Store 설명에 넣을 말](app-store.md)
- [배포](release.md), [데이터팩의 배포 방식과 형식](data-packs.md)
