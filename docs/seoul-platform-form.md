# 지하 승강장의 방 모양

천장 단면, 바닥 무늬, 벽 하단처럼 역마다 다른 방의 모양이다. 벽·기둥·안전문의 [공용 마감](seoul-underground-platforms.md) 위에 더한다. 고르는 값은 [자료 파일](../src/seoul/platform-form.json), 코드는 [platform-form.ts](../src/scene/stations/platform-form.ts)에 있다.

**모든 높이와 폭은 사진 추정이다.** 안전문 문짝 높이(약 2.1 m)를 기준으로 어림했고 현장에서 재지 않았다.

## 자료 항목

| 항목 | 뜻 |
|---|---|
| ceiling | flat 평천장, cove 뒷벽에서 이어지는 곡면, gable 박공, raised 가운데가 솟은 천장, vault 가운데 원통, scoop 가운데가 낮은 천장, cavern 전체를 덮는 아치 |
| height | 승강장 바닥에서 낮은 천장까지의 높이. 적지 않으면 3.3 m |
| panel, inner | 천장 판과 가운데 부분의 색. 적지 않으면 [역별 자료](seoul-station-survey.md)의 천장색 |
| floor | checker 0.4 m 흑백 돌, fan 지름 0.6 m 부채꼴로 놓은 작은 돌, patch 0.3 m 점토 타일에 다른 색 조각 |
| stripe | 승강장을 따라 놓인 돌 띠 두 줄의 색. 띠의 자리와 폭은 공용 모형이다. |
| upper | 노선색 띠 위쪽 타일의 색 |
| dado, dadoHeight | 벽 하단 석재의 색과 높이 |
| lamps | cone 매달린 원뿔등 |
| between | 두 선로 사이를 막은 벽의 색 |

선로 위 천장은 전차선 공간을 위해 그대로 높게 두고, 승강장 가장자리에 막음판을 세운다. 계단이 올라가는 자리는 천장을 비운다.

## 사진에서 확인한 역

