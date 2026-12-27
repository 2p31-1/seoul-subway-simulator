# Rust 이식

웹 장면 코드를 Rust로 옮겨 앱에서 JavaScript 실행을 없애는 작업의 기준이다. JavaScriptCore로 실행하는 웹 장면([host.md](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/docs/metal-parity/host.md))은 비교의 정답으로 쓴다.

## 원칙

1. **출력은 웹과 비트까지 같다.** 정점, 인덱스, 인스턴스, 재질 값이 대상이다. 다르면 허용오차와 이유를 이 문서에 적는다.
2. **실행 경로에 흉내 계층을 두지 않는다.** three.js 객체 그래프, 문자열 키 조회, `.scn` 직렬화를 쓰지 않는다. 장면 코드는 GPU에 그대로 올릴 수 있는 버퍼를 만들어 렌더러에 넘긴다.
3. **연산 순서는 결과가 달라질 때만 지킨다.** f64로 계산해 f32로 저장하는 시점, 난수를 쓰는 순서, 정렬의 안정성, 그리기 순서가 여기에 든다. `a*b*c`와 `a*(b*c)`는 다른 값이다. `mul_add`는 쓰지 않는다. 그 밖의 구조는 자유롭게 고친다.
4. **`Math.*`는 `js::*`를 쓴다.** `f64::sin`, `powf`, `hypot`, `round`, `min`, `max`는 JavaScript와 값이 다르다. `+ - * / %`, `sqrt`, `abs`, `floor`, `ceil`은 같다.
5. 60 m 칸은 작업 스레드에서 만든다. 칸을 만드는 자료(`Course`, `Surfaces`, 지형)는 `Send + Sync`여야 하므로 `Rc`, `thread_local`을 쓰지 않는다.
6. 45회차부터는 Rust판만 고친다. 웹과 달라지는 모듈은 아래의 [기준값](#기준값)을 새로 정하고 까닭을 커밋에 적는다.

### Math의 기준은 Chrome이다

Node 26은 V8 14.6의 fdlibm을, Chrome 158은 V8 15.8의 LLVM libc를 쓴다. 그래서 같은 입력에도 끝자리가 다르다. 20만 표본에서 `sin` 3.3%, `atan2` 17%, `exp` 7.9%가 달랐고 `pow`와 `hypot`은 같았다. 웹 화면은 Chrome이 그리므로 Chrome의 값을 따른다.

`seoul-math` 크레이트를 Chrome 158에서 기록한 값과 함수마다 100만 표본씩 비교해 21개 함수가 모두 같다. LLVM의 함수는 대부분 정확 반올림이라 같은 성질의 `pxfm` 크레이트를 쓰고, 그렇지 않은 `atan`만 LLVM의 식을 옮겼다. 오라클은 이 크레이트를 WebAssembly로 빌드해 Node의 `Math.*`를 바꾼다. `tanh`만은 WebAssembly에서 0.3%가 1 ulp 다르며, 장면 코드는 쓰지 않고 환승곡만 쓴다.

```sh
node scripts/port/math-truth.mjs /tmp/truth          # Chrome의 값을 기록
PORT_MATH_TRUTH=/tmp/truth cargo test -p seoul-math --release -- --ignored --nocapture
```

## 구조

`native/metal/src/port/`는 독립 크레이트 `seoul-port`다. wgpu를 쓰지 않아 따로 빌드하고 시험한다. 앱이 이 크레이트를 쓰며 반대 방향의 의존은 없다. 그래서 장면이 읽는 `src/course.ts`, `src/lines.ts`, `src/simulation.ts`, `src/seoul/*`도 여기에 둔다.

| 파일 | 내용 |
|---|---|
| `geom/` | 벡터·행렬·곡선 값, 도형 생성, `Geometry`(정점 `Vec<Vertex>`와 색인) |
| `model.rs` | 렌더러에 넘기는 형: `Model`, `Draw`, `Instance`, `CoachVertex`, `SceneSink` |
| `material.rs` | 재질 키 `Mat`, 재질 값 `Material`, 재질표 `Surfaces` |
| `texture.rs` | 텍스처 값 `Texture` |
| `scene/geometry.rs` | 한 칸을 모으는 `Batch`, 난수 |
| `js.rs`, `math/` | JavaScript와 같은 수치 함수, `step`을 더해 가는 반복자 `upto`, `through` |
| `memo.rs` | 노선에 딸린 계산 결과 |

웹 모듈 하나가 Rust 파일 하나다. `src/scene/koreanSigns.ts`는 `port/scene/korean_signs.rs`다. 모든 모듈의 파일과 `mod` 선언은 이미 있으니 담당자는 자기 파일만 바꾼다. 다른 모듈이 부르는 함수는 본문이 `todo!()`여도 서명을 먼저 커밋한다. **공용 브랜치에는 빌드되는 모듈만 올린다.**

```sh
CARGO_TARGET_DIR=<작업 폴더마다 다른 폴더> cargo test -p seoul-port      # native/metal에서
```

여러 작업 폴더가 빌드 폴더를 함께 쓰면 안 된다. 상대 경로가 같은 크레이트를 같은 것으로 보아, 소스에 오류가 있어도 다른 폴더의 결과로 통과한다.

## 쓰는 법

```rust
use crate::{course::Course, geom::*, js, lines::{mix, smoothstep}, material::{Mat, Material, mat}, scene::geometry::*};

const MOSAIC: Mat = mat("oksu-mosaic");   // 이름의 해시. 컴파일할 때 계산된다
```

- **재질 키.** `materials.ts`의 재질은 `Mat::STEEL`처럼 상수가 있다. 모듈에만 쓰는 재질은 자기 파일에 `mat("웹 이름")` 상수를 둔다. 표지는 만들 때 `kit.sign(이름, &texture, 0.92)`이 돌려주는 `Mat`을 들고 다닌다. 조회는 `finish()`에서 묶음마다 한 번뿐이다.
- **재질 값.** `kit.set("oksu-web", Material { roughness: 0.6, ..Material::standard() })`. 웹이 재질표에 넣지 않고 바로 쓰는 재질은 `kit.set_apart`로 만든다. `set`은 웹의 `Surfaces.set`처럼 모든 재질을 양면으로 바꾼다. 고칠 때는 `kit.edit(key, 정점색 사본인가, |m| m.opacity = 0.5)`. 렌더러는 바뀐 키만 다시 읽는다.
- **셰이더.** `onBeforeCompile`의 GLSL은 옮기지 않는다. 앱을 빌드할 때 웹 원문을 번역해 넣는다. 이식 코드는 이름과 값만 준다. `material.with_program(Program("seoul-ballast"), vec![("patina", (&texture).into())])`. 이름은 웹의 `customProgramCacheKey` 값이거나 `ShaderMaterial`의 이름이다.
- **재질 순서.** 불투명한 물체는 그리기 순서가 같으면 재질이 만들어진 순서로 그린다. 깊이가 같은 면에서는 이 순서가 화면에 드러난다. `Surfaces::made`가 그 번호다. 작업 스레드에서 처음 만드는 재질은 실행마다 번호가 달라질 수 있으며, 아직 해결하지 않았다.
- **그림자용 재질과 날씨.** `customDepthMaterial`은 `Draw::depth`, 젖음과 눈의 정도는 `Material::weather`에 둔다. 셰이더 이름은 렌더러가 둘을 합쳐 정한다.
- **도형.** `Arc::new(BoxGeometry(&[1., 2.]).translate(0., 1., 0.).bound())`. 뒤쪽 인자를 생략하면 three.js의 기본값이다. 모듈에서 함께 쓰는 도형은 `static SHAPES: LazyLock<…>`로 둔다. `Batch`는 같은 `Arc`끼리 묶으므로 호출할 때마다 새로 만들지 않는다.
- **Batch.** 한 칸에 하나를 만들어 채우고 `finish()`로 `Model`을 얻는다. 메서드는 모두 `&self`이고 콜백이 도는 동안 빌린 것이 없다. 색은 `0xffffff`, `"#fff"`, `Color`를 받으며 기본색은 `WHITE`, 단면 점은 `P(x, y)`와 `P3(x, y, 밝기)`다.

```rust
Batch::new(&Arc<Course>, &Arc<Surfaces>, name)  b.course  b.kit
b.frame(d)  b.coord(d, x, y)
b.box_(key, d, x, y, w, h, l, color)            b.box_r(…, color, ry, rx, rz)
b.block(key, x, y, z, w, h, l, color, yaw)      b.pole(key, d, x, y, r, h, color)
b.face(key, d, x, y, w, h, yaw, color, rx)      b.add(&shape, key, &matrix, color)
b.place(&shape, key, d, x, y, w, h, l, color)   b.place_r(…, color, ry, rx, rz)
b.rod(key, a, b, r, color, width)               b.pipe(key, start, end, x, y, r, color)
b.quad(key, a, b, c, d, color, tile)
b.sweep(key, a, b, &[P(..)], color, tile, step)               // 웹 기본값 1, 3.2
b.sweep_with(…, tile, step, Sweep { shift: Some(&|d| ..), lum, banked, stretch, uv_origin, height, ..Default::default() })
b.push(draw)                 // 직접 만든 메시(group.add)
b.push_within(draw, range)   // 거리에 따라 보이는 것(LOD)
b.append(model)  b.own_sign(key)  b.finish() -> Model
```

- **직접 만드는 메시.** `Draw::new(geometry, key)` 또는 `Draw::instanced(&shape, key, instances)`를 만들고 그림자, 순서, 레이어를 필드로 정한다. 특수 셰이더만 읽는 속성은 `Geometry::extra`와 `Draw::instance_extra`에 둔다.
- **움직이는 것.** 함께 움직이는 부분은 `Model::node`로 자리를 만들고 `SceneSink::set_transform`으로 옮긴다. 매 프레임 바뀌는 인스턴스는 자기 `Vec<Instance>`를 다시 채워 `write_instances`로 보낸다.
- **차량**은 `CoachVertex`를 쓰고 `Shape::Coach`로 넘긴다.
- **노선에 딸린 계산 결과**(`WeakMap<Course, …>`)는 `course.memo.get(|| MyCache(..))`다. 반복문 앞에서 한 번만 얻는다. `kit.memo`도 있다.
- **캔버스.** `seoul-canvas` 크레이트가 CoreGraphics로 바로 그린다. `canvas.rs`는 그때까지의 빈자리다.

## 대조 시험

### 기준값

대조 시험은 웹 코드가 낸 결과를 `port/tests/web/`에 저장해 두고 그것과 비교한다. 저장한 시험은 Node.js 없이 돈다. 아직 저장하지 않은 시험은 저장소에 웹 코드가 있는 동안 그 자리에서 웹 코드를 실행한다. 입력은 전부, 출력은 24개가 넘는 숫자 배열만 개수·가장 작은 값·가장 큰 값·해시로 줄여 둔다. 한 비트만 달라도 해시가 달라지므로 엄격함은 같지만, 줄인 배열은 어느 자리가 다른지 알려 주지 못한다.

| `PORT_WEB` | 하는 일 |
|---|---|
| 없음 | 저장한 결과와 비교. 저장한 것이 없으면 `run`과 같음 |
| `run` | 그 자리에서 웹 코드를 실행해 비교. 모든 값을 보여 준다. `src/`와 Node.js 필요 |
| `record` | 웹 코드를 실행하고 결과를 새로 저장 |

캔버스 그림(`port/tests/web/canvas/`)과 소리(`audio/rail/web/`)도 같은 변수로 고른다. 소리는 메시지 전부와 97번째마다의 표본, 0.5초마다의 24개 대역 세기를 둔다.

### 웹 코드를 실행하는 시험

`scripts/port/cases/<모듈>.mjs`가 웹 모듈을 실행해 사례마다 `{input, output}`을 내고, 모듈의 Rust 시험이 같은 입력으로 만든 값과 비트를 비교한다.

```js
// scripts/port/cases/scene/turnout.mjs
import {platformReach} from '../../../../src/scene/turnout.ts'
import {trip,surfaces} from '../../fixture.mjs'
export default {
  reach:async()=>{const {course,input}=await trip('K3','옥수',1);return {input:{...input,d:900},output:platformReach(course,900)}}
}
```

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{check, course, model};
    #[test]
    fn same_as_web() {
        check("scene/turnout", |case, input| match case {
            "reach" => platform_reach(&course(input), input["d"].num()).into(),
            _ => panic!("{case}"),
        });
    }
}
```

- `trip(계통, 출발역 이름이나 번호, 방향)`이 노선을, `surfaces()`가 `load`까지 마친 재질표를 준다. Rust에서는 `oracle::course(input)`과 `Surfaces::open()`이다. 시각표(`track.service`)는 아직 옮기지 않는다.
- `Batch.finish().group`처럼 three.js 물체를 돌려주면 그리기 목록으로 바뀐다. Rust에서는 `model(&b.finish(), &kit)`이다.
- 그리기마다 재질의 이름을, 재질이 처음 나오는 그리기에서는 색, 거칠기, 면 방향, 텍스처 설정 같은 값 전체를 비교한다.
- 규칙 자체를 확인하는 시험은 `tests/driving/`에 있다. ATO, 제동, 방향기, 절연구간, 시각표, 갈림길, 저장한 운행, 탈선이 들어 있고 웹 결과를 읽지 않는다.
- 실패하면 처음 다른 값과 다른 개수를 보여 준다. 0과 -0도 다른 값으로 본다.
- 미리 만든 자료가 있어야 하는 시험은 `#[ignore]`로 두어 통과 수에 들어가지 않게 한다. `tests/review_*.rs`(`PORT_REVIEW_DIR`), `tests/coverage.rs`(`PORT_PARTS`), `seoul-math`의 Chrome 비교(`PORT_MATH_TRUTH`)가 그렇다. `-- --ignored`로 실행하며, 자료가 없으면 실패한다.
- 앱을 멈추게 하는 자리(등록하지 않은 재질 등)는 `tests/every_place.rs`로 찾는다. 노선마다 양방향으로 300 m 간격과 모든 역에서 앱과 같은 장면을 만들며, 이어 달린 장면과 그 자리에서 막 연 장면을 모두 본다. 웹과 비교하지는 않는다. 노선 하나에 몇 분이 걸리므로 `PLACES=K1S`처럼 노선을 정해 `cargo test --release -p seoul-port --features oracle --test every_place -- --ignored`로 돌린다. 같은 파일의 다른 세 시험은 선로나 승강장이 달라지는 열차(급행선, 서울·경원 급행, 구로 착발, 오이도행, 중랑 통과)를 종류마다 하나씩 끝까지 달리고, 역 앞과 역 사이에서 탈선·충돌을 내어 구조대가 온 뒤 되돌리고, 역의 모든 출구에서 거리와 계단에 서서 걷고 난다. 이 셋은 시각과 날씨도 바꿔 가며 만든다. 사고와 걷기도 이어 달린 장면과 그 자리에서 막 연 장면을 따로 본다. 시험 하나만 돌리려면 `-- --ignored every_accident_can_be_built`처럼 이름을 붙인다.
- 문턱값의 양쪽이나 극단 입력은 `cases/review/edges.mjs`에 모은다.

