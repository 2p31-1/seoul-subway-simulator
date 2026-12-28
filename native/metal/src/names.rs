//! 화면, 표지, 방송에 쓰는 글과 묶어 넣는 자료에 운영사의 실제 이름과 전화번호가 없는지 본다.
//! 이름은 `seoul_port::operators`에서 받는다. 앱의 시험에 두어 어느 크레이트에 적어도 걸린다.
//! 다 만든 앱은 `scripts/check-names.py`가 본다.
use std::io::Read;
use std::path::{Path, PathBuf};

/// 글과 주석, 문자를 가려 따옴표 안의 글과 그 줄만 모은다. 시험 묶음은 뺀다.
fn literals(source: &str) -> Vec<(usize, String)> {
    let source = source.split("#[cfg(test)]\nmod tests {").next().unwrap();
    let c: Vec<char> = source.chars().collect();
    let at = |i: usize| c.get(i).copied().unwrap_or('\0');
    let (mut i, mut line, mut out) = (0, 1, vec![]);
    while i < c.len() {
        match c[i] {
            '\n' => line += 1,
            '/' if at(i + 1) == '/' => {
                while i + 1 < c.len() && at(i + 1) != '\n' {
                    i += 1;
                }
            }
            '/' if at(i + 1) == '*' => {
                i += 2;
                while i < c.len() && !(at(i) == '*' && at(i + 1) == '/') {
                    line += usize::from(c[i] == '\n');
                    i += 1;
                }
                i += 1;
            }
            // 따옴표나 역슬래시 문자. 수명 표시는 그냥 지나간다.
            '\'' if at(i + 1) == '\\' => {
                i += 3;
                while i < c.len() && c[i] != '\'' {
                    i += 1;
                }
            }
            '\'' if at(i + 2) == '\'' => i += 2,
            '"' => {
                let hashes = c[..i].iter().rev().take_while(|&&h| h == '#').count();
                let raw = i > hashes && c[i - hashes - 1] == 'r';
                let (from, mut text) = (line, String::new());
                i += 1;
                while i < c.len() {
                    if c[i] == '"' && (!raw || (1..=hashes).all(|k| at(i + k) == '#')) {
                        break;
                    }
                    if c[i] == '\\' && !raw {
                        text.push(c[i]);
                        i += 1;
                    }
                    line += usize::from(at(i) == '\n');
                    text.push(at(i));
                    i += 1;
                }
                out.push((from, text));
            }
            _ => {}
        }
        i += 1;
    }
    out
}
/// 전화번호처럼 보이는 것. 지어낸 번호도 누군가의 번호일 수 있다.
fn telephone(text: &str) -> bool {
    text.split(|c: char| !c.is_ascii_digit() && c != '-').any(|run| {
        let parts: Vec<&str> = run.split('-').collect();
        let long: Vec<usize> = parts.iter().map(|p| p.len()).collect();
        match long[..] {
            [2..=3, 3..=4, 4] => run.starts_with('0'),
            [4, 4] => ["15", "16", "18"].iter().any(|n| run.starts_with(n)),
            _ => false,
        }
    })
}
/// 운영사가 쓰는 실제 이름. 따옴표를 지운 대문자로 견주고, 로마자는 낱말이 떨어진 것만 센다.
const REAL: &[&str] = &[
    "METRO9", "METRO 9", "AREX", "GOLDLINE", "GOLD LINE", "골드라인", "U-LINE", "U LINE", "EVERLINE", "EVER LINE", "에버라인", "KORAIL", "코레일", "NEOTRANS", "네오트랜스",
    "서울교통공사", "서울메트로", "도시철도공사", "인천교통공사", "한국철도공사", "메트로9호선", "메트로 9호선", "남서울경전철", "용인경량전철", "의정부경량전철",
];
fn real(text: &str) -> Option<&'static str> {
    // 주소의 korail.com은 자료의 출처다.
    if text.contains("korail.com") || text.contains("korailtalk") {
        return None;
    }
    // 소문자로만 쓴 것은 재질과 갈래의 이름이다.
    if !text.chars().any(|c| c.is_uppercase() || ('가'..='힣').contains(&c)) {
        return None;
    }
    let plain: String = text.chars().filter(|c| !matches!(c, '\'' | '’' | '‘' | '`' | '\\')).flat_map(char::to_uppercase).collect();
    let letter = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphabetic());
    let apart = |name: &str, at: usize| !name.is_ascii() || !letter(plain[..at].chars().next_back()) && !letter(plain[at + name.len()..].chars().next());
    REAL.iter().copied().find(|&name| plain.match_indices(name).any(|(at, _)| apart(name, at)))
}
#[test]
fn the_search_sees_what_it_should() {
    let source = r##"let a = 'x'; let q = '"'; // "주석"
        label(p, "A’REX", 1.); /* "코레일" */ f(r#"KORAIL "안""#); g("끝\" METRO 9");"##;
    let found: Vec<_> = literals(source).into_iter().map(|(line, text)| (line, real(&text))).collect();
    assert_eq!(found, [(2, Some("AREX")), (2, Some("KORAIL")), (2, Some("METRO 9"))]);
    assert!(telephone("(TEL) 02-123-4567") && telephone("콜센터 1588-0000") && telephone("(02-1234-5678)"));
    assert!(!telephone("2025-12-24") && !telephone("1998-2005") && !telephone("L-1500-2000Z"));
    assert!(real("Gimpo Goldline").is_some() && real("sign-farExit").is_none() && real("Far exit").is_none());
    assert!(real("arex-skylight").is_none() && real("Rail hall").is_none());
}
/// 폴더 아래의 파일 모두. 시험과 만들어진 것은 뺀다.
fn files(root: &Path) -> Vec<PathBuf> {
    let (mut folders, mut out) = (vec![root.to_path_buf()], vec![]);
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap().map(|e| e.unwrap().path()) {
            if !entry.is_dir() {
                out.push(entry);
            } else if !matches!(entry.file_name().unwrap().to_str(), Some("tests" | "target" | "examples" | "licenses")) {
                folders.push(entry);
            }
        }
    }
    out
}
#[test]
fn no_real_name_or_telephone_is_written_out() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let (mut count, mut found) = (0, vec![]);
    for file in files(&root) {
        let shown = file.strip_prefix(&root).unwrap().display().to_string();
        // 이 파일의 목록과 표의 시험은 이름을 적어야 한다.
        if !shown.ends_with(".rs") || shown.ends_with("tests.rs") || shown == "names.rs" {
            continue;
        }
        count += 1;
        for (line, text) in literals(&std::fs::read_to_string(&file).unwrap()) {
            // 간선 열차의 제원에는 자료를 낸 곳을 적는다.
            let source = shown.starts_with("port/train/express") && real(&text) == Some("한국철도공사");
            if real(&text).is_some() && !source || telephone(&text) {
                found.push(format!("{shown}:{line} {text}"));
            }
        }
    }
    assert!(count > 500, "{count}");
    assert!(found.is_empty(), "운영사의 실제 이름이나 전화번호: {found:#?}");
}
/// 자료에는 재질과 갈래의 소문자 이름이 많아, 로마자는 대소문자까지 맞는 것만 센다.
fn in_data(data: &[u8]) -> Option<&'static str> {
    let text = String::from_utf8_lossy(data);
    let written = ["Goldline", "Gold Line", "EverLine", "Everline", "U Line", "U-Line", "Korail", "NeoTrans", "A'REX", "A’REX"];
    let letter = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphabetic());
    let apart = |name: &str, at: usize| !name.is_ascii() || !letter(text[..at].chars().next_back()) && !letter(text[at + name.len()..].chars().next());
    REAL.iter().copied().chain(written).find(|&name| text.match_indices(name).any(|(at, _)| apart(name, at)))
}
#[test]
fn no_real_name_is_in_the_data() {
    assert_eq!(in_data("{\"n\":\"김포골드라인\"}".as_bytes()), Some("골드라인"));
    assert!(in_data(b"goldline-gap") == None && in_data(b"BU LINEN") == None && in_data(b"to U Line 1") == Some("U Line"));
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let list: Vec<_> = ["../assets", "src/port/data", "src/ui/native"]
        .iter()
        .flat_map(|folder| files(&root.join(folder)))
        .filter(|f| f.extension().is_some_and(|e| e == "json" || e == "bin" || e == "txt"))
        .collect();
    assert!(list.len() > 100, "{}", list.len());
    let next = std::sync::atomic::AtomicUsize::new(0);
    let look = || {
        let mut found = vec![];
        while let Some(file) = list.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
            let mut data = std::fs::read(file).unwrap();
            if data.starts_with(&[0x1f, 0x8b]) {
                let packed = std::mem::take(&mut data);
                flate2::read::MultiGzDecoder::new(&packed[..]).read_to_end(&mut data).unwrap();
            }
            if let Some(name) = in_data(&data) {
                found.push(format!("{} {name}", file.display()));
            }
        }
        found
    };
    let found: Vec<_> = std::thread::scope(|s| {
        let all: Vec<_> = (0..4).map(|_| s.spawn(look)).collect();
        all.into_iter().flat_map(|one| one.join().unwrap()).collect()
    });
    assert!(found.is_empty(), "운영사의 실제 이름: {found:#?}");
}
