# 화면 캡처와 포즈

같은 자리와 시각의 화면을 되풀이해 찍기 위한 목록과 방법을 적는다. 창은 띄우지 않고 소리도 내지 않는다.

## 포즈

[poses.json](../../scripts/parity/poses.json)의 `defaults`에 각 포즈를 덮어쓴다. [poses.mjs](../../scripts/parity/poses.mjs)가 값을 검사하고 선로 위의 한 자리로 푼다.

| 필드 | 뜻 |
| --- | --- |
| `route`, `dir`, `station`, `offset` | 계통 코드, 방향 `1`·`-1`, 역명 또는 역 번호, 진행 방향 거리(m). 열차 중심 기준 |
| `view` | `cab` `front` `passenger` `window` `exterior` `drone` `free` `glide` |
| `yaw`, `pitch` | 기본 시선에서의 회전(°). 오른쪽과 위가 양수. 드론의 `yaw`는 열차를 도는 각도 |
| `fov` | 세로 화각(°). 생략하면 시점 기본값 |
| `orbit` | 드론의 `radius`, `height`(m) |
| `spot` | 자유 시점을 열차 가운데 기준으로 놓는다. `[전방, 우측, 레일면 위]`(m). 앞면은 편성 길이의 절반보다 앞이다 |
| `world` | 자유 시점을 월드 좌표로 놓는다. 눈과 표적 `[x,y,z,x,y,z]`(m). 명령줄의 `--eye`, `--look-at`과 같다 |
| `time`, `date`, `weather` | 시각, 날짜(해 뜨고 지는 시각에 영향), `clear` `cloudy` `rain` `snow` `fog` |
| `speed`, `notch`, `doors`, `headlight`, `foglight` | 속도(km/h), 노치(-9~5), 문 열림, 등화 |
| `vehicle` | 1호선 편성: 312025(기본), 311047, 5111, 312014 |
| `prefs` | 환경 설정. `quality` `high`·`low`, `terrain` `roads` `cars` `passengers` `true`·`false`. 쓰지 않은 값은 기본(높음, 모두 켬) |
| `service` | `HH:MM`부터 출발역을 처음 떠나는 평일 시간표 열차. |
| `derail` | 이 자리에서 탈선시킨다. `cause`, `t`(사고 뒤 초), `after`(멈춘 뒤 초), `car`, `side`. 시점 `side`, `top`, `scene`은 이때만 쓴다([탈선 연출](derailment.md)) |
| `then` | 장면이 다 그려진 뒤에 바꿀 설정. `prefs`의 값과 `time`, `weather`. 낮은 화질의 운전실 CCTV는 네 칸을 천천히 차례로 다시 찍으므로, 승객이나 날씨를 함께 바꾸면 찍는 때에 따라 옛 칸이 남는다 |
| `hud`, `screen` | 운전 안내 표시, `select` `help` `settings` `pause` `stops` `schedule` `search` `chart` |
| `size`, `elapsed` | 화면 크기, 주행 시작 후 흐른 시간(초) |

태그 `core`는 병합할 때 확인하는 대표 장면, `world`는 월드 좌표 장면, `options`는 낮은 화질·설정·시간표·1호선 편성 장면이다. 조작판과 화면(`screen`)은 `--scene`으로는 찍지 못한다.

## 찍는 방법

조작판과 메뉴가 없는 포즈는 `--scene`으로 장면만 그린다. 구현은 `native/metal/src/host/pose.rs`에 있다.

```sh
native/metal/target/release/seoul-metal --headless --mute --scene pose.json --native --capture out.png
```

`pose.json`은 `poses.mjs`의 `loadPoses`가 푼 포즈 하나다. 조작판이나 메뉴가 있는 포즈는 [live.mjs](../../scripts/parity/live.mjs)의 `captureNative`가 앱 전체를 창 없이 실행해 찍는다. `METAL_BIN`으로 다른 실행 파일을 지정할 수 있다. 장면이 열리기를 기다리는 동안 화면의 애니메이션은 계속 가지만 화면 위 시계의 시각은 멈추므로, 컴퓨터가 바빠도 같은 초가 찍힌다.

포즈 파일 없이 한 장만 필요하면 `seoul-metal --capture a.png --route K3 --offset 417 …`처럼 같은 값을 옵션으로 준다(`--help`). 이 화면에는 조작판이 있고 `--hide-hud`로 뺀다.

좌표계는 x가 동쪽, y가 위, z가 남쪽이며 단위는 m다. 투영은 세로 화각 기준이다. 시점마다의 위치와 화각은 `scene/world/view.rs`와 `scene/flight.rs`가 계산한다.

## 사진과 앞뒤 그림의 대조

[blind-comparison.py](../../native/metal/scripts/blind-comparison.py)는 실사 사진과의 대조에, [compare-stations.py](../../native/metal/scripts/compare-stations.py)는 고치기 전후의 역 그림을 견주는 데 쓴다.