### 웹 변경이 앱까지 갔는지 확인하기

웹 장면을 고친 가지를 합친 뒤, 이식이 빠진 모듈을 찾는다.

```sh
node scripts/port/changed.mjs <합치기 전 커밋>
```

웹 모듈마다 `이식됨`(이식 파일도 바뀜), `확인`(이식 파일이 그대로), `없음`(이식 파일이 없음)을 적고, 그 모듈을 읽는 대조 사례를 함께 보인다. `확인`이나 `없음`이 하나라도 있으면 실패로 끝난다. 주석만 바뀐 모듈도 `확인`으로 나오므로 그때는 차이를 직접 읽는다. 파일이 바뀌었는지만 보며, 값이 같은지는 대조 시험이 정한다.

`native/metal/src/port/data/`의 역별 자료(`station-survey.json`, `platform-details.json`, `subway-entrances.json` 등)는 앱이 웹과 같은 파일을 빌드에 넣는다. 값만 바꾸면 이식할 것이 없고 해당 역의 대조와 화면만 확인한다. 새 필드는 Rust 구조체에 먼저 넣어야 한다. 모르는 필드가 있으면 읽기가 실패한다.

### 화면으로 확인하기

이식한 장면만으로 그린 화면을 Chrome의 웹 화면과 비교한다. 웹 코드는 실행하지 않는다.

