//! Korean wording of the interface and the signs (src/seoul/ko.ts).
use std::borrow::Cow;

fn labels(en: &str) -> Option<&'static str> {
    Some(match en {
        "ON" => "켜짐",
        "OFF" => "꺼짐",
        "LIMIT" => "제한",
        "NOTCH" => "노치",
        "BRAKE" => "제동",
        "COAST" => "타행",
        "POWER" => "역행",
        "CHECK DOORS" => "출입문 확인",
        "CAR NUMBER" => "차량 번호",
        "POINT & CALL" => "지적 확인",
        "Check doors and route" => "출입문 및 진로 확인",
        "CHECK GAUGES & ROUTE" => "계기 및 진로 확인",
        "FWD     OFF     REV" => "전진    중립    후진",
        "STOP    ACK    START" => "정지    확인    출발",
        "Cab" => "운전실",
        "Interior" => "객실",
        "Window" => "창가",
        "Exterior" => "외부",
        "Front" => "전방",
        "Elevation profile" => "구간 고도",
        "Est. grade" => "추정 구배",
        "Approximate · vertical scale exaggerated" => "추정치 · 높이 강조",
        "Doors open" => "출입문 열림",
        "Doors closing" => "출입문 닫는 중",
        "Ready to depart" => "출발 준비 완료",
        "In motion" => "운행 중",
        "Stopped" => "정차",
        "Doors opening" => "출입문 여는 중",
        "Overshot stop" => "정차 위치 초과",
        "Last stop" => "종착역",
        "Coast" => "타행",
        "Target" => "목표",
        "Braking distance" => "제동 거리",
        "Unofficial fan project" => "비공식 시뮬레이터",
        "Next" => "다음",
        "Sit" => "앉기",
        "Stand" => "일어서기",
        "Brake" => "제동",
        "Power" => "가속",
        "Emergency" => "비상",
        "Brake assist" => "제동 보조",
        "Riding" => "자동 운전",
        "Driving" => "직접 운전",
        "Drive" => "운전하기",
        "Ride" => "승객 모드",
        "pt" => "점",
        "pts" => "점",
        "At" => "정차 중",
        "Arriving" => "잠시 후",
        "Arrived" => "도착",
        "Next · " => "다음 · ",
        "Braking" => "제동 거리",
        "Auto braking" => "자동 제동",
        "Automatic" => "자동 운전",
        "Manual" => "수동 운전",
        " · right" => "오른쪽 ",
        " · left" => "왼쪽 ",
        "Close the doors to depart" => "출입문을 닫아 주세요",
        "Apply power to depart" => "가속해 출발하세요",
        "Open the doors" => "출입문을 열어 주세요",
        "View stops" => "정차역 보기",
        "Close doors" => "문 닫기",
        "Doors locked" => "출입문 잠김",
        "Closing doors" => "닫는 중",
        "Opening doors" => "여는 중",
        "Open doors" => "문 열기",
        "Free play" => "자유 운행",
        "Close" => "닫기",
        " cars · " => "량 · ",
        "Departed" => "출발",
        "Next stop" => "다음 역",
        "traveled" => "주행",
        "Back to trip" => "주행으로 돌아가기",
        "Paused" => "일시 정지",
        "Distance" => "주행 거리",
        "Elapsed time" => "경과 시간",
        "Avg. stop score" => "평균 정차 점수",
        "Stops made" => "정차 횟수",
        "Start the return trip" => "반대 방향으로 출발",
        "Resume trip" => "계속 운행",
        "Restart trip" => "다시 시작",
        "Back to network map" => "노선도로 돌아가기",
        "How to play" => "조작법",
        "Settings" => "설정",
        "Toggle sound" => "소리 전환",
        "Toggle fullscreen" => "전체 화면",
        "Loading tracks" => "선로 불러오는 중",
        "Loading track and materials" => "선로와 재질 불러오는 중",
        "Lighting and materials · " => "조명과 재질 · ",
        "Setting up trains and platforms" => "열차와 승강장 배치 중",
        "Preparing lights and reflections" => "조명과 반사 효과 준비 중",
        "Brake assist on" => "제동 보조 켜짐",
        "Brake assist off" => "제동 보조 꺼짐",
        "Train status" => "차량 상태",
        "Stops and current position (L)" => "정차역과 현재 위치 (L)",
        "Simulation speed (T)" => "시간 배속 (T)",
        "Pause (P)" => "일시 정지 (P)",
        "Toggle sound (M)" => "소리 전환 (M)",
        "Toggle HUD (H)" => "계기판 전환 (H)",
        "Menu (Esc)" => "메뉴 (Esc)",
        "Show my position on the network map (G)" => "노선도에서 위치 보기 (G)",
        "Previous car" => "앞 차량",
        "Next car" => "뒤 차량",
        "Switch between riding and driving (C)" => "운전 전환 (C)",
        "Emergency brake (B)" => "비상 제동 (1, B, /)",
        "Reduce power or increase braking (↓ / S)" => "제동 (S)",
        "Reduce braking or increase power (↑ / W)" => "가속 (W)",
        "Coast (N)" => "타행 (N)",
        "Speed limit (km/h)" => "제한 속도 (km/h)",
        "Show HUD" => "계기판 표시",
        _ => return None,
    })
}
pub fn korean(ja: &str, en: &str) -> String {
    if let Some(label) = labels(en) {
        return label.into();
    }
    if let Some(rest) = en.strip_suffix(" deep") {
        return format!("지하 {rest}");
    }
    if let Some(rest) = en.strip_suffix(" above ground") {
        return format!("지상 {rest}");
    }
    if let Some(rest) = ja.strip_suffix('行') {
        return format!("{rest}행");
    }
    if ja.ends_with(" 号車") {
        return ja.replacen(" 号車", "호차", 1);
    }
    if ja.ends_with(" に到着") {
        return ja.replacen(" に到着", " 도착", 1);
    }
    if ja.ends_with("停車") {
        return ja.replacen("停車", "정차", 1);
    }
    if ja == "駅" {
        return "역".into();
    }
    if ja.contains("発車まで") {
        return ja.replacen("発車まで", "출발까지", 1).replacen(" 秒", "초", 1);
    }
    if ja.starts_with("停止位置まで") {
        return ja.replacen("停止位置まで", "정차 위치까지", 1);
    }
    if ja.starts_with("ブレーキ　目安") {
        return ja.replacen("ブレーキ　目安", "제동 목표", 1);
    }
    if ja.ends_with("호선") || ja.ends_with("호대") {
        return ja.into();
    }
    if ja.chars().any(|c| ('가'..='힣').contains(&c)) {
        return ja.into();
    }
    // /^(Cab|Interior|Window|Exterior|Front)\b/
    for view in ["Cab", "Interior", "Window", "Exterior", "Front"] {
        if let Some(rest) = en.strip_prefix(view)
            && !rest.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
        {
            return format!("{}{rest}", labels(view).unwrap());
        }
    }
    en.into()
}

