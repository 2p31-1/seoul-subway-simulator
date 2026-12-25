//! What the voices of the radio are given for what is written, and which voice
//! speaks for whom. Voices read figures differently, so all are spelled out.
use seoul_port::seoul::announcement::{Voice, korean_voice};

/// A voice, how much lower than usual it is played, and how much faster than
/// the announcer it has to speak to take the same time.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Speaker {
    pub id: String,
    pub pitch: f64,
    pub pace: f64,
}
/// The two ends of the radio.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Cast {
    pub control: Speaker,
    pub driver: Speaker,
}

/// Grown men among the small voices which come with the system. They take 1.26
/// times as long as Yuna, offline and at the usual rate, and are an octave
/// lower than her.
const DEEP: [&str; 3] = ["reed", "eddy", "rocko"];
const SLOWER: f64 = 1.27;

/// The announcer speaks for the driver, a little lower. Control has another
/// voice where there is one. Otherwise both are the announcer, further apart.
pub(super) fn cast(voices: &[Voice]) -> Option<Cast> {
    let main = korean_voice(voices)?;
    let speaker = |v: &Voice, pitch, pace| Speaker { id: v.id.clone(), pitch, pace };
    let korean = |v: &&Voice| v.lang.get(..2).is_some_and(|l| l.eq_ignore_ascii_case("ko"));
    let first = |v: &Voice| v.name.split(|c: char| !c.is_alphanumeric()).next().unwrap_or("").to_lowercase();
    let deep = DEEP.iter().find_map(|name| voices.iter().filter(korean).find(|v| first(v) == *name && v.id != main.id));
    Some(match deep {
        Some(other) => Cast { control: speaker(other, 1., SLOWER), driver: speaker(main, 0.82, 1.) },
        None => Cast { control: speaker(main, 0.94, 1.), driver: speaker(main, 0.78, 1.) },
    })
}
impl Cast {
    pub fn two(&self) -> bool {
        self.control.id != self.driver.id
    }
    /// Without the voice of control, which this system cannot use.
    pub fn alone(self) -> Self {
        let id = self.driver.id;
        Self { control: Speaker { id: id.clone(), pitch: 0.94, pace: 1. }, driver: Speaker { id, pitch: 0.78, pace: 1. } }
    }
}

const DIGITS: [&str; 10] = ["공", "일", "이", "삼", "사", "오", "육", "칠", "팔", "구"];
fn digits(number: &str) -> String {
    number.bytes().map(|b| DIGITS[usize::from(b - b'0')]).collect()
}
/// 삼백오십
fn amount(n: usize) -> String {
    if n == 0 {
        return "영".into();
    }
    let mut out = String::new();
    for (size, name) in [(10_000, "만"), (1000, "천"), (100, "백"), (10, "십"), (1, "")] {
        let k = n / size % 10;
        if k > 1 || k == 1 && size == 1 {
            out += DIGITS[k];
        }
        if k > 0 {
            out += name;
        }
    }
    out
}
/// 스물세, before what is counted.
fn count(n: usize) -> String {
    const ONES: [&str; 10] = ["", "한", "두", "세", "네", "다섯", "여섯", "일곱", "여덟", "아홉"];
    match n {
        20 => "스무".into(),
        1..30 => ["", "열", "스물"][n / 10].to_owned() + ONES[n % 10],
        _ => amount(n),
    }
}
/// One number and what follows it. The numbers of trains are said digit by
/// digit and the hours after noon as amounts, which are estimates.
fn number(figures: &str, after: &str) -> String {
    let unit = after.trim_start();
    let is = |units: &[&str]| units.iter().any(|u| unit.starts_with(u));
    let n = figures.parse().unwrap_or(usize::MAX);
    if figures.len() >= 3 && is(&["열차"]) || n > 99_999 {
        return digits(figures);
    }
    let hour = is(&["시"]) && !is(&["시간", "시속"]);
    let counted = is(&["시간", "명", "대", "번째", "개"]) && !is(&["개월", "개통", "대기", "대피"]);
    let mut out = if hour && (1..=12).contains(&n) || counted { count(n) } else { amount(n) };
    // One word with these, as in the names of stations.
    if !after.starts_with(|c: char| !c.is_alphanumeric()) && !after.is_empty() && !is(&["가", "호", "번선", "터미널", "편성"]) {
        out.push(' ');
    }
    out
}

