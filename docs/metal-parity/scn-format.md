# 장면 묶음(.scn) 형식, 버전 1

웹 장면 코드(`src/scene`, `src/train`)를 실행한 결과를 렌더러에 넘기는 형식이다. Node 덤프, 브라우저 덤프, 앱 안의 JavaScriptCore가 같은 직렬화 코드(`native/metal/js/host/pack.js`)를 쓰므로 파일과 실행 중 자료의 바이트 배치가 같다. 2026-12-19 기준 옥수역 운전실 포즈는 canvas 화소를 포함해 168 MB, 화소 없이 71 MB다. 첫 묶음은 전체이고 이후 묶음에는 바뀐 레코드만 들어간다.

## 컨테이너

| 위치 | 내용 |
|---|---|
| 0 | `SCN1` |
| 4 | u32 LE, JSON 바이트 수 N |
| 8 | u32 LE, 덩어리 바이트 수 |
| 12 | u32, 예비(0) |
| 16 | JSON(UTF-8) N바이트. 뒤를 16바이트 경계까지 공백으로 채움 |
| 그다음 | 이진 덩어리. 각 배열은 16바이트 경계에서 시작 |

배열 참조는 `{at, bytes, type, size, count}`이고, 정규화 정수일 때만 `normalized:true`가 붙는다. `at`은 덩어리 기준, `type`은 `f32 f64 f16 u32 i32 u16 i16 u8 i8`, `size`는 성분 수, `count`는 원소 수다.

## JSON

```
{version:1, full, seq, frame, state, native|null, chunks|null, library|null,
 geometry[], instances[], image[], texture[], target[], probe[],
 program[], material[], light[], draw[], moves|null, pass[],
 removed:{geometry[], instances[], image[], texture[], target[], probe[], material[], light[], draw[]}}
```

비어 있는 배열도 항상 쓴다. 같은 id의 레코드가 다시 오면 통째로 교체한다. 예외는 `ranges`가 있는 배열 갱신뿐이다. `removed`는 레코드 교체를 모두 적용한 뒤 처리한다. id는 three.js가 붙인 종류별 정수이고, 정렬 동률 판정에도 쓴다. 실행마다 달라질 수 있으므로 저장해 두고 비교하지 않는다.

- **geometry** `{id, version, attributes:{이름: 배열참조}, index:배열참조|null, groups:[[start,count,materialIndex]], range:[start,count|null], instanceCount:수|null, sphere:[x,y,z,r]|null, morph:{relative, attributes:{이름:[배열참조]}}|null}`. 인스턴스별 속성은 배열 참조에 `instanced:반복 수`가 붙는다. 인터리브 버퍼는 속성별로 풀어서 쓴다.
- **instances** `{id, version, count, matrix:배열참조(f32×16, 열 우선), color:배열참조(f32×3, 선형)|null, morph:{weights:배열참조, size}|null, sphere}`. id는 그리는 물체의 id다. `capacity`는 지금 배열에 잡아 둔 개수다. `ranges`가 없으면 새 배열이므로 버퍼를 다시 만든다. `ranges:{matrix, color}`가 있으면 기존 버퍼를 고친다. 값이 `[[시작 성분,성분 수]]`이면 그 구간들만 이어서 들어 있고, `null`이면 들어 있는 만큼을 처음부터 덮어쓴다. `morph`는 부분 갱신이 없고 레코드마다 전체가 온다.
- **image** `{id, version, kind, width, height, ...}`. 화소의 출처다. 여러 텍스처가 한 image를 공유한다.
  - `file`: `path`(`public/` 기준. jpg·png·webp·hdr)
  - `canvas`: `ops`(그리기 명령, 아래)와 `pixels`(RGBA8, 첫 행이 위, 비승산 알파. 없으면 `null`)
  - `data`: `pixels`와 `format`(`rgba r rg`), `type`(`u8 f16 f32`). 첫 행이 v=0
  - `target`: `target` id. 렌더 패스가 채움