```sh
node scripts/parity/run.mjs --run <이름> --scene native cab-k3-oksu '@tunnel'
```

2026년 12월 19일 a12f03d0의 결과는 3D 포즈 204개 평균 SSIM 0.988, 구도 0.999, ΔE 0.76이다. 같은 렌더러로 웹 장면 묶음을 그렸을 때와 차이가 없다. 구도가 0.994보다 낮은 포즈는 `front-gaehwa` 하나이며 이유는 [port-west.md](port-west.md)에 있다. 모두 정지 화면이다.

화면이 다르면 장면 자료부터 나눠 본다. 아래는 같은 입력의 모든 그리기를 웹과 비교해 모듈마다 다른 개수를 보여 준다([port-progress.md](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/docs/metal-parity/port-progress.md)).

```sh
cargo run --release -p seoul-port --features oracle --example world-scene -- <폴더> K3a-bridge
node scripts/port/coverage.mjs run K3a-bridge --native <폴더> --fresh
```

#### 선로만 바꿔 그리기

웹 장면 묶음에서 선로의 물체를 빼고 이식한 선로를 넣어 같은 렌더러로 그린다. 묶음은 이 확인에만 쓰고 앱의 실행 경로에는 없다.

```sh
PORT_MATH_WASM=seoul_math.wasm node scripts/port/scene-base.mjs cab-k3-oksu <폴더>
cargo run --release -p seoul-port --features oracle --example scn-swap -- <폴더>/cab-k3-oksu
seoul-metal --headless --mute --scene <폴더>/cab-k3-oksu.native.scn --capture native.png
```

