# 이식한 장면을 그리는 경로

`render/web`의 렌더러는 두 출처를 함께 그린다. 하나는 웹 장면 묶음(`.scn`, [scn-format.md](scn-format.md))이고 다른 하나는 이식한 Rust 장면(`seoul_port::model`)이다. 이식이 끝난 모듈부터 앞의 것을 뒤의 것으로 바꿔 간다.

## 넣는 법

```rust
renderer.surfaces(kit.clone());          // 장면을 열 때 한 번
let id = renderer.insert(model);         // SceneSink
renderer.set_transform(id, node, &local);
renderer.remove(id);
```

- `insert`는 모델을 통째로 받는다. 그 모델만 쓰는 형상의 정점과 색인, 모든 인스턴스를 버퍼 세 개에 이어 붙이고 그리기마다 시작 자리만 달리한다. 여러 모델이 같은 `Arc<Geometry>`를 쓰면 한 번만 올리고 함께 쓴다.
- 객차(`CoachVertex`)는 양자화한 40바이트를 그대로 올린다. `railFinish`는 셰이더에서 정수로 읽어 실수로 바꾼다.
- 재질의 변경은 `render()`가 프레임마다 `Surfaces::changed`로 읽는다. 값만 바뀌면 유니폼만, 구조가 바뀌면 파이프라인과 바인드 그룹을 다시 만든다.
- 재질 사진은 별도 스레드가 푼다. 다 풀 때까지는 빈 텍스처로 그리므로, 장면을 처음 열거나 화면을 찍을 때는 `settle()`로 기다린다. `loading()`은 남은 수다.
- 새 `.scn` 전체 묶음이 와도 넣은 모델은 남는다. 빼는 것은 부르는 쪽이 한다.

## 웹과 맞춘 규칙

- 패스마다 층 마스크(`camera.layers`), 마디와 그리기의 표시 여부, 거리(`Range`)로 고른다. `Range`의 중심은 월드 좌표이고, three.js의 `LOD`처럼 숨은 상태에서 시작한다.
- 불투명 물체는 재질이 만들어진 순서(`Surfaces::made`)로 묶는다. 장면을 연 뒤의 재질은 렌더러가 모델을 넣는 순서대로 순번을 받는다(`order_by_draws`). 그래서 실행마다 같고 웹과도 맞는다. 웹 묶음의 재질이 항상 앞에 온다. 웹에서 두 재질이 섞인 순서와 다를 수 있지만 깊이가 같은 면이 겹칠 때만 화면에 나타난다.
- 인스턴스 행렬의 마지막 행은 버퍼에 두지 않지만 셰이더에 상수로 적지 않는다. 상수로 적으면 Metal이 곱셈을 다시 묶어 정점 자리가 조금 달라지고, 물체의 외곽과 겹친 면에서 웹과 다른 화소가 장면마다 2만~13만 개 생긴다. 정점 읽기가 빈 성분에 채우는 1에서 값을 얻는다.
- 점은 정점 하나인 형상과 인스턴스로도 그릴 수 있다.

## 대조

렌더러는 앱과 떨어진 `seoul-render` 크레이트(`native/metal/src/render/web`)라 따로 빌드하고 실행할 수 있다.

```sh
node scripts/port/scene-base.mjs cab-k3-oksu <폴더>
cargo run --release -p seoul-render --features oracle -- --scene-port <폴더>/cab-k3-oksu
cargo run --release -p seoul-render -- --scene a.scn --capture a.png
```

웹 묶음 그대로의 화면과, 선로를 빼고 이식한 선로를 넣은 화면을 한 기기에서 그려 다른 화소를 센다. 모델을 지운 뒤 흔적이 남는지도 본다.

## 웹 묶음 없이 그리기

`frame.rs`의 `Renderer::frame(&Frame, output)`은 `RailWorld::render` 뒤의 시점, 조명, 날씨를 받아 한 프레임을 그린다. 패스는 웹과 같은 순서로 만든다: 역 반사 프로브(역이 바뀔 때만 여섯 면), 강 반사, CCTV, 본 화면. 하늘과 역사의 환경맵, 구름·강수·창의 물방울도 여기서 만든다.

