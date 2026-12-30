//! Instructions. Words between stars are bold.
use super::*;

const TOUCH: &[&str] = &[
    "*처음이라면*\n1. *직접 운전*을 누르고 *문 닫기*로 문을 닫습니다.\n2. 부저가 끝나면 레버를 위로 밀어 출발합니다.\n3. 레버를 아래로 당겨 다음 역의 정차 위치에 멈춥니다.\n*탑승하기*를 고르면 열차가 스스로 운행합니다.\n노치는 레버의 단계, 역행은 가속, 타행은 동력 없이 달리는 것, 역전기는 전진과 후진을 고르는 스위치입니다.",
    "*터치 운전*\n오른쪽 레버를 위로 밀면 역행, 아래로 당기면 제동입니다. 손을 떼도 노치는 유지됩니다. 레버 칸 어디를 잡아도 그 자리에서 끈 만큼 움직이고, 역행과 제동 사이의 N에서는 한 번 더 걸립니다. 레버 위쪽과 아래쪽을 짧게 누르면 한 칸씩, 길게 누르면 연속으로 움직이고 N을 누르면 타행합니다.\n비상제동은 *비상*을 길게 누르거나, B8에서 멈춘 뒤 레버를 한 번 더 당기고 있으면 걸립니다. 한 번에 세게 당겨서는 B8까지만 갑니다.\n*시점*에서 카메라와 관제 시점을, *운전대*에서 역전기·문·자동문·전조등·와이퍼·회생제동·승객 모드를, 오른쪽 위 *메뉴*에서 일시 정지·배속·소리·지도·정차역·설정을 엽니다.\n문과 ATO, 전원·신호 전환 버튼은 쓸 수 있을 때 화면 아래에 나타납니다. 화면을 한 번 누르면 이름과 시각이 잠시 보이고, 드래그로 둘러보고 두 손가락으로 확대합니다. 운전실에서 *운전실* 시점을 한 번 더 누르면 자리와 시선, 화각이 처음으로 돌아갑니다. 시선은 손가락이 움직인 만큼 돌아갑니다. 화면이 손가락을 따라오게 하려면 환경 설정에서 *끌기 방향 반대로*를 켭니다. 감도도 거기서 바꿉니다. 객실에서는 왼쪽 방향 버튼으로 걷습니다. 걷거나 날 때는 *뛰기*(달리는 사람)를 누르거나 앞으로를 빠르게 두 번 누르면 뛰고, 멈추면 다시 걷습니다. 날 때는 −와 +로 속도를 바꿉니다. 노치 방향, 레버와 이동 버튼의 크기, 왼손 배치는 환경 설정에서 바꿉니다.\n화면을 가로나 세로로 고정하려면 *메뉴*의 *가로 고정*이나 *세로 고정*을 누릅니다. 환경 설정의 *화면 방향*에서 *자동*을 고르면 다시 기기를 따라 돕니다.",
];
const MOUSE: &str = "*마우스*\n운행 중에는 마우스를 움직이는 대로 둘러봅니다. 버튼을 누르고 있을 필요가 없습니다. Y로 끄고 켜며, 끄면 버튼을 누른 채 움직입니다. 운행 중에는 포인터가 보이지 않습니다. Option 키를 누르고 있는 동안 포인터가 나타나 화면의 버튼을 누를 수 있습니다. 감도와 위아래 방향은 환경 설정에서 바꿉니다.\nMove the mouse to look around, Y turns this off and on. The pointer is hidden during a trip. Hold Option to show it and use the buttons on the screen.";
/// How many of the first texts below are about keys.
const KEYBOARD: usize = 7;
const KEYS: &[&str] = &[
    "승객 모드는 열차가 자동으로 운행합니다. 직접 운전에서는 Space로 문을 닫고 부저가 끝나면 W로 출발하세요. X로 자동문을 켜도 노치와 역전기는 그대로 유지됩니다.",
    "*운전대*\nW 역행 쪽　S 제동 쪽　N 즉시 중립　1 · B · / 비상제동\n한 번 누르면 한 칸, 길게 누르면 연속으로 이동합니다. A는 중립 쪽으로 한 칸씩 이동해 N에서 멈춥니다.\n원핸들　Q 제동 쪽　Z 역행 쪽\n투핸들　Q 역행 감소　Z 역행 증가\n쉼표 제동 풀기(완해)　마침표 제동 증가\nW와 S는 환경 설정의 *노치 방향*에서 서로 바꿉니다. 나머지 키는 그대로입니다.\n정차 후 노치를 N이나 제동에 놓고 ↑·↓로 역전기를 한 단계씩 바꾸거나 [ · \\ · ] 로 전진·중립·후진을 직접 선택합니다. 정차점에서 ±1.25 m 이내에 멈춰야 문을 열 수 있습니다. 초과 시 직접 후진해 제동하세요. 후진은 25 km/h까지 가능하고 후진 한계 앞에서는 저절로 줄어듭니다.",
    "U 전조등　O 안개등　Shift+U 운전실 실내등　; 와이퍼 (정지 · 간헐 · 저속 · 고속)\nF3 FPS 표시　Shift+F3 디버그 모드\nSpace 문 열기·닫기　C 운전 전환\n2 운전실　3 객실　4 창가　5 외부　6 전방\n7 관제 시점 (2~8호선)　F ATO 출발·해제\n8 드론　9 걷기　0 날기　R 위치 초기화\n←·→ 좌우 보기　Shift + ↑·↓ 위아래 보기\n운전실 앞뒤 이동은 Page Up·Page Down 또는 Shift + 휠입니다. 드래그로 고개를 돌리고 휠·두 손가락·−/＋로 화각을 조절합니다.",
    "*운전실에서 걷기*\n숫자판 8 앞　2 뒤　4 왼쪽　6 오른쪽　7·9·1·3 대각선　0 누르는 동안 빠르게　5 운전석에 앉기\n보는 쪽이 앞입니다. 숫자판이 없으면 Ctrl을 누른 채 WASD로 걷고, Ctrl + Shift로 빠르게, Ctrl + E로 앉습니다. 걷는 동안에도 열차는 달리고 운전 키는 그대로 듣습니다. 객실, 걷기, 날기에서도 숫자판으로 움직입니다.\n운전실에서 서 있던 자리와 시선, 화각은 다른 시점에 다녀와도 그대로입니다. 운전실에서 2를 한 번 더 누르면 처음으로 돌아갑니다.\nWalk in the cab with the number pad: 8 forward, 2 back, 4 left, 6 right, hold 0 to hurry, 5 to sit down. Without a number pad hold Control with WASD, and press Control + E to sit down. In the cab, press 2 again to reset the view.",
    "걷기에서는 WASD 이동, W 두 번이나 Ctrl(macOS) 달리기, Space 점프, Shift 웅크리기입니다. 웅크리면 모서리에서 떨어지지 않습니다. Space를 두 번 빠르게 누르면 날고, 날 때는 Space 상승, Shift 하강이고 휠로 속도를 바꿉니다. 다시 두 번 누르거나 땅에 닿으면 걷습니다. 드래그로 둘러봅니다.\n벽은 지나갈 수 없습니다. 계단으로 승강장과 대합실을 오가고, 지하철 출입구로 내려가면 그 역의 승강장 계단으로 이어집니다.\n드론에서는 W·S와 휠로 거리를, E·Q로 높이를 바꾸고 A·D로 돕니다.\n객실에서는 승객 모드에서 WASD로, 직접 운전 중에는 ↑·↓로 걷고 드래그로 둘러봅니다. 연결 통로로 다음 칸까지 갈 수 있고, E로 가까운 빈자리에 앉거나 일어섭니다. 역에서 문이 열려 있으면 그 문으로 걸어 나가 승강장에 내리고, 승강장에서 열린 문으로 걸어 들어가면 다시 탑니다.\n승객 모드에서는 정차역 목록(L)의 역을 누르거나 일시 정지 메뉴의 *다른 역으로 이동*을 골라 그 역으로 바로 갑니다.\nG 지도　L 정차역　T 배속　P 일시 정지",
    "ATO 지원 차량에서는 부저가 끝나고 전진·노치 N에서 F를 누르면 다음 정차역까지 자동으로 운전합니다. 시간표 운행은 출발 시각까지 기다립니다. F를 다시 누르거나 운전대를 조작하면 해제됩니다. 2호선은 실증 운전을 가정합니다.",
    "1·4호선에서 절연구간 예고가 뜨면 N으로 타행하고 J로 교류·직류를 전환합니다. 신호 전환 예고는 K로 ATS·ATC를 바꿉니다. 승객 모드에서는 자동으로 전환합니다.",
    "*열차 위치*\n일시 정지 화면에서 *열차 위치*를 누르면 같은 노선의 열차를 지도에서 볼 수 있습니다. 열차를 고르면 그 열차의 정차·통과 계획표와 다이어그램을 볼 수 있습니다. 2~8호선의 *관제 시점*은 운전실 안의 안내 화면을 가까이 보여 줍니다.",
    "*비와 눈*\n지상 구간의 레일이 젖으면 바퀴가 헛돌거나(공전) 미끄러집니다(활주). 공전이면 노치를 낮추고, 활주면 제동을 한 단계 늦췄다가 다시 거세요. 평소보다 일찍 약하게 제동해야 합니다. 양은 환경 설정의 날씨 아래에서 바꿉니다.",
    "*앞뒤 열차와 신호*\n시간표로 운행하면 앞뒤 열차에 따라 신호와 허용 속도가 바뀝니다. 경보가 울리면 바로 제동하세요. 비상제동이 걸리면 정차한 뒤 노치를 비상 위치에 놓아 풉니다. 정지 신호를 지난 뒤에는 다음 신호까지 15 km/h로 운전합니다.",
    "*열차 무전*\n관제가 부르면 복창 버튼이나 Enter로 답하세요. 승객 모드에서는 저절로 답합니다. 지령과 신호는 게임을 위해 만든 것으로 실제 관제나 운행 자료가 아닙니다. 관제의 음성과 자막을 따로 끌 수 있고, 둘 다 끄면 무전도 오지 않습니다. 모두 환경 설정의 관제와 신호에 있습니다.\n직접 운전할 때는 무전기 버튼이나 ' 키로 관제에 묻거나 이상을 보고할 수 있습니다. 목록이 열려 있으면 1~9로 고르고 0으로 묻기와 보고하기를 바꿉니다. 관제의 답은 지금 운행 상태를 따르며, 지시가 있으면 복창하세요.",
    "I를 누르면 회생제동을 개방해 공기제동만 사용합니다. 다시 누르면 회생제동이 복귀합니다. 저속이나 절연구간처럼 회생력이 부족한 때도 공기제동이 보충됩니다.",
    "자유 운행 중 출입문이 열려 있을 때 왼쪽 분기 버튼으로 행선지를 바꿀 수 있습니다. 현재 역에서 새 계통을 불러오고 이전 운전 기록은 유지됩니다. 시간표 열차는 지정된 계통으로 운행합니다.",
    "역 접근 시 한국어와 영어가 순서대로 나옵니다. 기기에 설치된 음성에 따라 다르게 들릴 수 있습니다. 환경 설정에서 시각, 날씨, 풍경과 승객 표시를 바꿀 수 있습니다.",
    "출발 시각을 입력하면 자유 운행을 시작할 때마다 그 시각부터 시간이 흐릅니다. 고정 버튼을 누르면 현재 시각으로 돌아갑니다. 시간표에서 열차를 고르면 정차역과 예정 시각을 따라갑니다. 시간표를 선택하지 않으면 자유 운행입니다. 대피는 정차 시각으로 추정하며 실제 운행과 차이가 있습니다. 선로는 OpenStreetMap을 바탕으로 했으며 역사, 차량, 신호와 주변 건물은 근사 모델입니다.",
    "Contains modified Copernicus Sentinel data 2025 · Terrain Tiles © Mapzen\n© ESA WorldCover project 2021 / Contains modified Copernicus Sentinel data (2021) processed by ESA WorldCover consortium",
];