| 계통 | 번호 | 역 | 판독 | 사진 |
|---|---|---|---|---|
| K5 | 534 | 종로3가 | 박공 천장. 양쪽 낮은 천장 사이로 경사면 두 장이 마루에서 만나고, 경사를 따라 형광등이 이어진다. | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-534-Jongno-3ga-station-platform-20180915-123402.jpg) [2](https://commons.wikimedia.org/wiki/File:20260717_5%ED%98%B8%EC%84%A0_%EC%A2%85%EB%A1%9C3%EA%B0%80%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| K5 | 536 | 동대문역사문화공원 | 가운데가 솟은 노란 간접조명 천장과 매달린 큰 원뿔등, 양쪽 낮은 천장의 매입등 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-536-Dongdaemun-history-and-culture-park-station-platform-20180915-115406.jpg) [2](https://commons.wikimedia.org/wiki/File:20250708_5%ED%98%B8%EC%84%A0_%EB%8F%99%EB%8C%80%EB%AC%B8%EC%97%AD%EC%82%AC%EB%AC%B8%ED%99%94%EA%B3%B5%EC%9B%90%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| K5 | 510 | 방화 | 가운데 원통형 천장과 턱 뒤의 간접조명 | [1](https://blog.hamatokotan.com/station/kr/banghwa/) |
| K5 | 533 | 광화문 | 가운데 낮은 천장이 양쪽으로 둥글게 말려 올라감, 청록색 판 | [1](https://commons.wikimedia.org/wiki/File:Seoul_subway_5_Gwanghwamun_station_platform.jpg) [2](https://commons.wikimedia.org/wiki/File:Seoul_subway_5_Gwanghwamun_Station_Platform1.jpg) |
| K5 | 518 | 까치산 | 뒷벽에서 천장으로 둥글게 이어짐 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-518-Kkachisan-station-platform-20180915-172558.jpg) [2](https://commons.wikimedia.org/wiki/File:Seoul-metro-518-Kkachisan-station-platform-20181121-105214.jpg) |
| K5 | 530 | 애오개 | 벽 모서리가 둥근 천장 | [1](https://commons.wikimedia.org/wiki/File:Aeogae_Station_4.jpg) [2](https://commons.wikimedia.org/wiki/File:Aeogae_Station_5.jpg) |
| K5 | 540 | 왕십리 | 뒷벽에서 이어지는 녹색 곡면 | [1](https://m.blog.naver.com/qkrtmdwns0x/222624363301) |
| K5 | 552 | 고덕 | 흰 돌과 검은 돌의 체크 바닥 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-552-Godeok-station-platform-20180914-123614.jpg) [2](https://m.blog.naver.com/qkrtmdwns0x/222657286384) |
| K5 | 538 | 신금호 | 높이 약 1.1 m의 석재 벽 하단 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-538-Singeumho-station-platform-20180914-074524.jpg) [2](https://commons.wikimedia.org/wiki/File:Seoul-metro-538-Singeumho-station-platform-20180914-074744.jpg) |
| K5 | 524 | 영등포시장 | 높이 약 1.1 m의 석재 벽 하단과 난간 | [1](https://commons.wikimedia.org/wiki/File:Yeongdeungpo_Market_Station_platform_in_2018.jpg) [2](https://commons.wikimedia.org/wiki/File:20260726_%EC%98%81%EB%93%B1%ED%8F%AC%EC%8B%9C%EC%9E%A5%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| K6 | 611 | 역촌 | 뒷벽에서 천장으로 이어지는 곡면 | [1](https://commons.wikimedia.org/wiki/File:%EC%97%AD%EC%B4%8C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A52.jpg) [2](https://commons.wikimedia.org/wiki/File:%EC%97%AD%EC%B4%8C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.JPG) |
| K6 | 613 | 독바위 | 같음 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-613-Dokbawi-station-platform-20191022-110236.jpg) |
| K6 | 614 | 연신내 | 같음 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-614-Yeonsinnae-station-platform-20191021-092226.jpg) |
| K6 | 615 | 구산 | 같음 | [1](https://commons.wikimedia.org/wiki/File:Q490250_Gusan_A02.jpg) |
| K6 | 622 | 합정 | 같음 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-622-Hapjeong-station-platform-20191022-081134.jpg) [2](https://commons.wikimedia.org/wiki/File:%ED%95%A9%EC%A0%95%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| K6 | 631 | 한강진 | 같음 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-631-Hangangjin-station-platform-20181126-162100.jpg) |
| K6 | 640 | 고려대 | 같음 | [1](https://commons.wikimedia.org/wiki/File:%EA%B3%A0%EB%A0%A4%EB%8C%80%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A51.JPG) [2](https://commons.wikimedia.org/wiki/File:Goryodae03.jpg) |
| K6 | 632 | 버티고개 | 선로와 양쪽 승강장을 한 번에 덮는 아치와 선로 사이의 굽은 전차선 기둥. 안전문 설치 전 사진이다. | [1](https://commons.wikimedia.org/wiki/File:Beoti06.jpg) [2](https://commons.wikimedia.org/wiki/File:Beoti07.jpg) |
| K5 | 529 | 공덕 | 어두운 바닥 띠 | [1](https://commons.wikimedia.org/wiki/File:529gongdeok.jpg) |
| K6 | 627 | 효창공원앞 | 짙은 바닥 띠 | [1](https://m.blog.naver.com/qkrtmdwns0x/222609636490) |
| K6 | 639 | 안암 | 붉은 바닥 띠 | [1](https://commons.wikimedia.org/wiki/File:Anam-S6-S.JPG) [2](https://commons.wikimedia.org/wiki/File:Anam-pf.jpg) |
| K6 | 621 | 망원 | 노선색 띠를 경계로 아래는 노란 타일, 위는 흰 타일 | [1](https://commons.wikimedia.org/wiki/File:Q490301_Mangwon_A02.jpg) |
| K5 | 553 | 상일동 | 회분홍 작은 돌을 부채꼴로 놓은 바닥 | [1](https://commons.wikimedia.org/wiki/File:%EC%83%81%EC%9D%BC%EB%8F%99%EC%97%AD_01.jpg) |
| K5 | 543 | 장한평 | 점토색 타일 바닥. 흰 줄과 올리브·회색 조각이 섞여 있다. | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-543-Janghanpyeong-station-platform-20180915-075956.jpg) |

### 선로 사이 기둥과 선로 건너편 벽

상대식 역 가운데 안전문 설치 전 사진에서 두 선로 사이의 기둥 줄이 보이는 역에 `pier`를 넣었다. `skirt`는 섬식 승강장에서 보이는 건너편 벽의 색 띠다.

| 역 | 모양 |
|---|---|
| 5호선 애오개 | 살구색 둥근 기둥 |
| 5호선 여의도 | 회분홍 각기둥 |
| 5호선 아차산 | 연두색 각기둥 |
| 5호선 둔촌동 | 짙은 회녹색 각기둥 |
| 6호선 증산 | 녹색 각기둥 |
| 6호선 합정 | 금속판을 두른 둥근 기둥 |
| 6호선 공덕, 한강진 | 노란 각기둥, 아래쪽은 다른 색 |
| 6호선 안암 | 분홍색 각기둥 |
| 6호선 고려대, 태릉입구 | 밝은 회색 각기둥 |
| 6호선 삼각지 | 갈색 벽, 아래 청록 띠 |
| 6호선 녹사평 | 밝은 회색 벽, 아래 분홍 띠 |

약수는 두 선로 사이가 기둥 줄이 아니라 벽이다. [안전문 설치 전 사진](https://commons.wikimedia.org/wiki/File:Yaksu2.jpg)에서 선로 하나 건너에 회색 판과 벽기둥이 이어진 벽이 보이고, 다른 승강장은 보이지 않는다. `between`으로 벽을 넣었다. 벽 두께 0.26 m는 모형 선로 간격에 맞춘 값이고 벽기둥 간격 6 m는 사진 추정이다. 두 선로의 높이가 실제로 같은지는 확인하지 못했다.

`outer`는 섬식 승강장 건너편 벽의 이음새와 단면이다.

| 역 | 모양 |
|---|---|
| 5호선 여의나루, 광화문, 을지로4가, 동대문역사문화공원 | 위쪽이 선로로 휘어 들어오는 세로 판(`curve`) |
| 6호선 광흥창, 녹사평, 이태원, 창신 | 같은 모양 |
| 6호선 삼각지 | 같은 모양, 휘어진 부분은 청록색 |
| 6호선 응암 | 곧은 세로 판(`joints`) |
| 5호선 서대문, 충정로 | 가로 줄이 있는 벽(`lines`). 서대문은 갈색, 충정로는 연두색이다. |
| 5호선 종로3가 | 곧은 연두색 세로 판(`joints`) |

가운데가 솟은 역(종로3가, 동대문역사문화공원, 방화)의 기둥은 사진처럼 낮은 천장 밑에서 끝난다. 모형 승강장은 폭이 8.6m라 솟은 칸이 실제 비율보다 좁고, 칸의 높이도 폭에 맞춰 줄였다. 동대문역사문화공원 기둥은 아래 약 0.95m가 크림색이다(사진 추정).

종로3가 승강장 기둥에는 주황 띠 위에 파란 띠(`band`)를 하나 더 둘렀다.

판 폭 1.4 m, 휘기 시작하는 높이(레일 위 3.7 m), 위쪽이 들어온 거리(0.95 m)는 사진에서 추정한 공통 값이다.

모형의 두 선로는 중심 간격이 3.86 m로 고정되어 있어 기둥의 선로 직각 방향 두께를 0.34 m로 줄였다. 실제 기둥은 이보다 두껍다. 기둥 간격 5.6 m(둥근 기둥 6.3 m)는 사진에서 추정했다.

5·6호선의 나머지 지하역은 평천장(flat)으로 두었다. 이 역들은 승강장 사진에서 안전문 상부 바로 위에 천장이 보인다는 공통점만 확인했고, 역마다 높이를 따로 읽지 않았다.

## 가운데 벽이 있는 섬식 승강장

신금호 승강장은 사진마다 한쪽이 안전문, 다른 쪽이 벽이다. 벽에 붙은 역명판의 다음 역 화살표가 [행당 방면](https://blog.hamatokotan.com/station/kr/singeumho/)과 [청구 방면](https://commons.wikimedia.org/wiki/File:Q498121_Singeumho_A01.jpg)에서 모두 오른쪽을 가리킨다. 우측통행에서 벽을 보고 섰을 때 열차가 오른쪽으로 떠나려면 벽이 두 선로 사이에 있어야 한다. 상대식인 역촌, 안암, 망원의 벽 역명판은 모두 왼쪽을 가리킨다. 그래서 신금호를 가운데가 벽으로 나뉜 섬식으로 두었다(`core`, `src/scene/stations/centre-wall.ts`).

벽 아래 1.1 m는 석재, 위는 회색 금속판이고 보라색 역명판이 약 19 m마다 붙는다. 기둥은 없다. 벽 두께 1.8 m와 승강장 폭 3.4 m는 모형 섬의 폭 8.6 m에 맞춘 값이며 실측이 아니다.

광흥창은 두 굴에 승강장이 하나씩 들어 있다. [승강장 사진](https://commons.wikimedia.org/wiki/File:SMRT_Seoul_Subway_Line_6_Gwangheungchang_Station.jpg)에서 벽이 머리 위로 휘어 천장이 되고, [다른 사진](https://blog.hamatokotan.com/station/kr/gwangheungchang/)에는 벽이 끝나는 자리의 굽은 단면이 보인다. 벽 역명판 화살표도 [오른쪽](https://commons.wikimedia.org/wiki/File:Seoul-metro-624-Gwangheungchang-station-sign-20191022-073806.jpg)이다. 같은 모듈의 `coreShape: "bore"`로 만들었다.

## 응암순환 구간

역촌, 불광, 독바위, 연신내, 구산은 한 방향으로만 다니는 선로 하나에 승강장 하나가 붙어 있다. [역촌](https://commons.wikimedia.org/wiki/File:%EC%97%AD%EC%B4%8C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.JPG)과 [독바위](https://commons.wikimedia.org/wiki/File:%EB%8F%85%EB%B0%94%EC%9C%84%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.JPG), [불광](https://commons.wikimedia.org/wiki/File:Bulgwang_Station_6.jpg) 사진에서 선로 바로 건너편이 벽이다. 모형은 이 구간을 선로 하나인 굴과 한쪽 승강장으로 만든다.

문이 열리는 쪽은 안전문 머리판에서 읽었다. 안전문을 보고 섰을 때 다음 역이 오른쪽이면 승강장이 열차 오른쪽, 왼쪽이면 열차 왼쪽에 있다. [불광](https://commons.wikimedia.org/wiki/File:Seoul-metro-612-Bulgwang-station-sign-20191022-120246.jpg)과 [독바위](https://commons.wikimedia.org/wiki/File:Seoul-metro-613-Dokbawi-station-sign-20191022-110122.jpg)는 왼쪽, [역촌](https://commons.wikimedia.org/wiki/File:Seoul-metro-611-Yeokchon-station-sign-20191022-105132.jpg), [연신내](https://commons.wikimedia.org/wiki/File:Seoul-metro-614-Yeonsinnae-station-sign-20191021-092056.jpg), [구산](https://commons.wikimedia.org/wiki/File:Seoul-metro-615-Gusan-station-sign-20191022-113012.jpg)은 오른쪽이다. 승강장 폭 5 m는 사진 추정이다.

[새절](https://commons.wikimedia.org/wiki/File:%EC%83%88%EC%A0%88%EC%97%AD_%EB%B4%89%ED%99%94%EC%82%B0%ED%96%89_%EC%8A%B9%EA%B0%95%EC%9E%A5-2.jpg)은 두 선로 사이에 노란 기둥이 서고 그 너머에 다른 승강장이 보여 상대식으로 두었다. 안전문 머리판의 [다음 역](https://commons.wikimedia.org/wiki/File:Seoul-metro-616-Saejeol-station-sign-20191022-095820.jpg)도 오른쪽이다.

## 남은 차이

- 강동과 상일동은 실제로 승강장이 여러 개지만 모형은 섬식 하나다.
- 신금호와 광흥창 가운데 벽의 두께와 두 승강장을 잇는 통로의 자리는 확인하지 못했다. 모형은 계단 둘레만 트여 있다.
- 버티고개 전차선 기둥의 간격 5.6 m와 굵기는 사진에서 추정한 값이다.
- 상일동과 장한평 바닥의 무늬 배치는 사진 속 한 부분을 보고 되풀이한 것이다.
- 약수는 선로 바로 건너편에 벽이 있는 사진이 있으나 모형은 두 선로를 사이에 둔 상대식이다.
- 새절에는 벽을 마주 본 선로가 하나 더 있는 사진이 있다. 모형은 본선 두 선로와 상대식 승강장만 둔다.
- 응암 승강장 일부에도 한쪽이 벽인 구간이 있으나 모형은 트인 섬식이다.