```sh
cargo run --release -p seoul-render --example world -- K3 옥수 1 cab 결과.png
```

고친 셰이더의 원문은 세 곳에서 온다.

| 원문 | 만드는 때 |
|---|---|
| three.js 본문, 후처리, 환경맵 필터, 구름·비, 젖은 땅의 덧붙임 | 빌드 때 `scripts/web-shaders.mjs` |
| 재질마다 고친 것 | `render/web/shaders/programs.json`. `scripts/shader-table.mjs`로 만들고 `--check`로 웹과 같은지 본다 |
| 표에 없는 이름 | 함께 온 웹 묶음. 없으면 기본 재질로 그리고 이름을 남긴다 |

조립과 번역은 `seoul-shaders` 크레이트(`render/web/shaders`)가 한다. `seoul-render`의 빌드 스크립트가 같은 함수로 `warm.json`과 `warm-web.json`의 변형, 하늘·필터·후처리 셰이더를 미리 WGSL로 옮겨 압축해 넣고, 앱은 꺼내 쓴다(`ready.rs`). 목록에 없는 변형만 실행 중에 옮기며 그 수는 `seoul_render::TRANSLATED`다. 실행 중에 JavaScript는 쓰지 않는다.

## 셰이더를 미리 만들기

Metal은 처음 보는 셰이더를 오래 컴파일하고 다음부터 캐시에서 꺼낸다. 앱은 열자마자 목록의 변형을 다른 스레드에서 만들고, 만든 파이프라인은 처음 쓰는 프레임이 바로 꺼내 간다. 다른 화질의 변형은 그 뒤에 낮은 우선순위로 만들어 시스템 캐시에만 남긴다.

| 경로 | 부르는 것 | 목록 |
|---|---|---|
| 이식한 장면(`sim/native.rs`) | `warm()`, 첫 화면 뒤 `patient(false)` | `warm.json` |
| 웹 장면 묶음을 이어 그리는 창(`app/live.rs`, `host/ios_view.rs`) | `live()` 한 번 | `warm-web.json` |

정점 배치가 달라 두 목록은 따로 모은다. 첫 화면은 그 화면에 필요한 셰이더를 목록의 앞으로 당겨(`Warmer::fetch`) 그것만 기다리고, 나머지는 뒤에서 이어 만든다. 그 뒤에 목록에 없던 셰이더가 처음 나오면 다른 스레드에서 만들고, 준비될 때까지 그 그리기만 건너뛴다. 미룬 수는 `Stats::waiting`이고, `unfinished()`가 참이면 장면이 그대로여도 다시 그려야 한다. 빠진 물체가 있는 채로 찍은 역 반사 프로브는 준비된 뒤 한 번 다시 찍는다. 묶음 경로는 재질 사진도 다른 스레드에서 푼다. 캡처는 기본값대로 모두 기다린다.

그림자가 없는 재질은 두 화질의 셰이더 이름이 같다. 첫 화면이 앞으로 당기는 것은 지금 화질의 것뿐이고, 아직 꺼내 가지 않은 셰이더에 다른 화질의 것이 오면 파이프라인만 더한다. 미리 만들지 않아 그리다가 만든 파이프라인은 `Gpu::late()`로 센다. 재생의 `--trace`에서 `new` 열이 이 값이며 첫 화면 뒤에는 0이어야 한다.

`warm.json`에 빠진 것은 비교용 포즈와 주행을 모두 돌며 찾는다. 낮은 화질과 역 반사의 것은 앱이 목록에서 이끌어 내므로 빠진 것으로 세지 않는다. `--check`를 빼면 찾은 것을 목록에 더한다.

```sh
cargo build --release --locked --target-dir target --example shaders      # native/metal에서
node scripts/shader-scenes.mjs > /tmp/scenes.json                        # 이름을 주면 그 장면만
target/release/examples/shaders /tmp/scenes.json src/render/web/warm.json --check
```

장면의 재질, 그리는 면, 정점 배치를 바꾸거나 그런 변경을 병합하면 다시 점검한다.

### 갱구에서 멈추지 않기

