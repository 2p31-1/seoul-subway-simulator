# 나무와 풀을 굽는 도구

앱과 따로 짓는 개발 도구다. 나무와 풀의 모형을 만들고, 창 없이 그림으로 확인하고, 앱이 읽을 자료로
굽는다. 앱은 구운 자료만 읽으므로 앱을 짓는 데 이 도구는 필요 없다.

## 준비

나무 생성기 [telperion](https://github.com/DanielKillenberger/telperion)(MIT)을 받아 이 폴더에
`telperion`이라는 이름으로 둔다. 시험한 커밋은 `11717ddb27a9263b1f6915a8bbb9a9d62618b0e0`이다.

    git clone https://github.com/DanielKillenberger/telperion telperion
    git -C telperion checkout 11717ddb27a9263b1f6915a8bbb9a9d62618b0e0

Rust는 안정판의 최신이 필요하다(`run.sh`가 `rustup run stable`로 짓는다).

## 쓰는 법

| 명령 | 하는 일 |
| --- | --- |
| `./run.sh look <수종> --seeds 1,2` | 잎이 달린 나무와 맨가지를 그린다 |
| `./run.sh herbs [이름,…]` | 화단 식물의 그림과 삼각형 수를 낸다 |
| `./run.sh bake-herbs` | 화단 식물을 앱의 자료로 굽는다 |

그림은 `--out`으로 정한 폴더(없으면 `target/look`)에 남는다. 수종의 값은 `species/<수종>.values`에
있다. `/`로 시작하는 줄은 telperion의 값이고 나머지는 이 도구의 값이다.

## 나오는 자료

- `native/assets/art/flora-herbs.png`: 화단 식물의 잎과 꽃 그림 한 장(2048×2048)
- `native/metal/src/port/data/flora-herbs.bin`: 모형. 형식은 `src/bake.rs`에 적혀 있다
