# 도시·도로 재질과 검증 범위

`src/scene`의 도시 영역이 등록하는 셰이더 키, 캔버스 텍스처, 움직이는 요소와 이를 확인하는 사례·포즈를 묶었다. 키는 `scripts/parity/materials/city.ts`의 장면 묶음에서 실제로 읽은 값이다.

## 셰이더 키

| 키 | 재질 | 속성·유니폼 | 주의할 점 | 사례 |
|---|---|---|---|---|
| `seoul-blocks-day-v4`, `seoul-blocks-lit-v4` | Standard | 정점 `sheet`, 정점 색 | 칸 치환을 `textureGrad`로 읽는다. 소수부 해시라 곱셈 정밀도가 다르면 창 배치가 달라진다 | `seongsu`, `noryangjin` |
| `distant-seoul` | Basic, 인스턴스 | `evening` | 인스턴스 행렬의 축 길이와 `fwidth`. 세계 좌표의 소수부가 창 점등을 정한다 | `skyline` |
| `seoul-icons` | Basic | 정점 `afterDark`, `pane`, 유니폼 `iconNight` | 거리 경계를 지날 때 인덱스와 그리기 범위만 바뀐다 | `skyline` |
| `far-han-bridges` | Basic, 인스턴스 | 인스턴스 색 | 주야에 따라 인스턴스 색을 다시 쓴다 | `skyline` |
| `seoul-distant-deck`, `river-skyline`, `river-skyline#해시` | Standard, Basic | 없음 | 안개만 교체한다. `river-skyline`은 Standard와 Basic이 같은 키를 써서 둘째 원문에 해시가 붙는다 | `skyline` |
| `seoul-distant-corridor` | Basic | 정점 `sectionData`(4), `corridorLight` | 동적 정점 버퍼. 미분으로 차선 굵기를 유지한다 | `skyline`, `seongsu` |
| `Seoul road vehicles` | Standard, 인스턴스 | 정점 `finish`(2) | 인스턴스 색의 해시로 번호판 칸을 고른다 | `vehicles` |
| `Street signage` | Standard, 인스턴스 | 없음 | 인스턴스 색의 빨강·초록이 아틀라스 칸의 원점이다. 색공간 변환을 하면 안 된다. `alphaTest` 0.46 | `noryangjin` |
| `Street paving`, `Street markings` | Standard, 인스턴스 | `roadRain`(2) | 세계 x, z를 7.68로 나눈 UV. 노선 원점에서 멀수록 f32 오차가 커진다 | `seongsu`, `rain` |
| `Sidewalk pavers` | Standard, 인스턴스 | 없음 | `uv.x<0`이면 세계 좌표를 쓴다 | `seongsu` |

키가 없는 재질은 가산 혼합 Basic(가로등·전조등 웅덩이, 점포 앞 빛), 투명 Basic(`Seoul contact`, 차량 그늘), 색이 1을 넘는 Basic(신호 렌즈, 제동등, LED)이다.

`city-uv3`(`cityscape.ts`)는 도쿄 노선에만 쓰여 서울 계통의 장면에는 나오지 않는다.

가로등 웅덩이처럼 `material.visible`이 꺼진 재질은 장면 묶음에 레코드가 없고 이를 쓰는 `draw`만 들어 있다. 패스의 그릴 목록에는 빠져 있으므로, 읽는 쪽은 그리는 시점에만 재질을 찾아야 한다.

## 캔버스 텍스처

| 텍스처 | 크기 | 갱신 |
|---|---|---|
| 건물 입면 색·발광(`seoul-facades.ts`) | 2048×1024 두 장 | 시작할 때 |
| 도로 표지 아틀라스(`street-finish.ts`) | 2048×1280 | 도로 칸이 들어올 때 칸 단위로 다시 그림 |
| 차량 행선판·번호판(`road-models.ts`) | 너비 512 | 시작할 때 |
| 편의점 간판(`storefronts.ts`), 점포 간판(`shopfronts.ts`), 카페(`korean-cafes.ts`) | 1024×1024, 점포 수에 따라, 카페 수에 따라 | 건물 칸이 들어올 때 |
| 보도블록, 빛 웅덩이(`street-finish.ts`) | 512×512, 128×128 | 시작할 때 |

노면 마모도(`roadWearMap`)는 캔버스가 아니라 화소 배열이고 밉맵과 이방성 4를 쓴다. 이 영역에 전용 렌더 패스는 없다. 강 반사 패스에는 레이어 6을 켠 건물, 랜드마크, 원경 교량이 나온다.

## 비교 포즈

`node scripts/parity/run.mjs --list @city`로 본다. 신호와 차량은 경과 시간, 일반열차는 시각표에 따라 정해지므로 포즈마다 `elapsed`와 `time`을 고정했다.

| 볼 것 | 포즈 |
|---|---|
| 차로, 신호 주기, 대기열 | `city-hanyang-signal-a`, `city-hanyang-signal-b`, `city-ttukseom-walk`, `city-ttukseom-stop` |
| 중앙 버스전용차로, 젖은 노면과 야간 간판 | `city-noryangjin-bus`, `city-noryangjin-rain-night` |
| 건물 창의 주야, 가로 풍경 | `city-seongsu-dusk`, `city-seongsu-night`, `city-street-day`, `city-street-night` |
| 원경과 랜드마크 | `city-skyline-day`, `city-skyline-night` |
| 시각표에 따른 일반열차 | `city-deokso-ktx`, `city-anyang-intercity` |
| 고가, 좁은 도로, 농촌 | `city-yongsan-flyover`, `city-anyang-hump`, `city-jeongok-village` |

## 대조 결과

2026-12-19, 웹 기준 46893019와 비교했다.

- 재질 대조 12장면 28화면: 표시값으로 0.02를 넘게 다른 화소가 모두 0.6% 미만이고 평균 편향은 0.0002 이하다. 남은 차이는 먼 건물과 교량의 외곽선 한 화소로, 삼각형을 화소에 배정하는 방식의 차이다. 재정의(`render/skins`)가 필요한 키는 없었다.
- 전체 화면 17포즈(1440×810, 후처리 포함). 장면과 캔버스를 모두 앱이 만든 화면(`--scene app`)을 웹의 PNG와 비교했다. 8비트 값의 차이가 2 이하인 화소가 99.39~99.99%이고, 8을 넘는 화소는 0.04% 이하다. `run.mjs`의 웹 화면은 JPEG라서 같은 그림도 SSIM이 0.99 안팎, ΔE가 0.8 안팎으로 나온다.
- 노량진 구내를 드론으로 보면 레일 위에 청록·보라색 점이 보인다. 웹에도 같은 자리에 있는 점이다(웹 648개, Metal 644개, 635개가 같은 화소).
- 변경분 재생(`updates.mjs`) 5사례 11지점: 전체 묶음으로 그린 화면과 차이가 1을 넘는 화소가 없다.

보도블록과 옥수 공원의 포장은 그린 화소를 `getImageData`로 읽어 잡티를 더한다. 앱에서는 캔버스가 명령으로만 있으므로 `src/host/canvas.rs`가 그때까지의 명령을 재생해 화소를 돌려준다. 묶음에 실린 명령은 비워지므로 첫 묶음을 만든 뒤에는 같은 캔버스를 다시 읽을 수 없다.

확인하지 않은 것: 모든 계통의 도시 구간, 안개와 흐린 날씨의 도시 포즈, 창을 띄운 장시간 주행의 프레임 시간.