땅속과 지상의 환경맵은 크기가 다르다. three.js는 크기를 셰이더 상수로 적으므로 그대로 옮기면 갱구에서 보이는 재질이 모두 새 셰이더가 된다. 여기서는 밉의 수를 유니폼 `web_envMapMaxLod`로 받아 변형이 늘지 않는다. 낮 하늘의 환경맵은 첫 화면에서 미리 걸러 둔다.

1호선 서울역에서 남영, 청량리에서 회기로 달리며 프레임마다 시간을 적는다.

```sh
seoul-metal --native --mute --hasty --pace --trace 결과.tsv --play scripts/play/native/portal.txt
seoul-metal --live --mute --hasty --pace --trace 결과.tsv --play scripts/play/portal.txt
```

`--hasty`는 창과 같이 셰이더를 기다리지 않고, `--pace`는 실제 시간보다 빨리 돌지 않는다. 셰이더 캐시는 번들 ID마다 따로라, 첫 설치는 새 ID로 감싼 사본으로 흉내 낸다.

`warm.json`은 이식한 장면을 그리며 모은다(`scripts/play/native/warm.txt`). `warm-web.json`은 `scripts/play/warm.txt`로 모은다. 셰이더나 조명의 개수, 정점 배치를 바꾸면 다시 모아야 한다. 어긋나도 그림은 같고 그 변형만 늦게 만들어진다.

```sh
cargo run --release -p seoul-render --example world -- K1 용산 1 exterior 결과.png 0 12:00 rain --warm
```

### 첫 설치의 첫 화면

빈 캐시에서 첫 화면을 늦추는 것은 MSL 소스 컴파일이고, 그 시간은 소스의 길이보다 언어의 판에 달려 있다. wgpu는 OS가 아는 가장 새 판으로 컴파일하는데, 새 판의 표준 헤더는 텍스처 형을 푸는 데만 셰이더마다 수백 ms를 쓴다. 같은 소스의 평균(부하 약 200, 세 번 중 가장 짧은 값):

| 판 | 2.2 | 2.4 | 3.0 | 3.2 | 4.0 |
|---|---|---|---|---|---|
| 조각 셰이더 | 84 ms | 122 ms | 144 ms | 298 ms | 334 ms |
| 정점 셰이더 | 32 ms | 51 ms | 63 ms | 80 ms | 83 ms |

`msl.rs`가 판의 상한을 macOS는 2.2, iOS는 2.3으로 둔다. wgpu에 이 설정이 없어 `MTLCompileOptions`가 판을 받는 메서드를 바꿔 건다. 그 뒤에 생긴 기능을 셰이더에 쓰려면 상한을 함께 올려야 한다. 2.3은 2.2보다 소스 컴파일이 길다(부하 약 150의 Mac에서 조각 72 → 101 ms, 정점 33 → 49 ms). 그래서 iOS에서도 무게중심 좌표를 읽지 않는 셰이더는 2.2로 만든다(`msl::plain`). 따로 적지 않은 셰이더는 iOS의 상한 2.3을 쓴다.

이 나눔의 이득은 무게중심 좌표가 없는 기기(A13 이하와 시뮬레이터)에서만 확인됐다. 조용한 기계에서 세 조합을 번갈아 네 번씩 잰 첫 화면의 중앙값(최소~최대):

| 새로 설치한 첫 화면 | 모두 2.2 | 모두 2.3 | 나눔 |
|---|---|---|---|
| Mac(M2 Pro, 무게중심 좌표 있음) | 1.59초(1.55~1.62) | 1.93초(1.86~1.97) | 1.93초(1.79~2.03) |
| iPhone 17 Pro 시뮬레이터(없음) | 나눔과 같음 | 4.41초(4.34~4.79) | 3.94초(3.56~4.05) |

Mac의 2.3은 실기기를 짐작하려고 임시로 건 것이고 배포하는 macOS 판은 모두 2.2다. 무게중심 좌표가 있는 iPhone에서는 나눔의 이득이 없고 2.2 때보다 조금 늦을 것으로 짐작한다. 실기기에서는 재지 않았다.

