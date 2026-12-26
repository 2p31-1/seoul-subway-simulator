# 노선마다 다른 가속, 감속, 저항

값은 `native/metal/src/port/seoul/dynamics.rs`의 `Ratings`에 있다. 견인력은 어느 속도까지 일정하고, 그 위에서는 출력이 일정하도록 속도에 반비례해 줄어든다. 전에는 모든 노선이 통근 전동차의 값 하나를 써서 GTX-A가 약 166 km/h에서 더 빨라지지 않았다.

| 노선 | 기동 가속 | 상용 감속 | 비상 감속 | 바퀴의 출력(W/kg) | 주행저항 |
|---|---|---|---|---|---|
| GTX-A | 2.5 | 3.0 | 4.0 | 13.4 (어림) | ITX-청춘의 식, 공기 항만 1.5배(어림) |
| 1, 4호선, 경의중앙, 수인분당, 공항철도, 경춘, 경강, 서해 | 3.0 | 3.5 | 4.5 | 9.17 (전과 같음) | 전과 같음 |
| 2, 3, 5~9호선, 인천1, 신분당 | 3.0 | 3.5 | 4.5 | 9.17 (전과 같음) | 지하 구간 식 |
| 인천2 | 3.96 | 3.96 | 4.68 | 9.17 | 전과 같음 |
| 우이신설 | 3.96 | 3.96 | 4.68 | 9.17 | 전과 같음 |
| 신림 | 3.5 | 3.5 | 4.5 | 9.17 | 전과 같음 |
| 의정부(VAL 208) | 4.68 | 4.68 | 6.48 | 10.7 | 전과 같음 |
| 인천공항 자기부상 | 3.96 | 3.96 | 4.5 | 9.17 | 전과 같음 |
| 용인, 김포 | 3.0 | 3.5 | 4.7 | 9.17 | 전과 같음. **근거를 찾지 못해 그대로 둠** |

가속과 감속의 단위는 km/h/s다.

## GTX-A

찾은 값:

