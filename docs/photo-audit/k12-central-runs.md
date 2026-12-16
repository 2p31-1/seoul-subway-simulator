# K12/R2 · 회기~구로 전방 풍경 (123~141, 승강장 제외)

표는 구로 방면 순서지만 **하행 표시 외에는 반대 방향 화면 기준**이다. 지상은 [한국철도 구로→광운대 운전실](https://youtu.be/gpNHWPGDwVA) 실사 프레임. 도심 지하는 이 영상에서 생략돼 [신창→청량리 객실 측창](https://youtu.be/Oz-9dZBRG4E) 표본만 보조로 썼다. 측창의 녹색 기운은 실제 도색 근거가 아니다.

Metal [본선·터널](../../native/metal/src/scenery.rs#L1947) 정적 대조. **P1** 전방을 가리는 구조·선로 배치, **P2** 측면·원경, **보류** 전방 확인 불가. 누락 후보는 구간 전용 표현이 확인되지 않은 부분으로, 공통 도로·건물·방음벽이 실제 화면에서도 빠졌다는 뜻은 아니다. K1 지하는 [공통 각형 단면](../../native/metal/src/scenery.rs#L3911)에 측벽 배관·등·함체가 이미 있다.

| 역간 | 실사 표본 · 화면 특징 | Metal 대조 → 후속 우선순위 |
|---|---|---|
| 회기~청량리 | [24:06](https://youtu.be/gpNHWPGDwVA?t=1446) 낮은 횡단교 → [24:22](https://youtu.be/gpNHWPGDwVA?t=1462) 좌측 석축·노란 관목, 우측 밝은 옹벽 → [24:31](https://youtu.be/gpNHWPGDwVA?t=1471) 두 번째 교량. [하행 타임랩스 1:19~1:20](https://youtu.be/znmxaMqezhA?t=79) 병행선 사이로 내려가 양쪽 콘크리트 벽에 갇힘 | **P1** 갱문 하나와 구분해 절개지 양벽 높이·두 교량 밑 보·사이 채광 재현 |
| 청량리~제기동 | [2:31:04](https://youtu.be/Oz-9dZBRG4E?t=9064) 어두운 벽 위 백색등 | **보류** 접근부 선로 분리·중앙 기둥 유무 불명 |
| 제기동~신설동 | [2:29:24](https://youtu.be/Oz-9dZBRG4E?t=8964) 벽면에 퍼지는 녹빛 | **보류** 벽체 이음·함체 위치 불명 |
| 신설동~동묘앞 | [2:28:04](https://youtu.be/Oz-9dZBRG4E?t=8884) 밝은 수평 띠 | **보류** 띠가 배관인지 반사인지 불명 |
| 동묘앞~동대문 | [2:26:49](https://youtu.be/Oz-9dZBRG4E?t=8809) 어두운 면과 가는 가로선 | **보류** 측벽 개구·통로 식별 불가 |
| 동대문~종로5가 | [2:25:19](https://youtu.be/Oz-9dZBRG4E?t=8719)·[2:25:39](https://youtu.be/Oz-9dZBRG4E?t=8739) 상부 백색 광점 | **보류** 조명 간격·맞은편 선로 시야 불명 |
| 종로5가~종로3가 | [2:23:49](https://youtu.be/Oz-9dZBRG4E?t=8629) 광원 아래 밝아지는 측면 | **보류** 상부 보·등 지지대 형상 불명 |
| 종로3가~종각 | [2:22:09](https://youtu.be/Oz-9dZBRG4E?t=8529) 가로로 번진 밝은 띠 | **보류** 선로 사이 차폐·천장 단차 불명 |
| 종각~시청 | [2:19:19](https://youtu.be/Oz-9dZBRG4E?t=8359) 백색등, [2:19:49](https://youtu.be/Oz-9dZBRG4E?t=8389) 어두운 수직 경계 | **보류** 곡선 안쪽 시야를 막는 벽·기둥 구분 불가 |
| 시청~서울역 | [2:16:54](https://youtu.be/Oz-9dZBRG4E?t=8214) 저조도 측창 | **보류** 본선 확대부·분기 형상 확인 불가 |
| 서울역~남영 | [22:40](https://youtu.be/gpNHWPGDwVA?t=1360) 좌측 격자망·우측 낮은 옹벽 → [23:10](https://youtu.be/gpNHWPGDwVA?t=1390) 우측 흰 건물군, [23:40](https://youtu.be/gpNHWPGDwVA?t=1420) 유리 고층군·좌측 다선 | **P1** 비대칭 경계와 우측 건물의 높이 변화. [23:58](https://youtu.be/gpNHWPGDwVA?t=1438) 편집으로 갱문 형상 확인 불가 |
| 남영~용산 | [19:20](https://youtu.be/gpNHWPGDwVA?t=1160) 넓게 펼쳐진 구내선 → [20:20](https://youtu.be/gpNHWPGDwVA?t=1220) 우측 파란 지붕·회색 담, 좌측 다선 너머 고층군 | **P1** [용산 상부 건물](../../native/metal/src/scenery.rs#L3196)은 있음. 북측 부채꼴 분기와 여러 선을 한 번에 넘는 가로보 우선 |
| 용산~노량진 | [14:42](https://youtu.be/gpNHWPGDwVA?t=882) 회색 트러스·녹색 병렬교 → [16:13](https://youtu.be/gpNHWPGDwVA?t=973) 낮은 거더·아파트 → [16:31](https://youtu.be/gpNHWPGDwVA?t=991) 횡단 고가 | **P1** [병렬교·거더 전환](../../native/metal/src/scenery.rs#L3365)은 있음. 북단 고가 하부와 배후 아파트가 드러나는 순서 대조 |
| 노량진~대방 | [11:50](https://youtu.be/gpNHWPGDwVA?t=710) 넓은 병행선, [12:30](https://youtu.be/gpNHWPGDwVA?t=750) 좌측 대형 건물 접근 | **P2** [시장·운동장·펜스](../../native/metal/src/scenery/noryangjin_market.rs#L255)는 있음. 선로 사이 시설물·시장 앞 가림 범위 대조 |
| 대방~신길 | [9:10](https://youtu.be/gpNHWPGDwVA?t=550) 좌측 낮은 청록 패널·저층집 → [9:40](https://youtu.be/gpNHWPGDwVA?t=580) 곡선에 붙은 높은 회색 상단·녹색 하단 벽 | **P1** 방음벽 높이 전환과 상단 투과부, 우측 열린 아파트 원경 구분 |
| 신길~영등포 | [7:05](https://youtu.be/gpNHWPGDwVA?t=425) 좌측 수목·낮은 턱 → [7:35](https://youtu.be/gpNHWPGDwVA?t=455) 녹색 낮은 난간과 전방 횡단 구조 | **P2** 난간 너머로 열리는 시야와 우측 높은 벽의 비대칭 반영 |
| 영등포~신도림 | [3:45](https://youtu.be/gpNHWPGDwVA?t=225) 좌측 푸른 벽·우측 병행선 → [4:55](https://youtu.be/gpNHWPGDwVA?t=295) 선로 위 흰 상부 구조와 어두운 개구부 | **P1** 진입부 상판 폭·하부 지지열과 분기선의 중첩 확인. 구조물 용도 미확인 |
| 신도림~구로 | [0:45](https://youtu.be/gpNHWPGDwVA?t=45) 좌측 민트색 벽 → [1:20](https://youtu.be/gpNHWPGDwVA?t=80) 청록·파랑 패널 → [1:45](https://youtu.be/gpNHWPGDwVA?t=105) 벽 끝 수풀·고층군 | **P2** [역 전용 코드](../../native/metal/src/scenery/k1_sindorim_guro.rs)는 승차면 중심. 역간 단색→다색→개방 경계와 우측 병행선 너머 고층군 대조 |
