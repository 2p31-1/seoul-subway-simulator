# K12/R7 · 2호선 서부 전방 풍경

내선 강남→시청 22구간, K2D 까치산행 4구간. **전면을 확인한 것은 합정→당산(역방향)뿐**이다. 나머지는 [2018 내선 측창](https://youtu.be/SF_7QlvOwB0)·[2020 내선 측창](https://youtu.be/bviM63c_P-0)·[신정지선 왕복 차창](https://youtu.be/QgaiMJhOsOE)의 표본 프레임이다. 시간은 재생 위치(분:초), 지하 역명 대응은 정차 순서 기준. 좌·우 곡선은 [운행 데이터 `forward`](../../native/assets/data/seoul.json)의 평면 방향 변화이지 실사 판독이 아니다. 차창 반사·안전문에 가린 터널 단면, 설비 위치와 전방 가시거리는 확인 불가.

**후속 구현 순서** P1 구조·개방감 → P2 근경 → P3 재확인 후 마감. [Metal 공통 터널](../../native/metal/src/scenery.rs#L1947-L2052)은 [K2·K2D 모두 평천장](../../native/metal/src/scenery.rs#L3910-L3917)·반복 벽등·횡보다. 지하에서 별도 근거가 없으면 중간부는 보류하고 [승강장 사진](k2.md)으로 확인되는 도착부만 후보로 삼았다. 현행 소스 대조이며 렌더 검증·구현은 별도다.

| 역간 | 선형 및 실차 표본 | Metal 유지·보완 후보 |
|---|---|---|
| 강남→교대 | 직선. [43:15](https://youtu.be/SF_7QlvOwB0?t=2595) 어두운 벽, [43:55](https://youtu.be/SF_7QlvOwB0?t=2635) 문열 | P2 교대 벽 사각 통로·상인방, 문 위 경사 발광판 |
| 교대→서초 | 직선. [44:55](https://youtu.be/SF_7QlvOwB0?t=2695) 밝은 띠 뒤 암부, [45:45](https://youtu.be/SF_7QlvOwB0?t=2745) 창 반사 | P3 서초 문 가장자리 조명·바닥 반사, 현 마감 미확인 |
| 서초→방배 | 좌→우 급변. [46:15](https://youtu.be/SF_7QlvOwB0?t=2775) 암부, [47:20](https://youtu.be/SF_7QlvOwB0?t=2840) 밝은 문열 | P2 곡선 끝 방배 벽돌 구획·천장 횡등 |
| 방배→사당 | 완좌→우. [47:55](https://youtu.be/SF_7QlvOwB0?t=2875) 암부, [49:15](https://youtu.be/SF_7QlvOwB0?t=2955) 녹색 문 표시·벽 좌석 | P2 사당 흰 원주·검은 굽·벽돌 아치 |
| 사당→낙성대 | 좌→우. [50:55](https://youtu.be/SF_7QlvOwB0?t=3055) 암부, [51:55](https://youtu.be/SF_7QlvOwB0?t=3115) 문틀 | P3 검은 문틀 위 흰 역명 띠·녹색 피난 표지 |
| 낙성대→서울대입구 | 거의 직선. [52:45](https://youtu.be/SF_7QlvOwB0?t=3165) 흐린 벽→[53:35](https://youtu.be/SF_7QlvOwB0?t=3215) 밝은 승강장 | P2 섬식 중앙의 흰 원주·검은 다면 안내함 |
| 서울대입구→봉천 | 완좌 후 직선. [54:45](https://youtu.be/SF_7QlvOwB0?t=3285) 암부→[55:35](https://youtu.be/SF_7QlvOwB0?t=3335) 밝은 열주 | P3 봉천 백색 각주 사이 금속 좌석·문 위 연속등 |
| 봉천→신림 | 우→좌. [56:25](https://youtu.be/SF_7QlvOwB0?t=3385) 암부→[57:25](https://youtu.be/SF_7QlvOwB0?t=3445) 벽면·문 | P2 신림 흰 원주와 넓은 2분할 행선판 |
| 신림→신대방 | 우→좌. [58:19~24](https://youtu.be/SF_7QlvOwB0?t=3499) 벽등→세로 얼룩 옹벽·검은 배관, [00:36](https://youtu.be/bviM63c_P-0?t=36) 세로 골 하부 너머 건물 | P1 기존 저벽 위 지주·수평대와 옹벽 끝 분리. 투명판 여부 불명 |
| 신대방→구로디지털단지 | 우곡선. [01:34](https://youtu.be/bviM63c_P-0?t=94) 도로·건물→[02:23](https://youtu.be/bviM63c_P-0?t=143) 도로 상판 아래 녹색 보 | P1 도로와 녹색 보의 높이차. 건너편 녹색 망을 선로 방음벽으로 복제하지 않기 |
| 구로디지털단지→대림 | 우곡선. [02:43~03:40](https://youtu.be/bviM63c_P-0?t=163) 열린 시가지·격자 전주, [반대 창 00:18](https://youtu.be/xg1M6zGOc2A?t=18) 낮은 띠 | P2 기존 양측 저벽 유지, 공통 각형 전주를 격자 기둥으로 구분 |
| 대림→신도림 | [03:50](https://youtu.be/bviM63c_P-0?t=230) 아파트·세로틀→[02:33](https://youtu.be/xg1M6zGOc2A?t=153) 녹색 거더→02:45 판 재개→03:06 옹벽 | P1 두 방음 구간 사이 녹색 측면 거더와 하강부 얼룩진 콘크리트 옹벽. 반대편 판 끝 재확인 |
| 신도림→문래 | 우→좌. [67:20](https://youtu.be/SF_7QlvOwB0?t=4040) 문 너머 작은 흰 타일→[67:55](https://youtu.be/SF_7QlvOwB0?t=4075) 암부 | P1 신도림 다선부에서 본선만 남는 순서 조사. 지선 분기기 위치 확인 불가 |
| 문래→영등포구청 | 거의 직선. [70:05](https://youtu.be/SF_7QlvOwB0?t=4205) 암부→[70:55](https://youtu.be/SF_7QlvOwB0?t=4255) 문열 | P3 청회색 벽·게시판과 직교 타일 구획 |
| 영등포구청→당산 | 우곡선. [71:50](https://youtu.be/SF_7QlvOwB0?t=4310) 암부→[72:00~20](https://youtu.be/SF_7QlvOwB0?t=4320) 얼룩진 옹벽 위 짙은 세로판·밝은 지주, 뒤로 건물과 격자 전주 | P1 [구간표](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/seoul/noise-w2.ts)에 없는 갱구 측판·옹벽 높이 변화. 반대쪽·현존 여부 불명 |
| 당산→합정 | **역방향 전면을 역순으로** [00:53](https://youtu.be/ngVqFz-l5hg?t=53) 저벽 곡선→[00:28](https://youtu.be/ngVqFz-l5hg?t=28) 강·낮은 난간→[00:14](https://youtu.be/ngVqFz-l5hg?t=14) 휜 고벽·가로대→갱구. [정방향 차창](https://youtu.be/eTjrVAwZJos) | P1 [전용 교량](../../native/metal/src/scenery/dangsan.rs#L103-L184)의 개방부·벽 유지. 전면에서 보이는 격자 전주와 양안 고층군 윤곽 대조. 중앙 유리벽 금지 |
| 합정→홍대입구 | 데이터 직선. [76:55](https://youtu.be/SF_7QlvOwB0?t=4615) 암부→[78:05](https://youtu.be/SF_7QlvOwB0?t=4685) 밝은 승강장 | P3 섬식 문 위 광고열·계단 앞 파란 화살표 |
| 홍대입구→신촌 | 우→좌. [79:05](https://youtu.be/SF_7QlvOwB0?t=4745) 벽 흐림→[79:45](https://youtu.be/SF_7QlvOwB0?t=4785) 벽등 | P2 신촌 금속 원주·천장 환기구와 장등 |
| 신촌→이대 | 좌→우. [80:35](https://youtu.be/SF_7QlvOwB0?t=4835) 밝은 면→[81:35](https://youtu.be/SF_7QlvOwB0?t=4895) 암부 | P2 이대 흰색·연두 벽판의 둥근 천장 접합. 터널로 연장 불가 |
| 이대→아현 | 데이터 직선. [82:45](https://youtu.be/SF_7QlvOwB0?t=4965) 문→[83:15](https://youtu.be/SF_7QlvOwB0?t=4995) 암부 | P2 아현 벽돌형 타일·벽과 일체인 돌출 기둥 |
| 아현→충정로 | 좌곡선. [85:05](https://youtu.be/SF_7QlvOwB0?t=5105) 암부→[85:45](https://youtu.be/SF_7QlvOwB0?t=5145) 밝은 승강장 | P3 타일 피복 기둥과 간격 있는 사각등 |
| 충정로→시청 | 우→완좌. [86:45](https://youtu.be/SF_7QlvOwB0?t=5205) 암부→[87:25](https://youtu.be/SF_7QlvOwB0?t=5245) 종착부 문열 | P2 시청 적갈색 벽돌 원주·감긴 노선도 |
| 신도림→도림천 | 좌→완우. [00:50](https://youtu.be/QgaiMJhOsOE?t=50) 출발부, [02:10](https://youtu.be/QgaiMJhOsOE?t=130) 지하 차창 | P1 지선 신도림 하행 계단 개구·유리 난간과 단선→복선 전환 확인. 도림천 전용 벽 유지 |
| 도림천→양천구청 | 좌→우. [03:50](https://youtu.be/QgaiMJhOsOE?t=230) 어두운 창, [05:10](https://youtu.be/QgaiMJhOsOE?t=310) 양천구청 쪽 | P1 선로 상부 높은 빈 공간·상층 난간과 녹색 다중 띠 계단 피복. 지상 하천 경관 근거 없음 |
| 양천구청→신정네거리 | 큰 우곡선. [06:30](https://youtu.be/QgaiMJhOsOE?t=390) 벽 흐림→[07:50](https://youtu.be/QgaiMJhOsOE?t=470) 점광→[08:30](https://youtu.be/QgaiMJhOsOE?t=510) 문 너머 승강장 | P1 기지 인입선 개구 위치 확인 전 보류. 신정네거리 연두 타일·분홍 횡띠는 이미 있음 |
| 신정네거리→까치산 | 거의 직선. [09:10](https://youtu.be/QgaiMJhOsOE?t=550) 지하→[10:50](https://youtu.be/QgaiMJhOsOE?t=650) 종점부 | P1 [단선 자료](https://namu.wiki/w/신정지선)와 [보조 궤도 생성 조건](../../native/metal/src/scenery.rs#L3870-L3877) 대조. 합류점·5호선과의 경계는 영상으로 확정 불가 |

## 전용 승강장 · 기존 형상과 남은 차이

| 역·실사 | 사진 시점에서 본 특징 | 현행 Metal → 후속 |
|---|---|---|
| [231 신대방 2026-07-30](https://commons.wikimedia.org/wiki/File:20260730_신대방역_승강장.jpg) | 문 왼쪽, 우측 분홍 원주·창 앞 좌석, 통로에 유리 승강기함, 위에 큰 2분할 표시기 | [창·삼각 트러스·원주 있음](../../native/metal/src/scenery/k2_sindaebang_guro.rs#L81-L138) → P2 유리함과 표시기 위치·통로 폭 |
| [232 구로디지털단지 2025-07-30](https://commons.wikimedia.org/wiki/File:20250730_구로디지털단지역_승강장.jpg) | 문 왼쪽, 갈색 루버 아래 오른쪽으로 내려가는 계단·긴 석재 난간, 기둥 피난 표지 | [루버·녹색 보·채광띠 있음](../../native/metal/src/scenery/k2_sindaebang_guro.rs#L66-L112) → P1 바닥 개구와 두꺼운 난간부터 |
| [233 대림 2018-11-21](https://commons.wikimedia.org/wiki/File:Seoul-metro-233-Daerim-station-platform-20181121-112312.jpg) | 문 오른쪽, 창가 밝은 각주와 짧은 사재, 작은 이색 정방 격자 바닥·목재 벤치 | [플랜지·사재 있음](../../native/metal/src/scenery/k2_west_canopy.rs#L105-L143) → P3 바닥 줄눈·창가 벤치. 사진상 녹색 강도 불명 |
| [237 당산 2026-07-30](https://commons.wikimedia.org/wiki/File:20260730_2호선_당산역_승강장.jpg) | 문 오른쪽, 왼쪽 민트 각주·루버 아래 넓게 열린 환승 통로, 9호선·출구 횡간판. [역방향 01:08](https://youtu.be/ngVqFz-l5hg?t=68) 선로 중앙 하늘과 양측 밝은 지붕 띠 | [직선 경사·각주·민트 피복 유지](../../native/metal/src/scenery/k2_west_canopy.rs#L33-L126) → P1 연속 창벽을 통로에서 끊고 횡간판 추가. 기존 `k2.md`의 흰 원주·청색 곡선 리브는 이 사진에서 확인 불가 |

기존 반영 범위: [방음벽 구간값](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/seoul/noise-w2.ts#L4-L11)·[공통 전주](../../native/metal/src/scenery.rs#L1898-L1944)·[신정지선 전용 두 역](../../native/metal/src/scenery/k2_sinjeong.rs#L19-L25). 측창의 개방은 투명판 증거가 아니며 [기존 양측 판독](../noise-walls/k2-west.md)과 함께 볼 것. 사진 밖 반대편의 대칭 여부·현재 개량 상태·실측 치수는 미확인.