- 가속 2.5, 상용 3.0, 비상 4.0 km/h/s, 설계 최고 198 km/h, 8량 가운데 동력차 4량: [철도산업정보센터 차량도감](https://www.kric.go.kr/jsp/board/portal/sub02/rcd/railDogam4Detail.jsp?p_id=A030502001&seq=98), [위키백과](https://ko.wikipedia.org/wiki/SG레일_A000호대_전동차).
- 시속 60 km까지 0.7 m/s², 영업 최고 180 km/h: [현대로템](https://tech.hyundai-rotem.com/innovative-gtx-electric-train-technology-offering-passengers-a-safer-and-more-pleasant-travel-experience/).
- 전동기 390 kW, 편성 6,240 kW: 나무위키의 글이 검색 결과에 나온 것만 보았다. 원문은 열리지 않아 **확인하지 못했다**.
- 주행저항 1.2335 + 0.01385 V + 0.0001909 V² kgf/t: 8량, 180 km/h인 [ITX-청춘의 시험](https://railway.or.kr/file/conference/2012_02/down/KSR2012A205.pdf). 바깥에서 잰 값은 이 식보다 작았다.

어림한 값:

- 편성 무게는 공개된 것이 없다. ITX-청춘의 360 t에 [정원 1,062명](https://tech.hyundai-rotem.com/innovative-gtx-electric-train-technology-offering-passengers-a-safer-and-more-pleasant-travel-experience/)을 더해 430 t로 보았다. 도는 부분의 무게 8%를 더하면 6,240 kW는 13.4 W/kg이고, 가속이 일정한 구간은 69 km/h까지다. 현대로템의 60 km/h를 채운다.
- 터널의 공기 저항은 바깥의 1.5배로 두었다. 지하철의 지하 구간 식을 쓰면 180 km/h에서 저항이 견인력보다 커지는데, 실제 열차는 [180 km/h까지](https://www.redaily.co.kr/news/articleView.html?idxno=11148) 달리므로 그 식은 맞지 않는다.

평지에서 최대 출력으로 달린 계산(초):

| km/h | 60 | 100 | 150 | 170 | 180 |
|---|---|---|---|---|---|
| 전 | 22 | 54 | 164 | 닿지 못함 | 닿지 못함 |
| 지금 | 25 | 45 | 89 | 116 | 134 |

출발할 때는 전보다 조금 느리다. 실제 기동 가속이 통근 전동차보다 작기 때문이다. 운전실 영상의 속도계로 시각을 재어 견주지는 못했다. 탄 사람들이 적은 [171 km/h](https://www.kyeongin.com/article/1684996), [174 km/h](https://www.korea.kr/news/reporterView.do?newsId=148955530), 180 km/h와는 맞는다.

시각표(2025년 4월)의 역 사이 시간은 운정중앙 4분, 킨텍스 4분 30초, 대곡 6분, 연신내 5분 30초, 서울역, 그리고 수서 6분 15초, 성남 7분, 구성 6분 30초, 동탄이다. 방향이 달라도 같다. `tests/driving/express.rs`가 역마다 이 시간 안에 닿는지 보고 남는 시간을 적는다. 시각표가 있으면 최대 출력으로 달리다가, 힘을 끊고도 제시간에 닿을 수 있게 되면 타행한다.

## 다른 노선

- 통근 전동차의 3.0, 3.5, 4.5: 위키백과의 차량 문서([공항철도](https://ko.wikipedia.org/wiki/공항철도_2000호대_전동차), [신분당선](https://ko.wikipedia.org/wiki/신분당선_D000호대_전동차), [경춘선](https://ko.wikipedia.org/wiki/한국철도공사_361000호대_전동차), [경강선](https://ko.wikipedia.org/wiki/한국철도공사_371000호대_전동차), [5](https://ko.wikipedia.org/wiki/서울교통공사_5000호대_전동차)~8호선, [9호선](https://ko.wikipedia.org/wiki/서울시메트로9호선_9000호대_전동차), [인천1](https://ko.wikipedia.org/wiki/인천교통공사_1000호대_전동차)). 서해선 391000호대와 서울 1~4호선의 차는 값을 찾지 못해 같은 것으로 보았다. 비상 감속은 전에 4.7이었다.
- 출력: 신분당선은 2,880 kW, 빈 차 229.5 t이다. 승객 62 t을 더하면(어림) 9.1 W/kg으로 쓰던 값과 같아 그대로 두었다.
- 지하 구간 주행저항 1.867 + 0.0359 V + 0.000745 V² kgf/t: ITX-청춘의 논문 식 2.2, [4호선 전동차의 주행 계산](https://koreascience.kr/article/JAKO200911764894332.pdf). 거의 땅속으로만 다니는 노선에 썼다. 2, 3호선의 바깥 구간도 같은 식을 쓴다.
- 바깥을 많이 달리는 노선: 자료의 식과 [1호선 시험](http://railway.or.kr/Papers_Conference/201611/pdf/KSR2016A140.pdf)이 서로 두 배쯤 다르고 쓰던 값이 그 사이라 그대로 두었다.
- 경전철과 자기부상: [경전철 보고서, 2021](https://www.codil.or.kr/filebank/original/RK/OTKCRK210764/OTKCRK210764.pdf) 26~30쪽. 의정부의 비상 감속은 1.8~3.0 m/s² 가운데 작은 값이다. 우이신설의 상용 감속은 위키백과에 4.32로 되어 있어 자료가 엇갈린다. 인천2는 [위키백과](https://ko.wikipedia.org/wiki/인천교통공사_2000호대_전동차)와 [차량도감](https://www.kric.go.kr/jsp/board/portal/sub02/rcd/railDogam6Detail.jsp?p_id=A030504001&seq=84).
- 의정부의 출력은 65 kW 8대와 만차 44.9 t에서 셈했다. 나머지 경전철은 출력을 그대로 두어, 가속이 커진 만큼 견인력이 일찍 줄어들기 시작한다.