`.bare.scn`은 선로를 빼기만 한 것이다. 이 그림까지 웹과 같으면 교체가 되지 않은 것이므로 항상 함께 그린다. K3 옥수 운전실(`cab-k3-oksu`, 1440×810) 정지 화면에서 웹의 선로 그리기 283개를 이식한 것으로 바꾼 그림이 웹 장면의 그림과 모든 픽셀이 같았다.

지형, 열차, 건물은 웹의 것을 그대로 쓰고 선로만 바꾼다. 선로가 지형에 묻는 세 가지(`plantingClear`, `ground`, `railPierClear`)는 웹의 답을 기록해 넘긴다. 이식한 지형과 함께 그린 것이 아니다. 신호등은 웹의 운행 상태를 넘겨 이식 코드가 현시를 다시 계산한다. `places the web did not ask about`는 기록에 없는 자리를 물은 횟수이며 이때는 기본값으로 답한다.

| 포즈 | 보는 것 | 다른 픽셀 | 최대 차이(0~255) | 기록에 없던 자리 |
|---|---|---|---|---|
| `free-signal-seongsu` | 4선 고가, 폐색신호기 | 0.0002% | 1 | 23 |
| `free-signal-dongam-night` | 복복선의 완행·급행 신호기, 야간 | 0.0001% | 1 | 1 |
| `free-signal-seonbawi` | 터널 신호기 | 0 | 0 | 0 |
| `cab-k4-namtaeryeong` | 절연구간 앞 터널 | 0 | 0 | 0 |
| `cab-k1-yongsan` | 용산 구내, 거리표 | 0 | 0 | 0 |
| `front-signal-night` | 단선, 야간 신호 | 0.0001% | 1 | 0 |
| `front-portal-gapyeong` | 산악 터널 갱문 | 0 | 0 | 3 |