/// What the texts say while pushing gives power, and what instead when
/// pulling does.
const TURNED: &[[&str; 2]] = &[
    ["레버를 위로 밀어 출발합니다", "레버를 아래로 당겨 출발합니다"],
    ["레버를 아래로 당겨 다음 역의", "레버를 위로 밀어 다음 역의"],
    ["위로 밀면 역행, 아래로 당기면 제동입니다", "위로 밀면 제동, 아래로 당기면 역행입니다"],
    ["한 번 더 당기고 있으면", "한 번 더 밀고 있으면"],
    ["한 번에 세게 당겨서는", "한 번에 세게 밀어서는"],
    ["부저가 끝나면 W로", "부저가 끝나면 S로"],
    ["W 역행 쪽　S 제동 쪽", "W 제동 쪽　S 역행 쪽"],
];
fn turned(text: &str) -> String {
    TURNED.iter().fold(text.to_owned(), |text, [from, to]| text.replace(from, to))
}

pub(super) fn show(ui: &mut Ui<Act>, touch: bool, pull_power: bool, small: bool) {
    title(ui, "조작 방법", small);
    if small {
        // Paragraphs keep a distance of 14 from the title.
        gap(ui, 6.);
    }
    let t = Type::new(14., 400., css("#bfccdb")).line(1.85);
    // With fingers the keys come last, before the sources.
    let (keys, rest) = KEYS.split_at(KEYBOARD);
    let (sources, rest) = rest.split_last().expect("there are texts");
    let texts: Vec<_> = if touch { [TOUCH, rest, &["*키보드*"], keys].concat() } else { [&keys[..1], &[MOUSE], &keys[1..], rest].concat() };
    for text in texts.iter().chain([sources]) {
        let text = if pull_power { turned(text) } else { (*text).to_owned() };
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A text which was changed must not go on telling the old way.
    #[test]
    fn the_instructions_follow_the_way_of_the_lever() {
        let all = [TOUCH, KEYS].concat();
        for [from, to] in TURNED {
            assert_eq!(all.iter().map(|t| t.matches(from).count()).sum::<usize>(), 1, "{from}");
            assert_eq!(all.iter().map(|t| turned(t).matches(to).count()).sum::<usize>(), 1, "{to}");
            assert!(all.iter().all(|t| !turned(t).contains(from)), "{from}");
        }
    }
}
