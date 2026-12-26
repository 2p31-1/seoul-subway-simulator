# 8호선 별내~암사의 굴

2024년에 연 구간이다. [시운전 전면 영상](https://www.youtube.com/watch?v=NNj2ehp9ba8)으로 확인했다(3초 간격으로 읽음). 영상의 화면은 저장소와 앱에 넣지 않았다. 앱은 이 구간을 원형 단선 굴 두 개로 그리고 있었으나, 영상에서는 거의 전부가 두 선로를 함께 담은 아치 하나다. 코드는 `native/metal/src/port/scene/byeollae_bore.rs`에 있다.

| 구간 | 단면 | 영상으로 확인(시각) |
| --- | --- | --- |
| 별내 → 다산 | 별내 끝의 기둥 줄, 곧 아치 | [3초](https://www.youtube.com/watch?v=NNj2ehp9ba8&t=3s), [54초](https://www.youtube.com/watch?v=NNj2ehp9ba8&t=54s) |
| 다산 → 동구릉 → 구리 → 장자호수공원 | 아치. 역 앞뒤에만 짧은 상자와 기둥 | [75초](https://www.youtube.com/watch?v=NNj2ehp9ba8&t=75s), [123초](https://www.youtube.com/watch?v=NNj2ehp9ba8&t=123s), [156초](https://www.youtube.com/watch?v=NNj2ehp9ba8&t=156s) |
| 장자호수공원 → 한강 | 아치 | [207초](https://www.youtube.com/watch?v=NNj2ehp9ba8&t=207s) |
| 한강 밑 | 큰 굴 하나를 천장까지 닿는 벽으로 나눔. 벽 발치에 좁은 턱, 등은 바깥벽에만 | [225초](https://www.youtube.com/watch?v=NNj2ehp9ba8&t=225s), [246초](https://www.youtube.com/watch?v=NNj2ehp9ba8&t=246s) |
| 한강 → 암사역사공원 | 아치, 역 앞에서 기둥 있는 상자 | [249초](https://www.youtube.com/watch?v=NNj2ehp9ba8&t=249s), [267초](https://www.youtube.com/watch?v=NNj2ehp9ba8&t=267s) |
| 암사역사공원 → 암사 | 기둥 있는 상자. 옛 선로와 만나는 곳만 기둥이 없음 | [285초](https://www.youtube.com/watch?v=NNj2ehp9ba8&t=285s), [306초](https://www.youtube.com/watch?v=NNj2ehp9ba8&t=306s) |

- **자리는 추정이다.** 영상은 배속이고 배율이 적혀 있지 않다. 두 역 사이를 고른 속도로 달리고 앞뒤 160 m에서 빨라지고 느려진다고 보아 시각을 거리로 바꾸었다. 이 셈은 다섯 구간의 길이와 두세 초 안에서 맞는다. 단면이 바뀌는 자리는 50 m쯤 어긋날 수 있다.
- **한강 밑의 길이 1.2 km는 공표값이다.** [서울시 자료](https://news.seoul.go.kr/citybuild/archives/523540)가 암사동과 토평동 사이의 쉴드 공법 구간으로 적었다. 영상으로 셈한 길이는 1.15 km쯤이다. 시작과 끝은 영상에서 셈한 자리의 가운데에 맞추었다.
- **궤도:** 별내부터 옛 선로와 만나는 곳까지 침목이 없는 콘크리트 바닥에 체결 블록만 있다. 그 남쪽은 침목이 있다([312초](https://www.youtube.com/watch?v=NNj2ehp9ba8&t=312s)).
- **두 선로 사이:** 아치 안에는 낮은 점검 통로와 고리 모양 난간이 있다. 난간의 간격은 앱의 다른 노선 것을 그대로 썼고 이 노선에서 재지 않았다.
- **승강장:** 별내부터 암사역사공원까지 여섯 역의 선로 사이에 네모 콘크리트 기둥이 있다. 암사역사공원의 것은 아래쪽이 청회색이다. 굵기와 간격은 공용 모델의 값이다.

## 앱에서 줄이거나 바꾼 것

- 아치와 가운데 벽의 모양은 9호선에 쓰던 공용 단면이다. 한강 밑은 실제로는 원형에 가까운 굴이지만 앱의 아치는 옆벽이 곧다.
- 피난 통로는 실제보다 좁다. 앱의 두 선로 간격 3.86 m 안에서 차량 한계를 지키기 위해서다.
- 별내 끝의 분기기, 영상에 잠깐 비치는 신호기와 기기함은 옮기지 않았다.