모두 정지 화면이다. 움직이는 동안의 비교는 [port-wayside.md](port-wayside.md)에 있다.

### 후처리

`src/scene/post.ts`의 `Film`은 장면과 따로 비교한다. 하늘, 땅, 가는 기둥과 전선, 밝은 등을 둔 선형 색과 깊이를 만들어 Chrome의 `Film`과 `render/web/film.rs`에 똑같이 넣고 화면에 나갈 화소를 견준다.

```sh
node scripts/parity/film.mjs <폴더>       # Chrome의 결과
FILM_CASES=<폴더> cargo test --release -p seoul-render --lib -- --ignored --nocapture film   # native/metal에서
```

주간, 야간, 역, 높은 고도, 낮은 화질, 4로 나누어지지 않는 크기의 여섯 사례에서 다른 화소는 4~11개(사례마다 61만~117만 화소 중)이고 차이는 모두 1단계다(M2 Pro). 빛 번짐, 접촉 그늘, 색조, 주변 감광, 디더가 여기에 든다. 다중 표본 합치기는 한 화소의 표본이 모두 같은 그림이라 시험되지 않는다.

같은 도구가 환경맵도 본다. 파노라마 둘을 `PMREMGenerator`로 거른 것과 `blendProbe`로 섞은 것(비율 0.37, 회전 0.8)을 거칠기 여섯 단계, 여섯 면에서 모두 읽어 비교하며, 가장 큰 차이는 0.09%로 반정밀도 부동소수의 한 자리다.

