# K12/R6 · 2호선 동부 전방 풍경

본선 내선 21구간·성수지선 신설동행 4구간. **전면**은 강변→잠실나루만 확인했다. 나머지는 실차 **측창** 표본으로, 터널 단면·곡률·설비 간격·정면 가시성은 확인 불가다. 시각은 영상 재생 위치(정차·접근 포함)이지 구간 경계가 아니다. A = [2018 내선 우창](https://youtu.be/SF_7QlvOwB0), B·C = [2026 왕십리발](https://youtu.be/Pr8t_riUuy4)·[성수발](https://youtu.be/F3u_jO7YET8) 좌창, D = [2021 성수지선](https://youtu.be/hFAa0wp9ipk). [동부](../noise-walls/k2-east.md)·[지선](../noise-walls/k2-west.md) 기존 판독도 참고했다.

**P1** 큰 구조·원경, **P2** 국부 차이, **보류** 근거 부족. [Metal 공통 터널](../../native/metal/src/scenery.rs#L1947)은 양벽 배선 3단·등·함을 반복한다. 지하 행의 점검 대상은 이 반복에서 구별되지 않는 후보로, 실물 누락 확정이 아니다. [본선](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/seoul/noise-w1.ts)·[지선](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/seoul/noise-w2.ts) 방음벽은 [Metal](../../native/metal/src/scenery/noise.rs)에도 적용된다. 코드 대조만 했으며 구현·렌더 검증은 별도다.

| 역간 | 실사 시점과 관찰 | Metal 대조 → 후속 우선순위 |
|---|---|---|
| 시청→을지로입구 | [A 00:08](https://youtu.be/SF_7QlvOwB0?t=8) 시청 적벽돌 기둥 → [01:40](https://youtu.be/SF_7QlvOwB0?t=100) 안전문 너머 녹색 띠 | 보류 · 승강장 끝과 터널 접속 폭 확인 |
| 을지로입구→을지로3가 | [A 02:51](https://youtu.be/SF_7QlvOwB0?t=171) 벽 끝에서 문·좌석 일부 노출 | 보류 · 벽 끝 돌출부와 문열 경계 |
| 을지로3가→을지로4가 | [A 04:15](https://youtu.be/SF_7QlvOwB0?t=255) 맞은편 차량 창과 승객이 시야 차단 | 보류 · 교행차 뒤 중앙 열주 판별 불가 |
| 을지로4가→동대문역사문화공원 | [A 05:30](https://youtu.be/SF_7QlvOwB0?t=330) 어두운 벽 하단 수평선 | 보류 · 덕트인지 반사인지 불명 |
| 동대문역사문화공원→신당 | [A 06:30](https://youtu.be/SF_7QlvOwB0?t=390) 상단 이음이 있는 밝은 근접 벽 → [08:10](https://youtu.be/SF_7QlvOwB0?t=490) 점상 얼룩 | P2 · 역 끝 콘크리트 이음·오염 범위 확인 |
| 신당→상왕십리 | [A 09:50](https://youtu.be/SF_7QlvOwB0?t=590) 근접 벽에 청색 테두리 경고문 일부 | P2 · 벽 부착 표지 후보, 정면 노출·현행 문구 불명 |
| 상왕십리→왕십리 | [A 11:40](https://youtu.be/SF_7QlvOwB0?t=700) 밝은 벽에 세로 얼룩과 작은 구멍 | 보류 · 정차면 마감을 터널 전체로 확장 금지 |
| 왕십리→한양대 | [B 01:42](https://youtu.be/Pr8t_riUuy4?t=102) 어두운 반사 → [02:22](https://youtu.be/Pr8t_riUuy4?t=142) 열린 측면과 건물 | P1 · [북측 갱구·반지하 역사](../../native/metal/README.md#L150)는 있음. 도로 쪽부터 밝아지는 범위 점검 |
| 한양대→뚝섬 | [B 02:33](https://youtu.be/Pr8t_riUuy4?t=153) 좌측 높은 창→낮은 판→두 단 창. [A 14:15](https://youtu.be/SF_7QlvOwB0?t=855) 우측 중랑천 둔치·낮은 횡단교·도로교 | P1 · 비대칭 벽과 왕십리로교는 있음. 둔치 횡단교와 건물 사이 열린 시야 대조 |
| 뚝섬→성수 | [B 04:40](https://youtu.be/Pr8t_riUuy4?t=280) 회청 창 뒤 건물. [서쪽 부감](https://m.blog.naver.com/overroad89/90188195104) 중앙 상판이 높음 | P2 · [남측선 하부 통과](../seongsu-track-layout.md)는 있음. 양쪽 동일 `blue` 단면의 갈림부 끝 위치 점검 |
| 성수→건대입구 | [C 00:58](https://youtu.be/F3u_jO7YET8?t=58) 측선 너머 수평 골판·적갈색 몇 칸, [건대 진입](https://commons.wikimedia.org/wiki/File:Seoul_Metro_Line_2_train_(VVVF)_arriving_at_Konkuk_Univ.jpg) 높은 곡선 벽 | P2 · 측선·차막이는 있음. 단일 `silver`와 다른 부분이 배경인지 도장인지 확인 후 분리 |
| 건대입구→구의 | [C 02:53](https://youtu.be/F3u_jO7YET8?t=173) 흐린 창 → [03:42](https://youtu.be/F3u_jO7YET8?t=222) 청록 창·밝은 수평 골 | P2 · 좌측 색 전환 반영. 우측 `teal`의 무색 창 혼재·교체 흔적 확인 |
| 구의→강변 | [C 05:18](https://youtu.be/F3u_jO7YET8?t=318) 탁한 두 단 창 너머 고층 주거동, 후반 일부 투명 | P2 · 좌 `ivory`·우 `silver` 고정. 좌측 후반 투과율 변화와 아파트 윤곽 대조 |
| 강변→잠실나루 | [전면 00:12](https://youtu.be/CafPiUl1U5U?t=12) 북단 우측 외벽 → [00:36](https://youtu.be/CafPiUl1U5U?t=36) 흰 난간·우측 롯데월드타워 → [01:22](https://youtu.be/CafPiUl1U5U?t=82) 우창 선행 → 01:29 양쪽 높은 벽 → 01:38 역 지붕 | **P1** · [철교](../../native/metal/src/scenery/jamsil.rs)·남단 벽은 있음. 북단 난간 밖 별도 유백판과 [웹의 타워 전용 형상](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/seoul-icons.ts#L261)에 대응하는 Metal 전용 처리 미발견. 일반 건물 대체 여부 확인 |
| 잠실나루→잠실 | [C 09:27](https://youtu.be/F3u_jO7YET8?t=567) 높은 판 뒤 주거동 → [A 27:37](https://youtu.be/SF_7QlvOwB0?t=1657) 가로 이음·세로 물때가 있는 옹벽 → 암부 | P1 · 판→망은 있음. 갱구 직전 옹벽 단차·이음과 상단 수목 차폐 확인 |
| 잠실→잠실새내 | [A 29:50](https://youtu.be/SF_7QlvOwB0?t=1790) 상부 흰 조명과 회색 벽 | 보류 · 역 끝 조명과 터널등 구분 불가 |
| 잠실새내→종합운동장 | [A 31:45](https://youtu.be/SF_7QlvOwB0?t=1905) 어두운 벽, 하부 수평 띠 | 보류 · 하단 통로 폭·배선 높이 미상 |
| 종합운동장→삼성 | [A 33:25](https://youtu.be/SF_7QlvOwB0?t=2005) 밝은 하부와 암부가 교차 | 보류 · 단면 전환·탄천 횡단부 구조 판독 불가 |
| 삼성→선릉 | [A 35:15](https://youtu.be/SF_7QlvOwB0?t=2115) 암부에 상단 백색등·짧은 수평선 | 보류 · 조명 사이 설비함 위치 미상 |
| 선릉→역삼 | [A 37:25](https://youtu.be/SF_7QlvOwB0?t=2245) 녹색 하부와 밝은 창이 스침 | 보류 · 차량과 고정 벽 구분 불가 |
| 역삼→강남 | [A 39:15](https://youtu.be/SF_7QlvOwB0?t=2355) 벽 상단 조명 → [40:30](https://youtu.be/SF_7QlvOwB0?t=2430) 안전문 너머 밝은 통로 | 보류 · 진입부 벽 후퇴와 통로 위치 관계 미상 |
| 성수→용답 | [좌창 00:52](https://youtu.be/WNrVquvm1oM?t=52) 상판·교각이 가림 → [01:48](https://youtu.be/WNrVquvm1oM?t=108) 하천·도로 → 02:12 낮은 두 줄 난간 | P1 · 본선 아래 통과는 남측선만. 하천 횡단부 두 줄 난간과 용답 쪽 짙은 판 시작점 대조 |
| 용답→신답 | [역방향 03:33](https://youtu.be/vyAV_E1JS3A?t=213) 군자기지 선군·유치차, [좌창 04:28](https://youtu.be/WNrVquvm1oM?t=268) 콘크리트 위 망 | **P1** · 좌측 망은 있음. 우측 기지 유치차·검수고 전용 배치 미발견. 성수 동쪽 측선과 구별 |
| 신답→용두 | [좌창 06:17](https://youtu.be/WNrVquvm1oM?t=377) 낮은 망 → 06:37 높아지는 옹벽 → 06:45 암전 | P1 · 양쪽 망 구간 외에 옹벽이 망 아래서 올라오는 단면 확인. 갱문 정면 미상 |
| 용두→신설동 | [D 후반 08:30](https://youtu.be/hFAa0wp9ipk?t=510) 정확한 역간 위치·배선 판독 불가. [종점 사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-211-4-Sinseol-dong-station-platform-20181122-111634.jpg) 문 위 적갈색 띠 | 보류 · 영업층 진입부만 대조. 하층 승강장·연결선이 보인다는 근거 없음 |

## 기존 전용 승강장 209~215

[기존 사진 판독](k2.md#k2-을지로순환선)과 [현행 전용 모듈](../../native/metal/src/scenery.rs#L2195) 대조. 209·210·211 지선·214는 사진 재확인, 나머지는 Commons 요청 제한으로 기존 판독 인용. 사진 좌우는 촬영자 기준이며 개량 후 현황은 미확인.

| 역 | 실사·시점 | 전용 코드 → 남은 대조 |
|---|---|---|
| 209 한양대 | [2018-09-16](../images/seoul/metal/lerk-hanyang-2018.jpg) 왼쪽 황색 벽돌형 타일·녹색 띠·연속 벤치, 오른쪽 문 | P2 · [벽·천장](../../native/metal/src/scenery/hanyang.rs) 재제작보다 반사광과 보 하부 명도. 사진 좌우는 기존 표 설명과 반대 |
| 210 뚝섬 | [2026-05-01](https://commons.wikimedia.org/wiki/File:20260501_뚝섬역_승강장.jpg) 흰 보·녹색 사재와 기둥 머리띠 | P2 · [채광띠·각주](../../native/metal/src/scenery/k2_ttukseom.rs#L80)는 있음. 기둥 상부 녹색 띠 분리 |
| 211 성수 | [2025-07-08 외선·지선](https://commons.wikimedia.org/wiki/File:20250708_성수역_승강장.jpg) 금속 원주·곡면 채광부, [2026-05-01 내선](https://commons.wikimedia.org/wiki/File:20260501_성수역_승강장.jpg) 양쪽 문 사이 좌석 | P1 · [곡면창·원주](../../native/metal/src/scenery/seongsu.rs#L334) 있음. 외선 쪽 지붕 틈·통로 가림은 카메라 겹침부터 재검증 |
| 212 건대입구 | [2025-07-08](https://commons.wikimedia.org/wiki/File:20250708_2호선_건대입구역_승강장.jpg) 낮은 문·창 아래 녹색 띠·하행 계단 | P2 · [외부 띠](../../native/metal/src/scenery/k2_konkuk.rs#L409)와 실내 띠 구별, 계단 앞 안내기·유도선 확인. [문 교체 완료 불명](../seoul-station-audit.md#L113) |
| 213 구의 | [2018-07-28](https://commons.wikimedia.org/wiki/File:Q488778_Guui_B02.jpg) 선로 왼쪽, 밝은 지붕 아래 짙은 녹색 삼각 격자 | P2 · [밝은 서까래·가는 인장재](../../native/metal/src/scenery/k2_guui.rs#L66)와 격자 깊이·도색 대조. 11월 코드 기준 사진과 방향 차이 확인 |
| 214 강변 | [2013-08-26](https://commons.wikimedia.org/wiki/File:Q488101_Gangbyeon_A02.jpg) 왼쪽 창 위 청색 띠·흰 사재, 굵은 기둥 | P2 · [2018 기준 청회색 기둥](../../native/metal/src/scenery/k2_gangbyeon.rs#L82)과 창 상부 띠 분리. 과거 색 복원 보류 |
| 215 잠실나루 | [2018-11-21](https://commons.wikimedia.org/wiki/File:Seoul-metro-215-Jamsillaru-station-platform-20181121-162414.jpg) 오른쪽 선로, 밝은 원주 위 연속 사재 | **P1** · [기둥 몸체는 사각 블록, 하단만 원형](../../native/metal/src/scenery/k2_jamsillaru.rs#L78). 주열 몸체 원통 피복 우선, 명판용 보조주와 구별 |
