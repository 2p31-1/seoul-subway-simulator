# 웹 셰이더 번역

Metal판은 웹의 GLSL을 WGSL로 자동 번역해 쓴다. three.js의 기본 재질, `onBeforeCompile`로 고친 재질, `ShaderMaterial`, 환경맵 필터, 후처리가 모두 대상이다. 빌드에 Node.js는 필요 없다. 원문은 저장소에 자료로 들어 있다.

## 흐름

1. 원문은 `native/metal/src/render/web/shaders/`에 둔다. `three.json`은 three.js r185의 기본 재질과 `ShaderChunk`, 환경맵 필터, DFG 표이고 `glsl/`은 후처리, 구름·비, 젖은 땅의 GLSL이다. 화면을 바꾸려면 `glsl/`의 파일을 고친다.
2. 고친 재질의 원문은 [장면 묶음](scn-format.md)의 `program` 레코드로 온다.
3. `render/web/shaders/program.rs`가 `WebGLProgram`과 같은 규칙으로 `#define`, 조명 개수, `#include`, 반복문 펼치기를 적용한다.
4. `render/web/shaders/glsl.rs`가 최종 GLSL을 옮긴다.
   - 매크로를 풀고 `main`에서 닿지 않는 선언을 버린다.
   - 결합 샘플러를 텍스처와 샘플러로 나눈다. 샘플러를 인자로 받는 함수는 샘플러마다 사본을 만든다.
   - 낱개 유니폼을 바뀌는 주기에 따라 세 묶음으로 모은다: 패스(0), 재질(1), 물체(2).
   - `bool` 유니폼은 정수로, 실수 배열은 `vec4` 배열로 담는다.
   - naga의 GLSL 해석기에 넘기고, 검증한 결과를 WGSL로 쓴다. 유니폼의 바이트 위치도 naga에서 읽는다.

화면 좌표는 WebGL과 같게 유지한다. 정점 셰이더 끝에서 y를 뒤집고 z를 0~1로 옮기므로 렌더 타깃의 0행이 아래쪽이 된다. 텍스처 좌표, `gl_FragCoord`, `dFdy`의 부호는 그대로 맞고, 앞면의 감김 방향은 반대가 된다. 화면에 낼 때 한 번 뒤집는다.

`dFdx`나 `texture`를 조건 분기 안에서 쓰는 웹 셰이더가 있어 미분 균일성 검사는 끈다. 분기 경계의 값은 WebGL에서도 정해져 있지 않다.

### 삼각형 사이의 미분

Apple GPU는 색인으로 이어진 작은 삼각형들의 2×2 화소 묶음을 합쳐 음영한다. 합쳐진 묶음에서는 `dFdx`·`dFdy`가 삼각형 안의 기울기가 아니라 이웃 삼각형 화소와의 차이가 된다. three.js는 법선의 미분으로 거칠기를 높이므로, 합치지 않는 웹 화면과 비교하면 레일 머리 같은 모서리의 반사가 점선처럼 달라진다.

조각 셰이더가 `discard`, 깊이 출력, 샘플 마스크 출력, 무게중심 좌표 가운데 하나를 쓰면 합치지 않는다. Chrome의 ANGLE은 샘플 마스크를 출력한다. 삼각형 번호(`primitive_index`)는 효과가 없다. 번역기는 미분을 쓰는 셰이더에 결과를 바꾸지 않는 무게중심 좌표 읽기를 넣는다. `SHADER_BARYCENTRICS`가 없는 기기에서는 넣지 않는다.

### 깊이의 반올림

서울 장면의 좌표는 원점에서 수십 km까지 간다. 단정밀도 행렬 곱에서 큰 항이 상쇄되면 깊이 오차가 그림자 편향만큼 커지므로, 웹과 같은 무늬를 얻으려면 계산 순서도 같아야 한다. ANGLE은 깊이를 0~1로 옮기는 식을 실행 중의 값으로 감싼다. 같은 식을 상수로 쓰면 컴파일러가 앞의 행렬 곱과 묶어 다시 정리한다. 그래서 번역기는 늘 0인 유니폼 `web_depth`로 식을 가린다.

그림자 좌표(`vSpotLightCoord`, `vDirectionalShadowCoord`)의 행렬 곱은 성분마다의 합으로 풀어 적는다(`glsl.rs`의 `shadow_sums`). 행렬과 벡터의 곱으로 두면 Metal이 Chrome과 다른 순서로 더해, 원점에서 28 km 넘게 떨어진 인천공항2터미널, 가평, 초월, 구래의 터널에서 침목과 기둥의 자기 그림자가 웹과 다른 자리에 생긴다. 풀어 적은 뒤 가평과 초월의 터널 140장에서 밝기가 20단계 넘게 다른 화소가 장당 774개와 390개에서 0개가 되었다.

정점 자리(`gl_Position`)의 곱은 풀지 않는다. 지금의 곱이 Chrome과 같은 자리를 내고, 풀거나 wgpu가 켜는 `preserveInvariance`를 끄면 많은 장면에서 물체의 외곽이 조금 움직인다(24단계 넘게 다른 화소가 한 장면에 많게는 2,600개). 다만 한 평면에 겹친 두 면의 앞뒤는 여전히 웹과 다를 수 있다([개화 둑](port-west.md)).

## 확인

```sh
node scripts/parity/shaders.mjs /tmp/web-programs cab-k3-oksu front-cheongdam-night
cd native/metal
WEB_SHADERS=/tmp/web-programs cargo test --release --locked --target-dir target web::
```

첫 명령은 헤드리스 Chrome으로 웹 기준 화면을 그리며 실제로 링크된 프로그램을 쌍으로 저장한다. 시험은 그 쌍을 모두 번역하고 naga로 검증한다. `WEB_SHADERS`가 없으면 기본 재질, 후처리, 환경맵 필터만 시험한다.

2026년 12월 19일, 커밋 46893019의 웹 화면 기준으로 포즈 13개에서 프로그램 174쌍을 모아 전부 통과했다. 포즈는 `cab-k3-oksu`, `cab-k2-gangnam`, `front-dongho-rain`, `front-cheongdam-night`, `front-hanyang`, `ext-ke-cheongna`, `drone-yongsan`, `drone-gaehwa`, `drone-jeongok`, `drone-seongsu-snow`, `saloon-k3`, `drone-hangang-dusk`, `world-konkuk-platform`이다.

이 시험은 번역과 검증까지만 확인한다. 화소가 같은지는 [재질 대조 시험](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/docs/metal-parity/materials.md)과 같은 포즈의 화면 비교로 확인한다.

## 재질별 재정의

번역 결과가 웹과 다르게 나오는 재질은 `render/web/skins.rs`에서 키별로 고친다. 키는 `customProgramCacheKey()`의 값이고 `ShaderMaterial`은 `shader:이름`이다. 분야별 파일에 `pub const SKINS: &[Skin]`을 두고 `skins.rs`의 `ALL`에 등록하면, `patch`가 조립이 끝난 GLSL 한 쌍을 번역 직전에 고친다. 지금 등록된 재질은 없다.

## 제한

- `gl_PointSize`와 `gl_PointCoord`는 wgpu에 대응하는 기능이 없다. 점은 사각형으로 펼쳐 그려야 한다.
- 태양광 다단 그림자, 점광원 그림자, 투과, 클리핑 평면, 스키닝은 웹 장면에서 쓰지 않아 개수를 0으로 고정했다.
