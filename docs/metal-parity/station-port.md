# 역 공통 구조 이식

`src/scene`의 station, openStation, platform-access, platform-screens, stop-guide, board, terminal-markers를 Rust로 옮긴 것이다. 규칙은 [rust-port.md](rust-port.md)를 따른다.

## 구성

| 파일 (`native/metal/src/port/scene/`) | 내용 |
|---|---|
| `station.rs` | `Station::new`가 역 하나를 만든다. 작업 스레드에서 불러도 된다 |
| `open_station.rs` | 지상역의 지붕, 벽, 계단, 승강장문, 역 앞 선로 |
| `board_sizes.rs` | 승강장 도착 안내기의 틀과 화면 크기, 매단 높이([설명](../seoul-arrival-boards.md)) |
| `platform_finish.rs` | 지하 승강장의 공용 마감([설명](../seoul-underground-platforms.md)). 역별 선택값, 바닥·벽·기둥의 줄눈 그림, 안전문 색. 재질은 역을 처음 만들 때 한 번 만든다 |
| `stations/incheon2.rs` | 인천2호선 고가역 다섯 곳. 타원 지붕, 드러난 보, 접힌 유리벽의 세 가지 |
| `stations/line_sheds.rs` | 3·4호선 지상역의 지붕. 역마다 다른 단면과 기둥을 표 하나로 적는다 |
| `stations/wall_patterns.rs` | 지하역 벽의 색 띠·기둥·타일 그림. `native/metal/src/port/data/wall-patterns.json`을 웹과 함께 읽는다 |
| `stations/line_plaques.rs` | 3·4호선 역명판 |
| `stations/everline.rs` | 용인경전철 역. 선로 바닥과 받침은 `guideway.rs` |
| `stations/line2_*.rs` | 2호선 지상역 열 곳. `finish`가 역별 값과 코드로 그린 재질 아홉 가지, `elevated`가 1980년대 고가역 일곱 곳, `campus`가 한양대, `viaduct`가 선로 밑 거더와 교각 띠, `signs`가 역명판 |
| `stations/platform_form.rs` | 지하 승강장에서 공용 방과 다른 천장·바닥·벽 밑단([설명](../seoul-platform-form.md)). `native/metal/src/port/data/platform-form.json`에서 역을 고른다 |
| `stations/plastic_seats.rs` | 3·4호선 기둥 둘레의 플라스틱 의자. `native/metal/src/port/data/plastic-seats.json`을 읽는다 |
| `stations/exit_form.rs` | 출구의 표지 기둥, 돌기둥, 난간, 기운 지붕([설명](../seoul-exit-form.md)). `native/metal/src/port/data/exit-form.json`에 적힌 출구에만 둔다 |
| `stations/gyeongin.rs`, `stations/gyeongin_halls.rs`, `stations/oryudong.rs` | 1호선 지상역의 지붕, 선로 위 역사, 오류동역의 선로 위 공원([설명](../seoul-line1-surface-stations.md)) |
| `stations/namwirye_hall.rs` | 남위례역 역사 |
| `stations/line2_rails.rs` | 2호선 한강 다리의 세로 살 난간 |
| `stations/tiles.rs` | 납작한 벽의 네모 타일 줄눈 |
| `line1_lineside.rs` | 1호선 선로변의 벽과 관목. 자리는 `src/seoul/line1-lineside.ts`에서 옮긴 `seoul/line1_lineside.rs`에 있다 |
| `stations/dobongsan.rs`, `stations/jangam_hall.rs` | 도봉산역의 접힌 지붕과 장암역의 역사·육교 |
| `stations/fitout.rs`, `stations/fit_out.rs` | 노선마다 한 벌로 꾸민 지하역의 벽, 천장, 기둥, 바닥. 앞의 것은 분당·신분당·공항철도·경강·대곡소사·GTX, 뒤의 것은 인천과 서해선의 상대식 승강장이 쓴다([설명](../seoul-underground-platforms.md)) |
| `stations/bundang.rs`, `shinbundang.rs`, `gyeonggang.rs`, `gtx.rs`, `goldline.rs`, `uline.rs`, `ui.rs`, `arex_underground.rs` | `fitout.rs`에 넘기는 노선별 값 |
| `stations/incheon1_underground.rs`, `incheon2_underground.rs`, `seohae_underground.rs` | `fit_out.rs`에 넘기는 노선별 값과 인천2호선의 계단실 |
| `stations/canopies.rs`, `viaduct_house.rs`, `houses.rs`, `houses_east.rs`, `house_parts.rs`, `crossings.rs` | 광역철도 지상역의 지붕, 역사, 선로 위 통로([설명](../seoul-railway-platforms.md)) |
| `stations/sangbong.rs`, `hannam.rs`, `wonjong.rs`, `sindun.rs`, `deck_hall.rs`, `dobongsan_transfer.rs`, `gwanggyo.rs` | 상봉, 한남, 원종, 신둔도예촌, 청량리·왕십리의 건물 밑 승강장, 도봉산 환승 통로, 광교 |
| `stations/arex_*.rs` | 공항철도 지상역의 승강장과 역사([설명](../seoul-arex-surface.md)) |
| `stations/maglev*.rs` | 자기부상열차 역, 차체, 교통센터의 돔([설명](../seoul-maglev.md)) |
| `stations/suin*.rs`, `gyeonggang_canopy.rs` | 수인선의 지붕, 역사, 정면([설명](../seoul-suin-platforms.md))과 경강선의 지붕 |
| `stations/incheon1.rs`, `geombawi.rs`, `grand_park.rs`, `seohae.rs`, `yangchon.rs`, `ui_tunnel.rs` | 인천1호선 고가역, 검바위역 옆 통로, 인천대공원역 육교, 서해선 지상역, 양촌역, 우이신설선 승강장 |
| `stations/everline_access.rs`, `forecourt.rs`, `platform_backs.rs`, `centre_wall.rs` | 용인경전철의 출구와 육교, 역 앞 포장과 시설물, 지상 승강장의 바깥 면, 선로 사이 벽 |
| `stations/express_plaques.rs`, `line_floors.rs`, `jongno_posts.rs` | 분당선·신분당선 역명판, 3·4호선 바닥 무늬, 1호선 지하역의 기둥 |
| `stations/iris_garden.rs` | 도봉산역 옆 창포원. 길과 연못의 자리는 `iris_garden_map.rs`에 있다 |
| `bores.rs`, `twin_bore.rs`, `incheon2_track.rs`, `teal_overpass.rs` | 터널 단면이 바뀌는 구간, 두 선로가 함께 쓰는 아치 터널, 인천2호선의 콘크리트 슬래브 선로, 대곡 위의 고속도로 |
| `stations/idle_edge.rs`, `incheon1_islands.rs`, `neighbour.rs`, `../split_side.rs` | 열차가 서지 않는 쪽 승강장 끝, 인천1호선 섬식, 나란한 다른 노선의 승강장, 한쪽 면을 막은 외대앞 |
| `stations/station_front.rs`, `undercroft.rs`, `sinnae.rs`, `sinchon.rs`, `onyang.rs` | 3·4호선 고가역의 길 쪽 정면, 역사 밑 천장, 신내, 경의선 신촌, 온양온천의 네 승강장 |
| `stations/ansan_line.rs`, `stone_core.rs`, `ribbed_wall.rs`, `cross_beam.rs`, `metro_pillar.rs`, `column_sheet.rs`, `pier_signs.rs` | 4호선과 수인분당선이 함께 쓰는 여덟 역의 이름 맞추기, 충무로의 가운데 돌벽, 여의도의 기운 벽, 가로 보, 기둥에 두른 역명판과 선로 사이 기둥의 둥근 역명판 |
| `stations/everline_yard.rs`, `town.rs`, `town_parts.rs` | 용인경전철의 건넘선과 차량기지 길, 선로 옆 이름난 건물 |
| `daebang_platforms.rs`, `nine_loop.rs`, `nine_oval.rs`, `nine_hall.rs`, `goldline_tunnel.rs`, `open_bank.rs`, `red_footbridge.rs`, `wide_yards.rs` | 대방, 9호선의 고리 선로와 둥근 대합실, 골드라인 터널, 열린 흙둑, 붉은 보행교, 넓은 유치선 |
| `platform_access.rs` | 계단 자리. `platform_exits(course, st)`를 승객이 읽는다 |
| `platform_screens.rs` | 행선 안내판의 화면 열 종류 |
| `board.rs` | 시각표와 열차 위치로 안내판에 적을 내용을 정한다 |
| `stop_guide.rs` | 정지 위치 표지와 정차 표시기 |
| `spare_cars.rs` | 9호선 8량 승강장에서 6량이 닿지 않는 칸과 체인([설명](../seoul-line9-platforms.md)) |
| `terminal_markers.rs` | 종점의 정지 한계, 량 수 표지, 승강장 루프 |

