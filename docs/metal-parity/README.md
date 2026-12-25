# 웹판과 Metal판 일치 작업

웹판(`src/`, three.js)을 기준으로 macOS Metal판(`native/metal/`, Rust·wgpu)의 화면과 기능을 같게 만드는 작업의 기준과 절차를 적는다. 웹판을 Metal판에 맞추지 않는다. 현재 두 판은 선형·주행 계산·노치 규칙을 공유하지만 차량, 역사, 풍경, 조명과 조작 화면은 따로 구현되어 있다.

## 방법

1. 같은 위치·시각·날씨·카메라를 [비교 도구](harness.md)로 양쪽에서 캡처한다. 기준 웹 화면은 커밋을 고정한 정적 배포본에서 얻는다.
2. 영역별 브랜치에서 고친다. 렌더러와 조명, 차량 외부와 운전실, 객실과 승객, 선로와 터널, 역사, 지형·건물·도로, 날씨, 조작 화면처럼 파일이 덜 겹치는 단위로 나눈다.
3. 고친 뒤 같은 포즈를 다시 캡처해 이전 Metal 화면, 웹 화면과 함께 눈으로 확인한다. 수치는 악화된 장면을 찾는 데 쓴다.
4. 통합 브랜치 `metal-parity`에 영역별로 병합한다.

가능하면 웹의 형상·배치·재질 계산을 빌드할 때 내보내거나 Rust로 옮긴다. 화면만 비슷하게 어림한 값은 해당 문서에 근사라고 적는다. 실측, 영상에서의 추정, 공용 모델의 구분은 웹판 자료의 표기를 그대로 따른다.

## 병합 절차

- 기능 단위로 커밋하고, 여러 영역이 만지는 `main.rs`, `app.rs`, `render.rs`, `scene.wgsl`, `Cargo.toml`은 연결부만 고친다. 새 기능은 새 모듈에 둔다.
- 병합 전 자기 브랜치에 통합 브랜치를 먼저 반영하고 아래 검사를 통과시킨다.
- 병합 후 `@core` 포즈를 이전 통합 결과와 비교한다. 담당 영역 밖의 장면이 나빠졌으면 원인을 확인한 뒤 진행한다.

```sh
cd native/metal
cargo test --release --locked --target-dir target
cargo build --release --locked --target-dir target
cd ../..
node scripts/parity/run.mjs --run after --before before @core
```

`native/core`를 바꾸면 WASM을 다시 만들고 `npm test`, `npm run build`도 실행한다.

## 일치로 판단하는 기준

| 항목 | 기준 |
| --- | --- |
| 카메라 | 공용 수식이 웹과 위치 0.05m, 방향 0.1° 이내. 지형 높이를 쓰는 드론·자유·비행은 지형 차이를 따로 적는다 |
| 구도 | 선로, 승강장, 건물, 구조물의 윤곽이 같은 화면 위치에 있다 |
| 색과 명암 | 주간·해질녘·야간·터널에서 명도와 색조가 같다. 유리, 금속, 발광 표시를 따로 확인한다 |
| 글자와 표시 | 행선지, 역명, 계기, 운전 안내의 문구와 값이 같다 |
| 기능 | 웹에 있는 화면과 조작이 Metal에도 있고 같은 결과를 낸다 |

Metal판이 사진을 근거로 웹과 다르게 만든 부분도 웹에 맞춘다. 바꾸기 전의 근거와 이유는 해당 영역 문서에 남긴다.

SSIM이나 ΔE가 얼마 이상이면 통과라는 단일 기준은 두지 않는다. 무늬가 많은 장면은 구조가 맞아도 점수가 낮고, 어두운 터널은 모형이 달라도 점수가 높다.

## 문서

- 현황: [회차별 지표와 남은 차이](status.md), [격차 목록](inventory.md), [이식 진행표](port-progress.md), [작업 구분](lanes.md)
- 비교와 측정: [비교 도구와 포즈](harness.md), [달리는 화면의 비교](motion.md), [성능](perf.md), [단계별 성능 측정](perf-native.md), [메모리](memory.md), [시험이 확인하는 것](test-coverage.md)
- 웹 코드를 앱 안에서 실행하는 경로: [운행과 화면](game.md), [장면 호스트](host.md), [장면 묶음 형식](scn-format.md), [셰이더 번역](web-shaders.md), [화면 UI](native-ui.md), [터치 조작계](touch-ui.md), [음향](audio.md), [iOS 장면](ios-scene.md)
- Rust 이식의 원칙과 대조 시험: [이식 방법](rust-port.md), [장면 조립](world-port.md), [렌더러](native-renderer.md), [운행과 앱](port-game.md), [운행 규칙](operations.md), [탈선 연출](derailment.md), [자막과 계속하기](saved-ride.md)
- 이식한 장면
  - 선로: [선로](port-track.md), [전차선](port-catenary.md), [교량과 터널](port-bridges.md), [선로변과 신호](port-wayside.md), [복잡한 구내와 차량기지](yards.md)
  - 소품: [거리와 선로변의 소품, 도로 차량](props.md)
  - 신호기: [국철 구간의 신호기](rail-signals.md)
  - 역: [공통 역사](station-port.md), [표지](station-signs.md), [용산·서부](port-west.md), [광역·공항 노선](port-station-lines.md), [동부·2호선과 한강공원](port-station-east.md)
  - 도시와 지형: [건물과 원경](port-city.md), [도로](port-roads.md), [교차로와 도로 밑의 땅](road-junctions.md), [지형](port-terrain.md), [거리와 보행자](port-street.md), [식재](port-flora.md)
  - 차량과 승객: [차체와 객실](rust-port-train.md), [운전실](rust-port-cab.md), [승객](passengers.md)
- 영역별 대조 기록: [재질](materials.md), [역 마감](station-finishes.md), [자연물](nature.md)
- [운영사의 이름과 마크, 프리셋 파일](operators.md), [App Store 설명에 넣을 말](app-store.md)
- [배포](release.md), [데이터팩의 배포 방식과 형식](data-packs.md)
