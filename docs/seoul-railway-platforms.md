# 경의중앙·수인분당·경춘선 지상 승강장의 공용 부품

세 노선의 지상역이 함께 쓰는 지붕, 의자와 문 앞 점자블록의 규칙이다. 역마다 두세 장씩 승강장 사진을 모아 공통으로 보이는 것만 넣었다. 코드는 [openStation.ts](../src/scene/openStation.ts)와 [platform-finish.ts](../src/scene/platform-finish.ts)에 있다. 색은 [역별 자료](seoul-station-survey.md)와 [방향별 자료](seoul-platform-details.md)를 따른다.

치수는 모두 **사진 추정**이다. 안전문 문짝 높이와 기둥 간격을 기준으로 읽었다.

| 부분 | 적용 | 근거 사진 |
|---|---|---|
| 지붕 안쪽 | 골이 약 0.2 m 간격으로 비탈을 따라 내려가는 강판. 그 아래로 승강장을 따라 가는 중도리 여섯 줄이 지난다. | [야목](https://commons.wikimedia.org/wiki/File:Yamok_Station_20191124_162342.jpg), [신원](https://commons.wikimedia.org/wiki/File:K131_Sinwon_03.jpg), [청평](https://commons.wikimedia.org/wiki/File:%EC%B2%AD%ED%8F%89%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.png) |
| 보 | 기둥 위에서 만나 양쪽으로 낮아지는 H형강 두 개. 기둥 간격 약 7.3 m는 기존 공용 모형 값이다. | [아신](https://m.blog.naver.com/stculture09/221893452970), [퇴계원](https://commons.wikimedia.org/wiki/File:Toegyewon_Station%2C_Gyeonggi-do_Korea_5.jpg) |
| 의자 | 등받이 없는 두꺼운 나무판, 금속 받침 두 개와 낮은 팔걸이 한 쌍 | [야목](https://m.blog.naver.com/qkrtmdwns0x/222104119676), [신원](https://m.blog.naver.com/qkrtmdwns0x/222829222377) |
| 문 앞 점자블록 | 노란 줄 가운데 문 폭만큼 붉은 돌기판과 짙은 화살표 | [월곶](https://commons.wikimedia.org/wiki/File:Q547111_Wolgot_A02.jpg), [퇴계원](https://commons.wikimedia.org/wiki/File:Toegyewon_Station%2C_Gyeonggi-do_Korea_1.jpg) |
| 바닥 | 밝은 석재 무늬를 윤기 없이 쓴다. | [야목](https://commons.wikimedia.org/wiki/File:Yamok_Station_20191124_162342.jpg) |

청량리·왕십리·백마·덕소·도농·죽전은 위층 바닥 아래에 마감 천장이 있어 골판 지붕을 쓰지 않는다. 수인선의 휜 지붕과 응봉·옥수·갈매·천마산처럼 따로 만든 지붕도 바꾸지 않는다. 역마다 다른 지붕 곡선, 채광창의 자리와 기둥 줄 수는 아직 이 공용 모형에 들어 있지 않다.