## 한 역을 그리는 순서

1. `Station::new(&course, &kit, st, &net)`
2. `passing`의 문짝, `model`, `slide_a`, `slide_b`, `steps` 차례로 렌더러에 넘긴다. 이 차례가 웹의 그리기 순서다
3. 매 프레임 `update(문 열림 0~1, 경과 초)`. 돌려준 `Moved`에서 참인 쪽만 인스턴스를 다시 보낸다
4. `labels.update_guide(열차 위치, 문 열림, 경과 초)`. 지금 서거나 다가가는 역이 아니면 위치에 무한대를 준다
5. `update_board(&BoardInput)`. 적을 내용이 바뀌었을 때만 다시 그리고 참을 돌려준다

웹은 첫 화면이 끊기지 않게 역을 여러 프레임에 나눠 만든다. 이식은 한 번에 만들어 완성된 것을 넘기므로 그 대기열이 없다.

## 대조

| 사례 파일 (`scripts/port/cases/scene/`) | 범위 |
|---|---|
| `station.mjs` | 역 93곳의 모든 그리기(정점, 인스턴스, 재질, 순서)와 계단 자리. 문을 63% 연 상태 |
| `station-doors.mjs` | 역 8곳에서 문을 열고 닫는 110프레임 동안의 모든 인스턴스 행렬 |
| `subway-entrances.mjs` | 출구 881곳이 놓이는 176 m 칸 전부의 그리기, 표지 그림, 보도에서 비켜 주는 자리 |
| `platform-details.mjs` | 모든 계통·역·방향의 관찰값과 양재시민의숲 벽 장식 |
| `platform-finish.mjs` | 모든 계통·역·승강장 쪽의 마감 선택과 안전문 색, 구간 경계의 역 번호, 마감 재질 아홉 가지 |
| `board.mjs` | 실제 시각표로 열차를 옮기며 안내판을 다시 그린 명령, 화면 종류마다 임의의 내용 |
| `stop-guide.mjs` | 상태표, 11개 노선의 위치와 부착물, 표지와 표시기 그림 |
| `terminal-markers.mjs` | 모든 노선 양 끝의 60 m 칸과 번호판 그림 |