pub(super) fn spoken(text: &str) -> String {
    let mut text = text.to_owned();
    for (written, said) in [("4.19", "사일구"), ("GTX-A", "지티엑스 에이"), ("KTX", "케이티엑스"), ("ITX", "아이티엑스"), ("km/h", "킬로미터"), ("km", "킬로미터")] {
        text = text.replace(written, said);
    }
    let mut out = String::with_capacity(2 * text.len());
    let mut rest = &*text;
    let long = |s: &str| s.bytes().take_while(u8::is_ascii_digit).count();
    while let Some(at) = rest.find(|c: char| c.is_ascii_digit()) {
        out.push_str(&rest[..at]);
        let (figures, mut after) = rest[at..].split_at(long(&rest[at..]));
        let part = after.strip_prefix('.').map_or(0, long);
        if part > 0 {
            out += &format!("{} 점 {}", amount(figures.parse().unwrap_or(0)), digits(&after[1..=part]));
            after = &after[1 + part..];
            if after.starts_with(char::is_alphanumeric) {
                out.push(' ');
            }
        } else {
            out += &number(figures, after);
        }
        // Metres, but not the beginning of a word.
        let word = after.trim_start();
        if let Some(more) = word.strip_prefix('m').filter(|w| !w.starts_with(|c: char| c.is_ascii_alphanumeric())) {
            if after.len() > word.len() {
                out.push(' ');
            }
            out += "미터";
            after = more;
        }
        rest = after;
    }
    out + rest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_spelled_out() {
        for (written, said) in [
            ("K5012 열차, 관제입니다.", "K오공일이 열차, 관제입니다."),
            ("앞 2231열차가 350 m부터 시속 25 km 이하", "앞 이이삼일열차가 삼백오십 미터부터 시속 이십오 킬로미터 이하"),
            ("제5012열차 기관사, 15 km 이하", "제오공일이열차 기관사, 십오 킬로미터 이하"),
            ("350m 앞, 1.2 km 앞, 1.5km", "삼백오십 미터 앞, 일 점 이 킬로미터 앞, 일 점 오 킬로미터"),
            ("14시 5분 30초, 9시 20분, 0시 10분", "십사 시 오 분 삼십 초, 아홉 시 이십 분, 영 시 십 분"),
            ("2시간 뒤 3명, 20대, 1대, 11번째", "두 시간 뒤 세 명, 스무 대, 한 대, 열한 번째"),
            ("종로3가역 4호선 3번선, 3호차", "종로삼가역 사호선 삼번선, 삼호차"),
            ("4.19민주묘지역에 KTX 2대.", "사일구민주묘지역에 케이티엑스 두 대."),
            ("10110 m, 100", "만백십 미터, 백"),
            ("5.", "오."),
            ("", ""),
        ] {
            assert_eq!(spoken(written), said);
        }
    }

    #[test]
    fn control_and_the_driver_have_two_voices() {
        let voice = |id: &str, name: &str, lang: &str| Voice { id: id.into(), name: name.into(), lang: lang.into(), local: true, default: false };
        let all = [voice("en.Reed", "Reed", "en-US"), voice("eddy", "Eddy (한국어)", "ko-KR"), voice("ko.Reed", "Reed", "ko-KR"), voice("yuna", "Yuna", "ko-KR")];
        let two = cast(&all).unwrap();
        assert_eq!((&*two.control.id, &*two.driver.id), ("ko.Reed", "yuna"));
        assert_eq!(cast(&all[..2]).map(|c| (c.control.id, c.driver.id)), Some(("eddy".into(), "eddy".into())));
        let one = cast(&all[3..]).unwrap();
        assert_eq!((&*one.control.id, &*one.driver.id), ("yuna", "yuna"));
        assert!(one.control.pitch / one.driver.pitch > 1.18);
        assert_eq!(two.alone(), one);
        assert_eq!(cast(&all[..1]), None);
    }
}