### 캔버스 그림의 전수 대조

`check`는 캔버스 텍스처를 `"canvas"`라는 글자로만 비교한다. 그림의 내용은 같은 시험을 `PORT_CANVAS=1`로 실행해 본다.

```sh
PORT_CANVAS=1 cargo test -p seoul-port --lib -- --nocapture
```

이때는 정점 대신, 사례를 만드는 동안 양쪽에서 그려진 모든 캔버스의 그리기 명령을 짝지어 비교한다. 출력은 세 가지다.

- `equal 수 파일:줄` 웹과 같은 그림과 그것을 만든 Rust 소스의 자리
- `missing` 웹에만 있는 그림. 시험이 대역을 쓰거나 재질표를 비워 두어 그리지 않은 것이며 실패가 아니다
- Rust에만 있거나 명령이 다른 그림은 시험의 실패다

두 사례는 그림을 그리는 범위가 처음부터 달라 `check_with`로 따로 정한다.

- `train/player`: 칸을 옮길 때 9호선의 문 옆 표기 8장을 웹은 큰 인쇄물에 이어 그리고 Rust는 작은 그림으로 따로 올린다. 큰 인쇄물이 웹 그림의 앞부분과 같은지 보고(`continued`), 그런 그림이 정확히 한 장이어야 통과한다. 8장의 내용은 `train::printing`의 시험이 비교한다.
- `scene/powerlines-stream`: Rust 시험은 지형 스트림 전체를 쓰므로 거리의 그림도 그리지만 웹 사례는 전력선만 만든다. 그림은 비교하지 않고 건너뛰었다고 출력한다.

같은 스레드에서 그린 것만 모은다. 자리 목록에 없는 `canvas_map`이나 `Pen::new`는 대조된 적이 없는 그림이다. 글자 폭은 양쪽 모두 같은 추정식으로 재므로, 실제 글꼴로 그린 화소가 같은지는 이 시험으로 알 수 없다.