```sh
cargo test -p seoul-port --release -- scene::station scene::board scene::stop_guide scene::terminal
STATION=K2:222,K3:335 cargo test …   # 고른 역만
STATION=all:K2#0 cargo test …        # 2호선 양방향 모든 역의 첫 열두 역
BOARD=all cargo test …               # 모든 노선의 안내판
```

역 하나의 비교 자료가 3 MB쯤이라 한 노선을 한 번에 돌리면 Node의 메모리가 모자란다. `#` 뒤의 번호로 나눈다.

## 화면 비교

웹 장면 묶음에서 역만 이식한 것으로 바꿔 그린다. 재질의 텍스처와 나머지 장면은 웹의 것이므로 표지 그림은 이 방법으로 확인되지 않는다.

```sh
node scripts/port/station-base.mjs free-oksu-platform <폴더>
cargo run --release -p seoul-port --features oracle --example station-swap -- <폴더>/free-oksu-platform
seoul-metal --headless --mute --scene <폴더>/free-oksu-platform.native.scn --capture native.png
```

2026년 12월 19일, 옥수·강남·한양대·여의도(5호선)·김포공항(공항철도)·가양에서 웹 장면과 이식한 역으로 바꾼 장면의 PNG 파일이 서로 같았다.

## 비용

`cost_of_a_station`이 스레드 CPU 시간을 잰다. 다른 작업으로 부하가 높은 M2 Pro에서 여러 번 잰 최솟값이 대부분 3~10 ms였다. 다른 스레드가 나눠 그리는 표지의 시간은 들어 있지 않다. 한가한 때의 값은 아직 재지 않았다.

