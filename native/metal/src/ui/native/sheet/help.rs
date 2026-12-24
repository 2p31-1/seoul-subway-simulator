//! Instructions. Words between stars are bold.
use super::*;

const TOUCH: &[&str] = &[
    "*터치 운전*\n오른쪽 레버를 위로 밀면 역행, 아래로 당기면 제동입니다. 손을 떼도 노치는 유지됩니다. 레버 위쪽과 아래쪽을 짧게 누르면 한 칸씩, 길게 누르면 연속으로 움직이고 N을 누르면 타행합니다.\n비상제동은 *비상*을 길게 누르거나 레버를 B8 아래로 끝까지 당겨 잠시 멈추면 걸립니다.\n*시점*에서 카메라와 열차 위치·시각표를, *운전대*에서 역전기·문·자동문·전조등·회생제동·승객 모드를, 오른쪽 위 *메뉴*에서 일시 정지·배속·소리·지도·정차역·설정을 엽니다.\n문과 ATO, 전원·신호 전환 버튼은 쓸 수 있을 때 화면 아래에 나타납니다. 화면을 한 번 누르면 이름과 시각이 잠시 보이고, 드래그로 둘러보고 두 손가락으로 확대합니다. 레버 위치는 환경 설정의 왼손 배치에서 바꿉니다.",
    "*키보드*",
];
const KEYS: &[&str] = &[
    "승객 모드는 열차가 자동으로 운행합니다. 직접 운전에서는 Space로 문을 닫고 부저가 끝나면 W로 출발하세요. X로 자동문을 켜도 노치와 역전기는 그대로 유지됩니다.",
    "*운전대*\nW 역행 쪽　S 제동 쪽　N 즉시 중립　1 · B · / 비상제동\n한 번 누르면 한 칸, 길게 누르면 연속으로 이동합니다. A는 중립 쪽으로 한 칸씩 이동해 N에서 멈춥니다.\n원핸들　Q 제동 쪽　Z 역행 쪽\n투핸들　Q 역행 감소　Z 역행 증가\n쉼표 제동 완해　마침표 제동 증가\n정차 후 노치를 N이나 제동에 놓고 ↑·↓로 역전기를 한 단계씩 바꾸거나 [ · \\ · ] 로 전진·중립·후진을 직접 선택합니다. 정차점에서 ±1.25 m 이내에 멈춰야 문을 열 수 있습니다. 초과 시 직접 후진해 제동하세요. 후진은 25 km/h까지 가능하고 후진 한계 앞에서는 저절로 줄어듭니다.",
    "U 전조등　O 안개등　F3 FPS 표시　Shift+F3 디버그 모드\nSpace 문 열기·닫기　C 운전 전환\n2 운전실　3 객실　4 창가　5 외부　6 전방\n7 열차 위치·시각표 (2~8호선)　F ATO 출발·해제\n8 드론　9 걷기　0 날기　R 위치 초기화\nY 마우스 따라보기 켜기·끄기\n←·→ 좌우 보기　Shift + ↑·↓ 위아래 보기\n운전실 앞뒤 이동은 Page Up·Page Down 또는 Shift + 휠입니다. 드래그로 고개를 돌리고 휠·두 손가락·−/＋로 화각을 조절합니다.",
    "걷기에서는 WASD 이동, W 두 번이나 Ctrl(macOS) 달리기, Space 점프, Shift 웅크리기입니다. 웅크리면 모서리에서 떨어지지 않습니다. Space를 두 번 빠르게 누르면 날고, 날 때는 Space 상승, Shift 하강입니다. 다시 두 번 누르거나 땅에 닿으면 걷습니다. 드래그하거나 마우스 따라보기(Y)로 둘러봅니다.\n벽은 지나갈 수 없습니다. 계단으로 승강장과 대합실을 오가고, 지하철 출입구로 내려가면 그 역의 승강장 계단으로 이어집니다.\n드론에서는 W·S와 휠로 거리를, E·Q로 높이를 바꾸고 A·D로 돕니다.\nWASD 승객 모드 객실 이동\nG 지도　L 정차역　T 배속　P 일시 정지",
    "ATO 지원 차량에서는 부저가 끝나고 전진·노치 N에서 F를 누르면 다음 정차역까지 자동으로 운전합니다. 시간표 운행은 출발 시각까지 기다립니다. F를 다시 누르거나 운전대를 조작하면 해제됩니다. 2호선은 실증 운전을 가정합니다.",
    "1·4호선에서 절연구간 예고가 뜨면 N으로 타행하고 J로 교류·직류를 전환합니다. 신호 전환 예고는 K로 ATS·ATC를 바꿉니다. 승객 모드에서는 자동으로 전환합니다.",
    "I를 누르면 회생제동을 개방해 공기제동만 사용합니다. 다시 누르면 회생제동이 복귀합니다. 저속이나 절연구간처럼 회생력이 부족한 때도 공기제동이 보충됩니다.",
    "자유 운행 중 출입문이 열려 있을 때 왼쪽 분기 버튼으로 행선지를 바꿀 수 있습니다. 현재 역에서 새 계통을 불러오고 이전 운전 기록은 유지됩니다. 시간표 열차는 지정된 계통으로 운행합니다.",
    "역 접근 시 한국어와 영어가 순서대로 나옵니다. 브라우저에 설치된 음성에 따라 다르게 들릴 수 있습니다. 환경 설정에서 시각, 날씨, 풍경과 승객 표시를 바꿀 수 있습니다.",
    "출발 시각을 입력하면 자유 운행을 시작할 때마다 그 시각부터 시간이 흐릅니다. 고정 버튼을 누르면 현재 시각으로 돌아갑니다. 시간표에서 열차를 고르면 정차역과 예정 시각을 따라갑니다. 시간표를 선택하지 않으면 자유 운행입니다. 대피는 정차 시각으로 추정하며 실제 운행과 차이가 있습니다. 선로는 OpenStreetMap을 바탕으로 했으며 역사, 차량, 신호와 주변 건물은 근사 모델입니다.",
    "Contains modified Copernicus Sentinel data 2025 · Terrain Tiles © Mapzen\n© ESA WorldCover project 2021 / Contains modified Copernicus Sentinel data (2021) processed by ESA WorldCover consortium",
];

pub(super) fn show(ui: &mut Ui<Act>, touch: bool, small: bool) {
    title(ui, "조작 방법", small);
    if small {
        // Paragraphs keep a distance of 14 from the title.
        gap(ui, 6.);
    }
    let t = Type::new(14., 400., css("#bfccdb")).line(1.85);
    let fingers = if touch { TOUCH } else { &[] };
    for text in fingers.iter().chain(KEYS) {
        let spans: Vec<_> = text.split('*').enumerate().map(|(i, s)| crate::core::Span(s, if i % 2 == 1 { t.weight(700.) } else { t })).collect();
        ui.rich(BLOCK.margin(0., 0., 14., 0.).fixed(), &spans);
    }
    let link = Type { underline: true, ..Type::new(14., 400., LIME) };
    // Only the words, not the rest of their line.
    ui.add(ROW.fixed(), |ui| {
        ui.control(Act::Sources, true, BLOCK.fixed(), |ui| {
            ui.say(link, "자료 출처 및 이용 조건");
        });
    });
}