fn signs(s: &str) -> Option<&'static str> {
    Some(match s {
        "出口" => "나가는 곳",
        "のりかえ" => "갈아타는 곳",
        "改札口" => "개찰구",
        "先発" => "이번",
        "各駅停車" => "일반",
        "停" => "정차",
        "号車　優先席" => "호차  교통약자석",
        "ご注意" => "주의",
        "ドアにご注意" => "발빠짐 주의",
        "優先席" => "교통약자석",
        "非常通報器" => "비상통화장치",
        "車 内 の ご 案 内" => "차내 안내",
        "ご乗車ありがとうございます" => "이용해 주셔서 감사합니다",
        "乗 務 員 室" => "운전실",
        "かけこみ乗車は" => "무리한 승차는",
        "おやめください" => "위험합니다",
        "ただいま" => "이번 역",
        "つぎは" => "다음 역",
        _ => return None,
    })
}
pub fn sign_text(s: &str) -> Cow<'_, str> {
    if let Some(sign) = signs(s) {
        return sign.into();
    }
    let mut out = Cow::Borrowed(s);
    for (from, to) in [
        (" 方面", " 방면"),
        ("号車", "호차"),
        (" 行き", "행"),
        ("左側のドア", "내리실 문 왼쪽"),
        ("右側のドア", "내리실 문 오른쪽"),
        ("駅のご案内", "노선도"),
    ] {
        if out.contains(from) {
            out = out.replacen(from, to, 1).into();
        }
    }
    out
}