역에 걸리지 않는 표지는 그리지 않는다(`paint_shown`). 가양역은 지나는 급행의 문짝이 먼저 완성되어 모든 표지를 그린다.

## 전 역 대조 결과

2026년 12월 19일 38개 계통의 양방향 모든 역을 `STATION=all:<계통>#<번호>`로 비교했다. 같은 역도 계통과 방향마다 따로 센 2,088곳에서 그리기와 계단 자리가 모두 비트까지 같았다. 걸리지 않는 표지를 건너뛰는 변경보다 먼저 빌드한 시험으로 돌렸고, 그 변경 뒤에는 기본 55곳을 다시 확인했다.

2026년 12월 22일 당산, 금정, 성수와 출구를 비롯한 역 마감을 크게 바꾼 뒤 같은 2,088곳을 다시 비교했다. 신답 승강장 정원의 돌에서 0의 부호가 달라(웹 -0, 이식 0) 고쳤고, 김포공항의 승강장 길이를 바꾼 뒤 9호선과 공항철도를 다시 돌렸다. 고친 코드로 모두 비트까지 같다. 선로 칸 전체(`PORT_ALL=1`, 38개 계통을 넷으로 나눈 152조각)와 모든 역의 표지(`SIGNS=all`), 안내판(`BOARD=all`)도 같다. 그 뒤 지붕 윗면과 밑면의 색을 나누고 모든 역을 한 번 더 비교했다.

장면 전체(`coverage.mjs`)는 당산·금정(4호선과 1호선)의 양방향, 성수, 건대입구, 강변, 신답, 김포공항(9호선과 공항철도) 12곳을 비교했다. 역, 건물, 도로, 선로, 식재를 비롯한 모듈의 그리기는 모두 비트까지 같다. 남은 두 가지는 이번 변경 전의 기록에도 있던 것이다. 승객 그리기 6~8개에서 `culled` 표시가 다르고(값은 같음), 네 곳에서 날씨 모듈의 셰이더 그리기 하나가 이식 쪽 목록에 없다.

### 역이 커진 비용

바꾸기 전(4a9ebd98)과 뒤를 번갈아 쟀다. 다른 작업이 함께 도는 M2 Pro라 시간은 불리한 값이고, 명령어 수를 기준으로 본다.

| | 전 | 뒤 |
|---|---:|---:|
| 첫 화면까지, 당산 / 옥수 / 금정(4회의 중앙값) | 652 / 699 / 668 ms | 624 / 639 / 607 ms |
| 선로 칸, 당산에서 1.5 km(중앙값 / 95%, 백만 명령어) | 11.5 / 16.3 | 11.3 / 18.6 |
| 당산 주행 프레임(3회, 중앙값 / 95%, 백만 명령어) | 12.6 / 16.5 | 14.4 / 18.5 |
| 금정 주행 프레임 | 17.2 / 21.9 | 17.2 / 21.9 |
| 옥수 주행 프레임 | 13.1 / 17.6 | 13.1 / 17.3 |
| 당산을 연 때의 최대 메모리(3회의 중앙값) | 1,557 MB | 1,610 MB |

당산은 대합실과 표지가 더해져 정차 화면의 그리기가 424개에서 489개로 늘었다. 역별 자료(JSON)를 읽는 시간은 첫 화면에서 구별되지 않는다. 프레임 시간은 [성능 측정](perf-native.md#역-마감-뒤의-당산과-옥수)에 있다. CPU의 95%는 목표 8 ms 안이다.
