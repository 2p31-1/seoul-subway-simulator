# 재질 대조 시험

웹 재질로 만든 작은 장면을 WebGL과 Metal에서 같은 입력으로 그려 화소를 비교한다. 전체 화면 비교(`run.mjs`)에서는 형상, 조명, 후처리의 차이가 섞이므로, 재질 셰이더와 텍스처가 맞는지는 여기서 먼저 확인한다.

## 흐름

1. `scripts/parity/materials/<분야>.ts`의 사례가 실제 `Surfaces` 재질로 물체를 만든다. 선로 사례는 실제 노선의 `trackSection`을 원점으로 옮겨 쓴다.
2. `materials/page.ts`가 `world.ts`의 값에 맞춘 조명, 그림자, 안개, 환경맵을 넣는다. 조건은 `day`, `tunnel`, `night`이다.
3. 헤드리스 Chrome의 `WebGLRenderer`가 선형 half-float 타깃에 그린다. 톤 매핑, MSAA, 후처리는 없다.
4. 같은 장면을 장면 호스트의 `Packer`로 [.scn](scn-format.md)에 담는다. 화면마다 렌더 타깃 패스가 하나씩 들어간다.
5. Metal 렌더러가 `.scn`의 타깃을 그려 half-float로 저장하고, 두 결과를 비교한다.

## 실행

```sh
(cd native/metal && cargo build --release --locked --target-dir target)
node scripts/parity/materials.mjs /tmp/mat rail              # 분야 전체
node scripts/parity/materials.mjs /tmp/mat rail/pier         # 사례 하나
node scripts/parity/materials.mjs /tmp/mat 'rail/cast*' --metal-only   # 저장해 둔 웹 결과와 다시 비교
```

`<장면>.<화면>.jpg`는 왼쪽부터 웹, Metal, 차이다. `summary.txt`의 값은 밝기의 제곱근에서 잰다. 어두운 터널의 오차도 밝은 곳과 비슷하게 잡기 위해서다. `>0.02`는 눈에 띄기 시작하는 차이의 화소 비율이고, `편향`은 RGB별 평균 차이(Metal − 웹)다.

## 사례 추가

```ts
export const cases:Case[]=[{
  id:'pier',
  light:['day','night'],
  shots:[{id:'near',eye:[4,2,5],at:[0,2,0],fov:45}],
  build:kit=>new T.Mesh(new T.BoxGeometry(2,6,2),kit.material('base')),
  prepare({light,root,scene,kit}){ /* 유니폼, 안개, 조명을 바꿀 때 */ }
}]
```

새 파일은 자동으로 목록에 들어간다. `kit`은 모든 사례가 함께 쓰므로 재질을 바꾸는 사례(젖음, 적설)는 맨 뒤에 둔다.

## 차이의 원인 좁히기

`prepare`에서 두 쪽에 똑같이 들어가는 재질의 `onBeforeCompile`을 바꾸면 셰이더의 중간값을 화소로 볼 수 있다. 예를 들어 `#include <opaque_fragment>` 뒤에 `gl_FragColor=vec4(material.roughness)`를 넣으면 거칠기를 비교한다. `customProgramCacheKey`와 `needsUpdate`도 함께 바꾼다.

`passes`는 CCTV처럼 사례가 가진 타깃에 그리는 추가 패스이고, 첫 화면 뒤에 실행된다. `steps`에 상태를 바꾸는 함수를 넣으면 순간마다 `<장면>-1.scn`, `<장면>-2.scn`이 생긴다. 바뀐 자료만 담으므로 처음 묶음부터 차례로 적용해야 한다.

## 움직임

`scripts/parity/updates.mjs`는 장면을 진행시켜 변경분 묶음을 이어 그린 화면과, 같은 순간의 전체 묶음을 처음부터 그린 화면을 비교한다. 신호·차량·보행자, 도로 칸과 건물 칸의 교체, 간판 아틀라스의 다시 그리기, 주야와 날씨 전환이 들어 있다. 두 화면은 같은 실행 파일이 그리므로 화소가 같아야 한다.

```sh
node scripts/parity/updates.mjs /tmp/updates                  # 모든 사례
node scripts/parity/updates.mjs /tmp/updates street skyline   # 일부
```

`prefs.time`은 새로 출발할 때만 읽으므로 사례에서는 운행 시계(`sim.environmentStart`)를 옮긴다.