- **texture** `{id, version, image, name, colorSpace:'srgb'|'linear', wrap:[s,t], mag, min, anisotropy, flipY, mipmaps, premultiply, channel, matrix[9]}`. wrap은 `repeat clamp mirror`, 필터는 `nearest linear nearest-mip-nearest linear-mip-nearest nearest-mip-linear linear-mip-linear`. matrix는 three.js `uvTransform`(열 우선).
- **target** `{id, kind:'2d'|'cube', width, height, type, samples, colorSpace}`
- **probe** 환경맵. `{id, kind:'equirect', image}`, `{id, kind:'cube', target}`, `{id, kind:'blend', base, station, weight, yaw}`. 사전 필터링은 렌더러가 한다.
- **program** `{id, hash, vertex, fragment}`. `hash`는 `vertex + \0 + fragment`의 64비트 식별값(16진 16자리)이고 장면과 실행 순서에 상관없이 같다. `id`는 묶음 안에서만 뜻이 있다. `ShaderLib` 원문에 `onBeforeCompile`을 적용한 GLSL이나 `ShaderMaterial`의 원문이다. `#include`는 풀지 않는다. 문자열이 같으면 같은 id를 쓴다. 렌더러가 이 원문을 번역해 실행하므로 바이트가 그대로여야 한다. 첫 묶음의 최상위 `library:{재질 종류 또는 background·backgroundCube·cube·equirect: {vertex, fragment}}`에는 고치지 않은 재질의 원문이, `chunks:{이름:문자열}`에 three.js `ShaderChunk` 전체가 들어 있다(이후 묶음에서는 `null`).
- **material** `{id, version, type, name, key, color[3], emissive[3], emissiveIntensity, roughness, metalness, opacity, transparent, alphaTest, side:'front'|'back'|'double', shadowSide|null, forceSinglePass, blending:'none'|'normal'|'additive'|..., blend|null, depthWrite, depthTest, depthFunc, colorWrite, vertexColors, fog, toneMapped, polygonOffset:[factor,units]|null, normalScale[2], bumpScale, aoMapIntensity, envMapIntensity, flatShading, size, sizeAttenuation, program:id|null, hash|null, maps:{이름:텍스처 id}, uniforms:{이름:값}, defines}`
  - 색은 선형이다. 없는 속성은 빠진다.
  - `key`는 `onBeforeCompile`이 있으면 `customProgramCacheKey()`, `ShaderMaterial`이면 `shader:이름`, 그 밖에는 빈 문자열이다. 이름 없는 함수 본문이 키인 경우에는 고친 GLSL 원문의 해시로 `src:해시`를 만들어 쓴다. 키가 같아도 원문은 다를 수 있으므로 프로그램은 `hash`로 구분한다.
  - `uniforms`에는 `onBeforeCompile`이 넣은 값과 `ShaderMaterial`의 값이 모두 들어 있다(차량 외판의 `railSize`, `railDoors`, `railMotion`, 자갈·침목의 `patina` 등). 여러 재질이 함께 쓰는 값도 매 묶음마다 비교해, 바뀌면 그 재질 레코드를 다시 보낸다.
  - 코드로 만든 텍스처(`makeGrain`의 `railNoise` 같은 `DataTexture`, `CanvasTexture`)도 `uniforms`와 `maps`에서 id로 참조하고 화소는 `image`에 담는다.
  - uniforms 값은 수, 참거짓, 수의 배열, `{texture:id}`, 또는 이들의 배열(`vec4[]` 등)이다.