**iOS의 상한이 다른 까닭.** 화면 미분을 쓰는 셰이더는 무게중심 좌표(`[[barycentric_coord]]`)를 읽는데, 이 기능은 macOS에서는 2.2부터, iOS에서는 2.3부터 있다. 처음에는 두 쪽 모두 2.2로 두어 iPhone에서 이 셰이더를 쓰는 장면이 열리지 않았다(통합 10회차부터 18회차까지의 iOS 판, 동인천발 용산급행에서 신고됨). 앱의 MSL 300종 중 96종이 여기에 걸렸다. 빌드와 시뮬레이터에서는 드러나지 않았다. naga는 wgpu가 고른 원래의 판으로 검사하고, 시뮬레이터의 GPU는 무게중심 좌표가 없다고 알려 다른 셰이더를 쓰기 때문이다.

셰이더나 상한을 바꾸면 실기기용으로 미리 컴파일해 본다. Xcode의 Metal Toolchain이 있어야 하며 `scripts/check.sh`도 이것을 부른다. 소스를 iOS와 macOS용으로 컴파일한 뒤, 미리 만들 목록의 파이프라인마다 A14와 A17 Pro의 GPU용 코드까지 만든다(`metal-tt`). A13 이하는 무게중심 좌표가 없어 다르게 번역한 셰이더를 쓰므로, 그것도 A12와 A13용으로 만든다. 기기에서 파이프라인을 만들 때의 마지막 단계에 해당하며, 꼭짓점과 조각 셰이더가 주고받는 값이 어긋나는 것도 여기서 드러난다. 다음은 보지 못한다: 도구에 없는 GPU(A18 이후), 기기의 iOS에 든 컴파일러가 도구와 다른 점, 목록에 없는 후처리 패스와 화면 합성의 GPU용 코드(소스 컴파일만 한다), 그린 결과.

```sh
xcodebuild -downloadComponent MetalToolchain   # 한 번만
python3 scripts/check-msl.py                   # msl.rs에 적힌 상한으로 iOS와 macOS용
python3 scripts/check-msl.py ios-metal2.2      # 다른 판을 시험할 때
```

역 반사에만 쓰는 파이프라인은 줄의 뒤로 떼어(`warm::apart`) 첫 화면이 기다리지 않는다. 떼어 낸 쪽도 셰이더 모듈은 본 화면의 것을 함께 쓴다(`warm::once`). 파이프라인은 자기를 만든 모듈을 놓지 않으므로 따로 만들면 모듈이 두 벌씩 남아 앱의 힙이 약 50 MB 늘어난다.

노선을 고른 뒤 옥수의 첫 화면까지(M2 Pro, 새 번들 ID, 번갈아 4회). 다른 시험이 남아 있어 완전히 조용하지는 않았다.

| | 고치기 전 | 2.2로 컴파일 | 역 반사도 떼어 냄 |
|---|---|---|---|
| 빈 캐시, 중앙값(최소~최대) | 3.86초(3.73~4.80) | 2.05초(1.98~2.32) | 1.79초(1.69~2.24) |
| 다시 열 때, 중앙값 | 1.18초 | 0.93초 | 1.09초 |

조용한 기계에서 마지막 판을 따로 네 번 재면 빈 캐시 1.70~1.83초, 다시 열 때 1.01~1.11초다.

셰이더마다의 시간은 `warm-cost`로 잰다.

```sh
cargo run --release -p seoul-render --example warm-cost -- 8      # 스레드 수
```

환경맵을 거르는 패스 수백 개는 명령 버퍼를 나눠 제출한다(`Gpu::turn`). 유니폼은 프레임 끝에 올리므로, 다른 패스를 기록한 뒤에 나눠 제출하면 그 패스가 지난 유니폼으로 그려진다. 그래서 프레임을 시작할 때(`prepare_skies`)만 쓴다.

## 남은 것

- 미리 컴파일한 Metal 라이브러리를 넣으면 첫 설치의 소스 컴파일이 모두 없어진다. 빌드하는 기계에 Xcode의 Metal Toolchain이 있어야 한다.
- `write_instances`는 제외용 구를 다시 계산하지 않는다. 멀리 움직이는 인스턴스는 `culled`를 끄거나 마디를 옮겨야 한다.
- 한 번 쓴 재질은 재질표에 있는 동안 GPU에 남는다.