현재 통과한 대조: `geom`(수학, 곡선, 도형), `course`(14개 노선), `scene/geometry`(Batch, 4개 구간), `scene/materials`(재질 33종과 정점색 사본, 시간대 판정).

## 담당

| 작업 | 파일 |
|---|---|
| 기반 | `js.rs`, `math/`, `memo.rs`, `geom/`, `model.rs`, `material.rs`, `texture.rs`, `course.rs`, `lines.rs`, `scene/{geometry,materials}.rs`, `seoul/{rail_curves,track_spacing}.rs`, 오라클, `mod.rs`, `lib.rs` |
| 캔버스 | `native/metal/src/canvas`(크레이트 `seoul-canvas`), 차내 화면(lcd류, carriage_*, passenger_*, metro_display, airport_display), 캔버스를 그리는 함수 중 다른 담당이 없는 것 |
| 선로 a | way, ballast, rail_ground, turnout, verge, guideway, sidetrack_support, buffer_stop, buffer_stop_model, `seoul/noise*.rs` |
| 선로 b | catenary, rigid_ocs, powerlines, post, clearance |
| 선로 c | 터널 전부, bridges, han_crossings, dongho_truss, far_bridges, yongsan_flyover, yongsan_tracks, seoul_bridges, han, `seoul/yongsan_profile.rs` |
| 선로 d | wayside, wayside_plan, wayside_boards, signal_traffic, train_contact, derailment, `seoul/{changeover,service}.rs` |
| 역 공통 | station, open_station, platform_*, stop_guide, board, terminal_markers |
| 역 표지 | signs, korean_signs, station_plaques, nine_signs, nine_station, sign_readings, `identity.rs`, `i18n.rs`, `seoul/{stock,ko}.rs` |
| 역 동부 | oksu_*, jayang, ttukseom, seongsu, hanyang_*, konkuk, cheongdam, dobong, `seoul/seongsu.rs` |
| 역 서부 | yongsan 역, noryangjin_*, guro_*, guil, sindorim, yeongdeungpo, oryu_yard, gaehwa, magok, gayang, gwangmyeong |
| 역 광역 | gyeongwon_*, gyeonggang, gyeongin_*, gyeongui, jungang, airport_stations, incheon_terminal, gimpo_transfer, arex_west, yeongjong, namwirye, intercity |
| 승객 | passengers, boarding, street_walkers |
| 건물 | seoul_facades, cityscape, infill, building_clearance, seoul_landmarks, seoul_icons, distant_city, concrete_weathering |
| 도로 | road_*(도로망 자료형은 road_grade), seoul_roads, street_finish |
| 도시 기타 | riverbus, riverbus_route, bus_*, shop*, storefronts, korean_stalls, korean_cafes 등 나머지 도시 모듈 |
| 지형 | rivers, riverside, seoul_land, land(다른 모듈이 받는 `Land` 트레이트), far_land, far_corridor, `seoul/{cover,city}.rs` |
| 식생 | woodland, farmland, fields |
| 월드 | world, adaptive, exterior, weather, flight, glide, `seoul/environment.rs` |
| 차체 | fleet(`TrainSpec` 형은 기반이 둠), line5, crew_window, coatings, printing, shell, nose, metropolitan, woojin, arex, agt, automated, equipment, intercity, conventional, emu_ktx, photo, index |
| 객실·운전실 | `train/geometry.rs`(CoachMesh), cab, interior, seoul_saloon, saloon_*, handle_layout, metro_*, airport_*, lcd류, carriage_*, cctv, fittings, passenger_art, seated_load, cushion_data, gtx_interior, light_rail_interior, metropolitan_seats, line2_controls, passenger_transfer |
| 음향 | `audio.rs`, `seoul/{announcement,announcement_scripts,transfer_music}.rs`. 믹서는 앱의 `src/audio/rail*` ([audio.md](audio.md)) |
| 운행 | `simulation.rs`와 위에 없는 `seoul/*` |