- **light** `{id, type:'hemisphere'|'directional'|'spot'|'point', color[3], ground[3], intensity, position[3], target[3], distance, decay, angle, penumbra, shadow:{size[2],bias,normalBias,radius,camera:{...}}|null}`. 위치는 월드 좌표다. `shadow.camera`는 정사영이면 `{left,right,top,bottom,near,far}`, 원근이면 `{fov,aspect,near,far}`이다. 조명은 패스마다 켠 세기가 다를 수 있어 `pass.lights`가 이 레코드 전체를 담는다. 최상위 `light`는 비워 둔다.
- **draw** `{id, object, name, kind:'mesh'|'points'|'line'|'segments'|'loop'|'sprite', geometry, material, instances:id|null, range:[start,count]|null, world[16], group, order, layers, cast, receive, culled, morph:[...]|null, depth:재질 id|null}`
  - `range`는 재질 그룹의 구간이다. `geometry.range`와 겹치는 부분만 그린다.
  - 재질이 배열이면 지오메트리 그룹마다 draw를 하나씩 만든다. `id`는 draw의 식별자, `object`는 three.js 물체 id다.
  - `world`는 f64 정밀도의 열 우선 행렬이다. 카메라 위치를 뺀 뒤 f32로 내린다.
  - `group`은 groupOrder, `order`는 renderOrder다. 정렬과 절두체 제외는 렌더러가 three.js r187 규칙으로 한다. 제외에는 인스턴스가 있으면 `instances.sphere`(전체를 감싸는 구), 없으면 `geometry.sphere`를 쓴다.
- **moves** `{ids:배열참조(u32), world:배열참조(f64×16)}`. 행렬만 바뀐 draw다.
- **pass** 화면을 그리기 전에 배열 순서대로 실행한다. 마지막이 본 화면이다.
  `{name:'main'|'mirror'|'cctv'|'probe'|'target', target:{id,face,viewport[4]|null,scissor[4]|null}|null, clear, camera:{world[16], view[16], projection[16], fov, aspect, near, far, layers}, background:{color[3]}|{texture}|null, backgroundIntensity, backgroundRotation[3], backgroundBlurriness, environment:probe id|null, environmentIntensity, environmentRotation[3], fog:{color[3],density}|null, shadows, lights[], draws:배열참조(u32)}`
  - `draws`는 이 카메라의 레이어와 LOD를 통과해 보이는 draw id를 장면 순회 순서로 담는다. 바뀌지 않았으면 `null`이고 같은 이름·face의 직전 목록을 쓴다.
  - 카메라 행렬의 z 범위는 WebGL 규약(−1~1)이다. `shadows:false`이면 그림자 지도를 새로 그리지 않고 직전 것을 쓴다.
- **frame** `{exposure, daylight, high, size[2], mode, light:'day'|'dusk'|'night', weather, quality, elapsed, clock}`. 후처리(`Film`)의 입력과 장면 조건이다.
- **state** HUD와 음향이 읽는 운행 상태.

## 캔버스 명령

`ops`는 `[이름, 인자...]`의 배열이다. 메서드 호출은 `["fillRect",0,0,8,8]`, 속성 대입은 `["=fillStyle","#fff"]`로 쓴다. 객체 인자는 `{gradient:n}`, `{pattern:n}`, `{path:n}`, `{image:id}`, `{canvas:id}`, `{pixels:{width,height,data:배열참조}}`이고, n은 같은 목록에서 앞서 나온 `["#gradient",n,종류,인자...]`, `["#stop",n,위치,색]`, `["#pattern",n,원본,반복]`, `["#path",n,[명령...]]`를 가리킨다. 명령은 캔버스 생성 이후 전체가 아니라 직전 묶음 이후에 추가된 것이고, 크기가 바뀌어 지워졌으면 `reset:true`가 붙는다.

## 만들기

`node native/metal/scripts/scene-dump.mjs <포즈> [--engine node|chrome] [-o 파일]`. `node`는 캔버스 화소가 비고(`pixels:null`) 빠르다. `chrome`은 헤드리스 Chrome의 2D 캔버스로 화소까지 채운다. `.scn`은 커밋하지 않는다.
