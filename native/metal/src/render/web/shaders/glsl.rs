//! 웹(three.js)이 조립한 GLSL ES 3.00을 wgpu가 받는 WGSL로 옮긴다.
//!
//! 매크로를 풀고 쓰지 않는 선언을 버린 뒤, 결합 샘플러와 낱개 유니폼을 블록으로
//! 다시 묶어 naga의 GLSL 해석기에 넘긴다. 유니폼의 위치는 naga가 계산한 값을 쓴다.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

/// 삼각형마다 따로 음영한다. 무게중심 좌표를 지원하지 않는 기기에서만 끈다.
pub static SEPARATE: AtomicBool = AtomicBool::new(true);

/// 무게중심 좌표로 바꿀 조각 입력의 자리. 실제 varying은 이 번호까지 쓰지 않는다.
const CORNER: &str = "@location(29)";

type Tokens = Vec<String>;

const POINT: &str = "web_PointCoord";
/// [`sharpened`]에서 밉의 치우침을 담는 유니폼. [`crate::translate`]도 이 이름을 적는다.
pub const SHARP: &str = "web_sharp";

fn word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// 주석을 지우고 줄 이음을 붙인다.
fn strip(source: &str) -> String {
    let bytes: Vec<char> = source.replace("\\\n", " ").chars().collect();
    let mut out = String::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match (bytes[i], bytes.get(i + 1)) {
            ('/', Some('/')) => {
                while i < bytes.len() && bytes[i] != '\n' {
                    i += 1;
                }
            }
            ('/', Some('*')) => {
                i += 2;
                while i < bytes.len() && !(bytes[i] == '*' && bytes.get(i + 1) == Some(&'/')) {
                    if bytes[i] == '\n' {
                        out.push('\n');
                    }
                    i += 1;
                }
                i += 2;
                out.push(' ');
            }
            (c, _) => {
                out.push(c);
                i += 1;
            }
        }
    }
    out
}

fn tokenize(line: &str) -> Tokens {
    let s: Vec<char> = line.chars().collect();
    let mut out = vec![];
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        let start = i;
        let number = c.is_ascii_digit()
            || c == '.' && s.get(i + 1).is_some_and(char::is_ascii_digit);
        if number {
            let hex = c == '0' && matches!(s.get(i + 1), Some('x' | 'X'));
            i += 1;
            while i < s.len()
                && (word(s[i])
                    || s[i] == '.'
                    || !hex && matches!(s[i], '+' | '-') && matches!(s[i - 1], 'e' | 'E'))
            {
                i += 1;
            }
        } else if word(c) {
            while i < s.len() && word(s[i]) {
                i += 1;
            }
        } else {
            let three: String = s[i..(i + 3).min(s.len())].iter().collect();
            let two: String = s[i..(i + 2).min(s.len())].iter().collect();
            i += if matches!(three.as_str(), "<<=" | ">>=") {
                3
            } else if matches!(
                two.as_str(),
                "==" | "!=" | "<=" | ">=" | "&&" | "||" | "^^" | "++" | "--" | "+=" | "-="
                    | "*=" | "/=" | "%=" | "&=" | "|=" | "^=" | "<<" | ">>" | "##"
            ) {
                2
            } else {
                1
            };
        }
        out.push(s[start..i].iter().collect());
    }
    out
}

#[derive(Clone)]
struct Macro {
    params: Option<Vec<String>>,
    body: Tokens,
}

/// 괄호 안 인자를 쉼표로 나눈다. `at`은 여는 괄호의 위치다.
fn arguments(t: &[String], at: usize) -> Option<(Vec<Tokens>, usize)> {
    let mut depth = 0;
    let mut args = vec![vec![]];
    for (i, token) in t.iter().enumerate().skip(at) {
        match token.as_str() {
            "(" | "[" | "{" => {
                depth += 1;
                if depth == 1 {
                    continue;
                }
            }
            ")" | "]" | "}" => {
                depth -= 1;
                if depth == 0 {
                    if args.len() == 1 && args[0].is_empty() {
                        args.clear();
                    }
                    return Some((args, i + 1));
                }
            }
            "," if depth == 1 => {
                args.push(vec![]);
                continue;
            }
            _ => {}
        }
        args.last_mut().unwrap().push(token.clone());
    }
    None
}

fn expand(t: &[String], macros: &HashMap<String, Macro>, hidden: &[String]) -> Tokens {
    let mut out = vec![];
    let mut i = 0;
    while i < t.len() {
        let Some(m) = macros.get(&t[i]).filter(|_| !hidden.contains(&t[i])) else {
            out.push(t[i].clone());
            i += 1;
            continue;
        };
        let mut inner = hidden.to_vec();
        inner.push(t[i].clone());
        match &m.params {
            None => {
                out.extend(expand(&m.body, macros, &inner));
                i += 1;
            }
            Some(params) => {
                let call = (t.get(i + 1).map(String::as_str) == Some("("))
                    .then(|| arguments(t, i + 1))
                    .flatten();
                let Some((args, next)) = call else {
                    out.push(t[i].clone());
                    i += 1;
                    continue;
                };
                let args: Vec<Tokens> = args.iter().map(|a| expand(a, macros, hidden)).collect();
                let mut body = vec![];
                for token in &m.body {
                    match params.iter().position(|p| p == token) {
                        Some(k) => body.extend(args.get(k).cloned().unwrap_or_default()),
                        None => body.push(token.clone()),
                    }
                }
                out.extend(expand(&body, macros, &inner));
                i = next;
            }
        }
    }
    out
}

/// `#if` 식. 정수, 비교, 논리 연산만 쓴다.
fn condition(t: &[String], macros: &HashMap<String, Macro>) -> Result<i64, String> {
    let mut resolved = vec![];
    let mut i = 0;
    while i < t.len() {
        if t[i] == "defined" {
            let paren = t.get(i + 1).map(String::as_str) == Some("(");
            let name = t.get(i + 1 + paren as usize).ok_or("defined")?;
            resolved.push((macros.contains_key(name) as i64).to_string());
            i += if paren { 4 } else { 2 };
        } else {
            resolved.push(t[i].clone());
            i += 1;
        }
    }
    let tokens = expand(&resolved, macros, &[]);
    struct P<'a>(&'a [String], usize);
    impl P<'_> {
        fn peek(&self) -> &str {
            self.0.get(self.1).map_or("", String::as_str)
        }
        fn unary(&mut self) -> i64 {
            let t = self.peek().to_string();
            self.1 += 1;
            match t.as_str() {
                "!" => (self.unary() == 0) as i64,
                "-" => -self.unary(),
                "(" => {
                    let v = self.binary(0);
                    self.1 += 1;
                    v
                }
                // 정의되지 않은 이름은 0이다.
                _ => t.trim_end_matches('u').parse::<f64>().map_or(0, |v| v as i64),
            }
        }
        fn binary(&mut self, floor: u8) -> i64 {
            let mut a = self.unary();
            loop {
                let op = self.peek().to_string();
                let rank = match op.as_str() {
                    "||" => 1,
                    "&&" => 2,
                    "==" | "!=" => 3,
                    "<" | ">" | "<=" | ">=" => 4,
                    "+" | "-" => 5,
                    "*" | "/" | "%" => 6,
                    _ => return a,
                };
                if rank <= floor {
                    return a;
                }
                self.1 += 1;
                let b = self.binary(rank);
                a = match op.as_str() {
                    "||" => (a != 0 || b != 0) as i64,
                    "&&" => (a != 0 && b != 0) as i64,
                    "==" => (a == b) as i64,
                    "!=" => (a != b) as i64,
                    "<" => (a < b) as i64,
                    ">" => (a > b) as i64,
                    "<=" => (a <= b) as i64,
                    ">=" => (a >= b) as i64,
                    "+" => a + b,
                    "-" => a - b,
                    "*" => a * b,
                    "/" => a / b.max(1),
                    _ => a % b.max(1),
                };
            }
        }
    }
    Ok(P(&tokens, 0).binary(0))
}

fn preprocess(source: &str) -> Result<Tokens, String> {
    let mut macros: HashMap<String, Macro> = HashMap::new();
    for (name, value) in [("GL_ES", "1"), ("__VERSION__", "300")] {
        macros.insert(
            name.into(),
            Macro {
                params: None,
                body: vec![value.into()],
            },
        );
    }
    // (지금 켜짐, 앞선 갈래가 이미 켜졌음, 바깥이 켜짐)
    let mut stack: Vec<(bool, bool, bool)> = vec![];
    let mut out = vec![];
    let mut pending: Tokens = vec![];
    for line in strip(source).lines() {
        let trimmed = line.trim_start();
        let live = stack.last().is_none_or(|s| s.0);
        let Some(directive) = trimmed.strip_prefix('#') else {
            if live {
                pending.extend(tokenize(line));
            }
            continue;
        };
        // 함수형 매크로의 인자는 여러 줄에 걸칠 수 있어 지시문 사이를 한꺼번에 푼다.
        out.extend(expand(&std::mem::take(&mut pending), &macros, &[]));
        let directive = directive.trim_start();
        let end = directive.find(|c| !word(c)).unwrap_or(directive.len());
        let (name, rest) = directive.split_at(end);
        match name {
            "if" | "ifdef" | "ifndef" => {
                let on = live
                    && match name {
                        "if" => condition(&tokenize(rest), &macros)? != 0,
                        _ => macros.contains_key(rest.trim()) == (name == "ifdef"),
                    };
                stack.push((on, on, live));
            }
            "elif" => {
                let s = stack.last_mut().ok_or("#elif 짝 없음")?;
                let on = s.2 && !s.1 && condition(&tokenize(rest), &macros)? != 0;
                *s = (on, s.1 || on, s.2);
            }
            "else" => {
                let s = stack.last_mut().ok_or("#else 짝 없음")?;
                *s = (s.2 && !s.1, true, s.2);
            }
            "endif" => {
                stack.pop().ok_or("#endif 짝 없음")?;
            }
            "define" if live => {
                let rest = rest.trim_start();
                let end = rest.find(|c| !word(c)).unwrap_or(rest.len());
                let (key, tail) = rest.split_at(end);
                let (params, body) = if tail.starts_with('(') {
                    let close = tail.find(')').ok_or("#define 괄호")?;
                    let names = tail[1..close]
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                    (Some(names), &tail[close + 1..])
                } else {
                    (None, tail)
                };
                macros.insert(
                    key.into(),
                    Macro {
                        params,
                        body: tokenize(body),
                    },
                );
            }
            "undef" if live => {
                macros.remove(rest.trim());
            }
            _ => {}
        }
    }
    out.extend(expand(&pending, &macros, &[]));
    out.retain(|t| !matches!(t.as_str(), "highp" | "mediump" | "lowp"));
    Ok(out)
}

#[derive(Clone, Debug)]
struct Variable {
    ty: String,
    name: String,
    /// 배열 길이 식의 토큰.
    size: Option<Tokens>,
}

#[derive(Clone, Debug)]
enum Item {
    Uniform(Variable),
    Varying {
        input: bool,
        flat: bool,
        var: Variable,
    },
    Struct(String, Tokens),
    Global(Vec<String>, Tokens),
    Function {
        name: String,
        head: Tokens,
        params: Vec<Tokens>,
        body: Tokens,
    },
}

fn declarators(ty: &str, rest: &[String]) -> Vec<Variable> {
    let mut wrapped = vec!["(".to_string()];
    wrapped.extend_from_slice(rest);
    wrapped.push(")".into());
    arguments(&wrapped, 0)
        .unwrap()
        .0
        .iter()
        .map(|d| Variable {
            ty: ty.into(),
            name: d[0].clone(),
            size: (d.get(1).map(String::as_str) == Some("["))
                .then(|| d[2..d.len() - 1].to_vec()),
        })
        .collect()
}

fn items(t: &[String]) -> Result<Vec<Item>, String> {
    let mut out = vec![];
    let mut i = 0;
    while i < t.len() {
        if t[i] == ";" {
            i += 1;
            continue;
        }
        let start = i;
        let mut depth = 0;
        let mut end = None;
        let mut function = None;
        for (j, token) in t.iter().enumerate().skip(i) {
            match token.as_str() {
                "{" if depth == 0 && j > 0 && t[j - 1] == ")" => {
                    function = Some(j);
                    break;
                }
                "(" | "[" | "{" => depth += 1,
                ")" | "]" | "}" => depth -= 1,
                ";" if depth == 0 => {
                    end = Some(j);
                    break;
                }
                _ => {}
            }
        }
        if let Some(open) = function {
            let mut depth = 0;
            let close = (open..t.len())
                .find(|&j| {
                    match t[j].as_str() {
                        "{" => depth += 1,
                        "}" => depth -= 1,
                        _ => {}
                    }
                    depth == 0
                })
                .ok_or("닫히지 않은 함수")?;
            let paren = (start..open).find(|&j| t[j] == "(").ok_or("함수 머리")?;
            out.push(Item::Function {
                name: t[paren - 1].clone(),
                head: t[start..paren - 1].to_vec(),
                params: arguments(t, paren).ok_or("함수 인자")?.0,
                body: t[open + 1..close].to_vec(),
            });
            i = close + 1;
            continue;
        }
        let end = end.ok_or_else(|| format!("끝나지 않은 선언 {}", t[start..].join(" ")))?;
        let mut d = &t[start..end];
        i = end + 1;
        if d[0] == "precision" {
            continue;
        }
        if d[0] == "layout" {
            d = &d[arguments(d, 1).ok_or("layout")?.1..];
        }
        let mut flat = false;
        while matches!(d[0].as_str(), "flat" | "smooth" | "centroid" | "invariant") {
            flat |= d[0] == "flat";
            d = &d[1..];
        }
        match d[0].as_str() {
            "uniform" => out.extend(declarators(&d[1], &d[2..]).into_iter().map(Item::Uniform)),
            "in" | "out" => {
                for var in declarators(&d[1], &d[2..]) {
                    out.push(Item::Varying {
                        input: d[0] == "in",
                        flat,
                        var,
                    });
                }
            }
            "struct" => out.push(Item::Struct(d[1].clone(), d[3..d.len() - 1].to_vec())),
            _ if d.last().is_some_and(|x| x == ")") && !d.iter().any(|x| x == "=") => {} // 원형 선언
            _ => {
                let skip = 1 + (d[0] == "const") as usize;
                let names = {
                    let mut wrapped = vec!["(".to_string()];
                    wrapped.extend_from_slice(&d[skip..]);
                    wrapped.push(")".into());
                    let list = arguments(&wrapped, 0).unwrap().0;
                    list.iter().map(|x| x[0].clone()).collect()
                };
                out.push(Item::Global(names, d.to_vec()));
            }
        }
    }
    Ok(out)
}

fn sampler(ty: &str) -> bool {
    ty.contains("sampler")
}

/// 프로그램이 실제로 쓰는 선언만 남긴다.
fn reachable(list: Vec<Item>) -> Vec<Item> {
    let mut index: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, item) in list.iter().enumerate() {
        match item {
            Item::Uniform(v) | Item::Varying { var: v, .. } => {
                index.entry(v.name.clone()).or_default().push(i)
            }
            Item::Struct(n, _) | Item::Function { name: n, .. } => {
                index.entry(n.clone()).or_default().push(i)
            }
            Item::Global(names, _) => {
                for n in names {
                    index.entry(n.clone()).or_default().push(i);
                }
            }
        }
    }
    let mut seen = HashSet::new();
    let mut queue = index.get("main").cloned().unwrap_or_default();
    while let Some(i) = queue.pop() {
        if !seen.insert(i) {
            continue;
        }
        let mut visit = |t: &str| {
            if let Some(next) = index.get(t) {
                queue.extend(next);
            }
        };
        match &list[i] {
            Item::Uniform(v) | Item::Varying { var: v, .. } => {
                visit(&v.ty);
                v.size.iter().flatten().for_each(|t| visit(t));
            }
            Item::Struct(_, body) | Item::Global(_, body) => body.iter().for_each(|t| visit(t)),
            Item::Function {
                head, params, body, ..
            } => {
                head.iter().for_each(|t| visit(t));
                params.iter().flatten().for_each(|t| visit(t));
                // 지역 변수가 전역 이름을 가리는 경우 남는 선언은 무해하다.
                let mut previous = "";
                for t in body {
                    if previous != "." {
                        visit(t);
                    }
                    previous = t;
                }
            }
        }
    }
    list.into_iter()
        .enumerate()
        .filter(|(i, _)| seen.contains(i))
        .map(|(_, x)| x)
        .collect()
}

fn number(t: &Tokens) -> Result<usize, String> {
    condition(t, &HashMap::new()).map(|v| v as usize)
}

/// `name[ 2 ]`처럼 상수로 고른 샘플러 배열 원소를 낱개 이름으로 바꾼다.
fn scalar_samplers(t: &[String], arrays: &HashSet<String>) -> Tokens {
    let mut out = vec![];
    let mut i = 0;
    while i < t.len() {
        if arrays.contains(&t[i]) && t.get(i + 1).map(String::as_str) == Some("[") {
            out.push(format!("{}_{}", t[i], t[i + 2]));
            i += 4;
        } else {
            out.push(t[i].clone());
            i += 1;
        }
    }
    out
}

/// 샘플러를 인자로 받는 함수는 넘긴 샘플러마다 사본을 만든다.
fn specialise(list: Vec<Item>, samplers: &HashSet<String>) -> Result<Vec<Item>, String> {
    let mut templates: HashMap<String, Item> = HashMap::new();
    let mut rest = vec![];
    for item in list {
        match &item {
            Item::Function { name, params, .. }
                if params.iter().any(|p| p.iter().any(|t| sampler(t))) =>
            {
                templates.insert(name.clone(), item);
            }
            _ => rest.push(item),
        }
    }
    if templates.is_empty() {
        return Ok(rest);
    }
    fn rewrite(
        t: &[String],
        samplers: &HashSet<String>,
        templates: &HashMap<String, Item>,
        made: &mut HashSet<String>,
        out: &mut Vec<Item>,
    ) -> Result<Tokens, String> {
        let mut result = vec![];
        let mut i = 0;
        while i < t.len() {
            let Some(Item::Function {
                name,
                head,
                params,
                body,
            }) = templates.get(&t[i])
            else {
                result.push(t[i].clone());
                i += 1;
                continue;
            };
            let (args, next) = arguments(t, i + 1).ok_or("샘플러 함수 호출")?;
            let mut key = name.clone();
            let mut bound = HashMap::new();
            let mut kept = vec![];
            let mut values = vec![];
            for (p, a) in params.iter().zip(&args) {
                if p.iter().any(|t| sampler(t)) {
                    if a.len() != 1 || !samplers.contains(&a[0]) {
                        return Err(format!("{name}에 넘긴 샘플러를 정할 수 없음: {a:?}"));
                    }
                    key += "__";
                    key += &a[0];
                    bound.insert(p.last().unwrap().clone(), a[0].clone());
                } else {
                    kept.push(p.clone());
                    values.push(rewrite(a, samplers, templates, made, out)?);
                }
            }
            if made.insert(key.clone()) {
                let body: Tokens = body
                    .iter()
                    .map(|t| bound.get(t).unwrap_or(t).clone())
                    .collect();
                let body = rewrite(&body, samplers, templates, made, out)?;
                out.push(Item::Function {
                    name: key.clone(),
                    head: head.clone(),
                    params: kept,
                    body,
                });
            }
            result.push(key);
            result.push("(".into());
            for (k, v) in values.into_iter().enumerate() {
                if k > 0 {
                    result.push(",".into());
                }
                result.extend(v);
            }
            result.push(")".into());
            i = next;
        }
        Ok(result)
    }
    let mut made = HashSet::new();
    let mut out = vec![];
    for item in rest {
        match item {
            Item::Function {
                name,
                head,
                params,
                body,
            } => {
                let mut extra = vec![];
                let body = rewrite(&body, samplers, &templates, &mut made, &mut extra)?;
                out.extend(extra);
                out.push(Item::Function {
                    name,
                    head,
                    params,
                    body,
                });
            }
            other => out.push(other),
        }
    }
    Ok(out)
}

/// 값이 바뀌는 주기에 따라 유니폼을 나눈 묶음. wgpu의 바인드 그룹 번호와 같다.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Group {
    /// 카메라, 조명, 안개, 환경맵, 그림자. 패스마다 한 번 쓴다.
    Frame = 0,
    /// 재질 값과 맵.
    Material = 1,
    /// 물체 행렬과 모프. 그릴 때마다 바뀐다.
    Object = 2,
}

pub fn group(name: &str) -> Group {
    match name {
        "modelMatrix" | "modelViewMatrix" | "normalMatrix" | "receiveShadow"
        | "morphTargetBaseInfluence" | "morphTargetInfluences" | "morphTargetsTexture"
        | "morphTargetsTextureSize" | "morphTexture" | "poseTexture" | "center" => Group::Object,
        "projectionMatrix" | "viewMatrix" | "cameraPosition" | "isOrthographic"
        | "ambientLightColor" | "lightProbe" | "directionalLights" | "spotLights"
        | "pointLights" | "hemisphereLights" | "directionalLightShadows" | "spotLightShadows"
        | "directionalShadowMatrix" | "spotLightMatrix" | "directionalShadowMap"
        | "spotShadowMap" | "directionalShadowMap_0" | "spotShadowMap_0" | "fogColor"
        | "fogDensity" | "dfgLUT" | "envMap" | "envMapRotation" | "envMapIntensity" | "web_envMapMaxLod" | "toneMappingExposure"
        | "web_viewport" | "web_wide" | "web_depth" | "web_skin" | "web_clouds" | "web_overcast" | SHARP => Group::Frame,
        _ => Group::Material,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Dimension {
    D2,
    Array,
    Cube,
    Shadow,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Texture {
    pub name: String,
    pub group: Group,
    /// 텍스처의 바인딩. 샘플러는 바로 다음 번호다.
    pub binding: u32,
    pub dimension: Dimension,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Scalar {
    Float,
    Int,
}

/// 유니폼 블록에서 값 하나가 놓이는 자리.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Slot {
    pub offset: u32,
    pub scalar: Scalar,
    pub columns: u32,
    pub rows: u32,
    /// 배열 길이와 간격. 배열이 아니면 (1, 0).
    pub array: (u32, u32),
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Block {
    pub size: u32,
    /// `directionalLights[0].color`처럼 구조체는 펼친 이름을 쓴다.
    pub slots: BTreeMap<String, Slot>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Attribute {
    pub name: String,
    pub location: u32,
    pub components: u32,
    pub columns: u32,
    pub integer: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Program {
    /// 점을 사각형으로 펼친다. 정점 여섯 개를 점 개수만큼 인스턴스로 그려야 한다.
    pub points: bool,
    pub vertex: String,
    pub fragment: String,
    pub attributes: Vec<Attribute>,
    pub blocks: [Block; 3],
    pub textures: Vec<Texture>,
}

/// 재질의 그림인지. 땅의 쓰임을 적은 표와 강에 비친 화면은 그림이 아니다.
pub fn pictured(t: &Texture) -> bool {
    t.group == Group::Material && t.dimension == Dimension::D2 && !matches!(t.name.as_str(), "landUse" | "reflectedCity")
}

/// `pictures`를 읽는 곳에 치우침을 더한다. 밉을 스스로 고른 `textureLod`와, 칸을 하나씩 집어 표처럼 읽는 것은 그대로 둔다.
fn sharpen(t: &[String], pictures: &HashSet<&str>) -> Tokens {
    let mut out = vec![];
    let mut i = 0;
    while i < t.len() {
        let call = matches!(t[i].as_str(), "texture" | "textureGrad") && t.get(i + 1).is_some_and(|x| x == "(");
        let Some((args, next)) = call.then(|| arguments(t, i + 1)).flatten() else {
            out.push(t[i].clone());
            i += 1;
            continue;
        };
        let mut args: Vec<Tokens> = args.iter().map(|a| sharpen(a, pictures)).collect();
        let picture = matches!(args.first().map(Vec::as_slice), Some([name]) if pictures.contains(name.as_str()));
        match args.len() {
            2 if picture && args[1].iter().all(|x| x != "floor") => args.push(vec![SHARP.into()]),
            // 미분을 함께 줄이면 그만큼 앞의 밉을 읽는다.
            4 if picture => {
                for d in &mut args[2..] {
                    d.insert(0, "(".into());
                    d.extend([")", "*", "exp2", "(", SHARP, ")"].map(String::from));
                }
            }
            _ => {}
        }
        out.extend([t[i].clone(), "(".into()]);
        out.extend(args.join(&",".to_string()));
        out.push(")".into());
        i = next;
    }
    out
}

struct Uniforms {
    blocks: [Vec<Variable>; 3],
    textures: Vec<Texture>,
    structs: BTreeMap<String, Tokens>,
}

fn shape(ty: &str) -> (u32, u32, bool) {
    match ty {
        "float" => (1, 1, false),
        "vec2" => (1, 2, false),
        "vec3" => (1, 3, false),
        "vec4" => (1, 4, false),
        "mat2" => (2, 2, false),
        "mat3" => (3, 3, false),
        "mat4" => (4, 4, false),
        "int" | "bool" | "uint" => (1, 1, true),
        "ivec2" | "bvec2" | "uvec2" => (1, 2, true),
        "ivec3" | "bvec3" | "uvec3" => (1, 3, true),
        _ => (1, 4, true),
    }
}

fn load(source: &str) -> Result<Vec<Item>, String> {
    Ok(reachable(items(&preprocess(source)?)?))
}

fn print(tokens: &[String]) -> String {
    let mut s = String::new();
    for t in tokens {
        s += t;
        s.push(if matches!(t.as_str(), ";" | "{" | "}") {
            '\n'
        } else {
            ' '
        });
    }
    s
}

/// 한 단계의 소스를 naga가 읽는 GLSL 4.5로 쓴다.
fn emit(
    list: Vec<Item>,
    uniforms: &Uniforms,
    varyings: &[(Variable, bool, u32)],
    attributes: &[Attribute],
    vertex: bool,
) -> Result<String, String> {
    let mut samplers = HashSet::new();
    let mut arrays = HashSet::new();
    for item in &list {
        if let Item::Uniform(v) = item
            && sampler(&v.ty)
            && v.size.is_some()
        {
            arrays.insert(v.name.clone());
        }
    }
    for t in &uniforms.textures {
        samplers.insert(t.name.clone());
    }
    let list: Vec<Item> = list
        .into_iter()
        .map(|item| match item {
            Item::Function {
                name,
                head,
                params,
                body,
            } => Item::Function {
                name,
                head,
                params,
                body: scalar_samplers(&body, &arrays),
            },
            other => other,
        })
        .collect();
    let used: HashSet<String> = list
        .iter()
        .filter_map(|i| match i {
            Item::Uniform(v) => Some(v.name.clone()),
            _ => None,
        })
        .collect();
    let mut list = specialise(list, &samplers)?;
    if used.contains(SHARP) {
        let pictures = uniforms.textures.iter().filter(|t| pictured(t)).map(|t| t.name.as_str()).collect();
        for item in &mut list {
            if let Item::Function { body, .. } = item {
                *body = sharpen(body, &pictures);
            }
        }
    }
    let mut out = String::from("#version 450\n");
    for (name, body) in &uniforms.structs {
        if uniforms.blocks.iter().flatten().any(|v| &v.ty == name) {
            out += &format!("struct {name} {{\n{}}};\n", print(body));
        }
    }
    for (g, block) in uniforms.blocks.iter().enumerate() {
        if block.iter().any(|v| used.contains(&v.name)) {
            out += &format!("layout(set={g}, binding=0, std140) uniform Block{g} {{\n");
            // 치우침은 조각 셰이더만 읽고 블록의 맨 끝에 있다. 정점 쪽에서 빼면 정점의 글이 짝과 같다.
            for v in block.iter().filter(|v| !vertex || v.name != SHARP) {
                // 불리언과 실수 배열은 블록에 그대로 둘 수 없어 감싸 놓고 쓸 때 푼다.
                let (ty, size) = match (v.ty.as_str(), &v.size) {
                    ("bool", _) => ("int".into(), String::new()),
                    ("float", Some(n)) => {
                        ("vec4".into(), format!("[{}]", number(n)?.div_ceil(4).max(1)))
                    }
                    (ty, Some(n)) => (ty.to_string(), format!("[{}]", number(n)?)),
                    (ty, None) => (ty.to_string(), String::new()),
                };
                out += &format!("  {ty} {}{size};\n", v.name);
            }
            out += "};\n";
        }
    }
    let mut kinds = HashMap::new();
    for t in &uniforms.textures {
        let base = used.contains(&t.name)
            || t.name
                .rsplit_once('_')
                .is_some_and(|(n, _)| used.contains(n) && arrays.contains(n));
        if base {
            let (image, sampler, combined) = match t.dimension {
                Dimension::D2 => ("texture2D", "sampler", "sampler2D"),
                Dimension::Array => ("texture2DArray", "sampler", "sampler2DArray"),
                Dimension::Cube => ("textureCube", "sampler", "samplerCube"),
                Dimension::Shadow => ("texture2D", "samplerShadow", "sampler2DShadow"),
            };
            let (g, b) = (t.group as u32, t.binding);
            out += &format!(
                "layout(set={g}, binding={b}) uniform {image} {0};\nlayout(set={g}, binding={1}) uniform {sampler} {0}_smp;\n",
                t.name,
                b + 1
            );
            kinds.insert(t.name.clone(), combined);
        }
    }
    let mut integers = HashSet::new();
    if vertex {
        for a in attributes {
            let n = a.components;
            let ty = match (a.columns, a.integer) {
                (4, _) => "mat4".to_string(),
                (3, _) => "mat3".to_string(),
                // 바이트를 그대로 읽는 속성뿐이라 모두 부호가 없다.
                (_, true) => format!("uvec{n}"),
                (_, false) if n == 1 => "float".into(),
                _ => format!("vec{n}"),
            };
            if a.columns > 1 {
                // 행렬 속성은 열마다 자리 하나를 쓴다. 인스턴스 행렬의 마지막 행은 늘
                // (0, 0, 0, 1)이라 버퍼에 두지 않는다. 그러면 w는 1로 읽힌다.
                for c in 0..a.columns {
                    out += &format!("layout(location={}) in vec{n} {}_c{c};\n", a.location + c, a.name);
                }
                out += &format!("{ty} {};\n", a.name);
            } else {
                out += &format!("layout(location={}) in {ty} {};\n", a.location, a.name);
            }
        }
    }
    // wgpu에는 점의 크기가 없다. 점마다 삼각형 둘을 그리고 속성은 점 단위로 읽는다.
    let points = varyings.iter().any(|(v, ..)| v.name == POINT);
    if points && vertex {
        out += "float gl_PointSize;\n";
    }
    let way = if vertex { "out" } else { "in" };
    for (v, flat, location) in varyings {
        let flat = if *flat { "flat " } else { "" };
        match &v.size {
            Some(n) => {
                let n = number(n)?;
                for k in 0..n {
                    out += &format!("layout(location={}) {flat}{way} {} {}_{k};\n", location + k as u32, v.ty, v.name);
                }
                out += &format!("{} {}[{n}];\n", v.ty, v.name);
            }
            None => out += &format!("layout(location={location}) {flat}{way} {} {};\n", v.ty, v.name),
        }
    }
    if !vertex {
        for item in &list {
            if let Item::Varying {
                input: false, var, ..
            } = item
            {
                out += &format!("layout(location=0) out {} {};\n", var.ty, var.name);
            }
        }
    }
    let booleans: HashSet<&str> = uniforms
        .blocks
        .iter()
        .flatten()
        .filter(|v| v.ty == "bool")
        .map(|v| v.name.as_str())
        .collect();
    let floats: HashSet<&str> = uniforms
        .blocks
        .iter()
        .flatten()
        .filter(|v| v.ty == "float" && v.size.is_some())
        .map(|v| v.name.as_str())
        .collect();
    if vertex {
        for name in ["gl_VertexID", "gl_InstanceID"] {
            integers.insert(name);
        }
    }
    let body_of = |body: &Tokens| -> Tokens {
        let mut out: Tokens = vec![];
        let mut i = 0;
        while i < body.len() {
            let t = &body[i];
            let field = i > 0 && body[i - 1] == ".";
            if field {
                out.push(t.clone());
            } else if let Some(combined) = kinds.get(t) {
                out.push(format!("{combined}({t}, {t}_smp)"));
            } else if t == "gl_PointCoord" {
                out.push(POINT.into());
            } else if booleans.contains(t.as_str()) {
                out.push(format!("({t} != 0)"));
            } else if floats.contains(t.as_str()) && body.get(i + 1).is_some_and(|x| x == "[") {
                let k = &body[i + 2];
                out.push(format!("{t}[{k} / 4][{k} % 4]"));
                i += 3;
            } else if integers.contains(t.as_str()) {
                out.push(
                    if t == "gl_VertexID" {
                        "int(gl_VertexIndex)"
                    } else {
                        "int(gl_InstanceIndex)"
                    }
                    .into(),
                );
            } else {
                out.push(t.clone());
            }
            i += 1;
        }
        out
    };
    for item in &list {
        match item {
            Item::Struct(name, body) if !uniforms.blocks.iter().flatten().any(|v| &v.ty == name) => {
                out += &format!("struct {name} {{\n{}}};\n", print(body));
            }
            Item::Global(_, tokens) => {
                out += &print(&body_of(tokens));
                out += ";\n";
            }
            Item::Function {
                name,
                head,
                params,
                body,
            } => {
                let params: Vec<String> = params
                    .iter()
                    .map(|p| {
                        // `const in`은 사본을 받는 것과 같다.
                        let p: Vec<&str> = p
                            .iter()
                            .map(String::as_str)
                            .filter(|t| !matches!(*t, "const"))
                            .collect();
                        p.join(" ")
                    })
                    .collect();
                let name = if name == "main" { "web_main" } else { name };
                out += &format!(
                    "{} {name}({}) {{\n{}}}\n",
                    head.join(" "),
                    params.join(", "),
                    print(&body_of(body))
                );
            }
            _ => {}
        }
    }
    let uses = |names: &[&str]| {
        list.iter()
            .any(|i| matches!(i, Item::Function { body, .. } if body.iter().any(|t| names.contains(&t.as_str()))))
    };
    let separate =
        !vertex && SEPARATE.load(Relaxed) && uses(&["dFdx", "dFdy", "fwidth"]) && uses(&["pc_fragColor"]);
    if separate {
        out += "layout(location = 29) in vec3 web_corner;\n";
    }
    out += "void main() {\n";
    if vertex {
        for a in attributes.iter().filter(|a| a.columns > 1) {
            let columns: Vec<String> = (0..a.columns)
                .map(|c| match a.columns {
                    // 0을 상수로 쓰면 Metal이 곱셈을 다시 묶어 정점 자리가 웹과 미세하게 달라진다.
                    4 if c < 3 => format!("vec4({0}_c{c}.xyz, {0}_c{c}.w - 1.0)", a.name),
                    _ => format!("{}_c{c}", a.name),
                })
                .collect();
            out += &format!("  {} = mat{}({});\n", a.name, a.columns, columns.join(", "));
        }
    }
    let spread = |out: &mut String| -> Result<(), String> {
        for (v, _, _) in varyings {
            if let Some(n) = &v.size {
                for k in 0..number(n)? {
                    *out += &if vertex {
                        format!("  {0}_{k} = {0}[{k}];\n", v.name)
                    } else {
                        format!("  {0}[{k}] = {0}_{k};\n", v.name)
                    };
                }
            }
        }
        Ok(())
    };
    if vertex {
        out += "  web_main();\n";
        spread(&mut out)?;
        if points {
            out += &format!(
                "  int k = int(gl_VertexIndex);
  vec2 corner = vec2(k == 1 || k == 2 || k == 4 ? 1.0 : 0.0, k == 2 || k == 4 || k == 5 ? 1.0 : 0.0);
  {POINT} = vec2(corner.x, 1.0 - corner.y);
  gl_Position.xy += (corner * 2.0 - 1.0) * gl_PointSize / web_viewport * gl_Position.w;\n"
            );
        }
        // 행 0이 WebGL처럼 아래쪽이 되도록 뒤집고 깊이를 0~1로 옮긴다.
        // 텍스처 좌표, gl_FragCoord, dFdy가 모두 WebGL과 같아진다.
        out += "  gl_Position.y = -gl_Position.y;\n";
        // 깊이 식이 상수로 정해지면 컴파일러가 앞의 행렬 곱과 묶어 다시 정리한다. 원점에서
        // 수십 km 떨어진 곳에서는 그 반올림 차이가 그림자 편향보다 크다. ANGLE처럼 실행
        // 중의 값으로 가려 두면 같은 순서로 계산한다. web_depth는 늘 0이다.
        out += "  gl_Position.z = gl_Position.z * (web_depth < 0.0 ? -1.0 : 1.0);\n";
        out += "  if (web_depth == 0.0) gl_Position.z = (gl_Position.z + gl_Position.w) * 0.5;\n";
    } else {
        spread(&mut out)?;
        out += "  web_main();\n";
        // Apple GPU는 색인으로 이어진 삼각형들의 화소를 한 묶음으로 합쳐 음영한다. 그러면
        // dFdx가 이웃 삼각형과의 차이가 되어, 법선 미분으로 거칠기를 높이는 모서리가
        // WebGL과 달라진다. 무게중심 좌표를 읽는 셰이더는 합치지 않는다. MSAA에서는 화소
        // 중심이 작은 삼각형 밖에 놓여 좌표가 1을 크게 넘으므로 나올 수 없는 값과 견준다.
        if separate {
            out += "  if (web_corner.x == 1.5e30) pc_fragColor = vec4(0.0);\n";
        }
    }
    out += "}\n";
    Ok(out)
}

fn reflect(module: &naga::Module, blocks: &mut [Block; 3]) {
    fn walk(
        module: &naga::Module,
        ty: naga::Handle<naga::Type>,
        name: &str,
        offset: u32,
        array: (u32, u32),
        out: &mut BTreeMap<String, Slot>,
    ) {
        use naga::TypeInner as I;
        let scalar = |s: &naga::Scalar| {
            if s.kind == naga::ScalarKind::Float {
                Scalar::Float
            } else {
                Scalar::Int
            }
        };
        let mut push = |scalar, columns, rows| {
            out.insert(
                name.to_string(),
                Slot {
                    offset,
                    scalar,
                    columns,
                    rows,
                    array,
                },
            );
        };
        match &module.types[ty].inner {
            I::Scalar(s) => push(scalar(s), 1, 1),
            I::Vector { size, scalar: s } => push(scalar(s), 1, *size as u32),
            I::Matrix { columns, rows, .. } => push(Scalar::Float, *columns as u32, *rows as u32),
            I::Array { base, size, stride } => {
                let naga::ArraySize::Constant(n) = size else {
                    return;
                };
                if matches!(module.types[*base].inner, I::Struct { .. }) {
                    for k in 0..n.get() {
                        walk(module, *base, &format!("{name}[{k}]"), offset + k * stride, (1, 0), out);
                    }
                } else {
                    walk(module, *base, name, offset, (n.get(), *stride), out);
                }
            }
            I::Struct { members, .. } => {
                for m in members {
                    let field = m.name.as_deref().unwrap_or("");
                    walk(module, m.ty, &format!("{name}.{field}"), offset + m.offset, (1, 0), out);
                }
            }
            _ => {}
        }
    }
    for (_, v) in module.global_variables.iter() {
        let (naga::AddressSpace::Uniform, Some(b)) = (v.space, &v.binding) else {
            continue;
        };
        if let naga::TypeInner::Struct { members, span } = &module.types[v.ty].inner {
            let block = &mut blocks[b.group as usize];
            block.size = *span;
            for m in members {
                walk(module, m.ty, m.name.as_deref().unwrap_or(""), m.offset, (1, 0), &mut block.slots);
            }
        }
    }
}

fn compile(source: &str, stage: naga::ShaderStage) -> Result<(naga::Module, String), String> {
    let mut front = naga::front::glsl::Frontend::default();
    let module = front
        .parse(&naga::front::glsl::Options::from(stage), source)
        .map_err(|e| e.emit_to_string(source))?;
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all() & !naga::valid::ValidationFlags::CONTROL_FLOW_UNIFORMITY,
        naga::valid::Capabilities::all(),
    )
    .validate(&module)
    .map_err(|e| format!("{:?}", e.into_inner()))?;
    let text = naga::back::wgsl::write_string(&module, &info, naga::back::wgsl::WriterFlags::empty())
        .map_err(|e| e.to_string())?;
    // naga의 GLSL 해석기는 무게중심 좌표를 정수 하나로 읽으므로 이름만 빌린 입력을 바꿔 쓴다.
    let text = match text.find(CORNER) {
        Some(at) => {
            let end = at + text[at..].find(" web_corner").ok_or("무게중심 입력")?;
            format!("{}@builtin(barycentric){}", &text[..at], &text[end..])
        }
        None => text,
    };
    Ok((module, format!("diagnostic(off, derivative_uniformity);\n{text}")))
}

/// 그림자 좌표의 행렬 곱을 성분마다의 합으로 풀어 적는다.
///
/// 원점에서 수십 km 떨어진 곳에서는 이 곱의 반올림이 그림자 편향보다 커서, 더하는 순서가 다르면
/// 자기 그림자가 웹과 다른 자리에 생긴다. 행렬과 벡터의 곱으로 두면 Metal이 Chrome과 다른 순서로
/// 묶는다. 정점 자리(`gl_Position`)는 지금의 곱이 Chrome과 같으므로 풀지 않는다. 풀면 달라진다.
fn shadow_sums(vertex: &str) -> Result<String, String> {
    let mut out = vertex.to_string();
    for matrix in ["spotLightMatrix", "directionalShadowMatrix"] {
        for k in 0..4 {
            let m = format!("{matrix}[ {k} ]");
            let sum = format!(
                "( ( {m}[ 0 ] * shadowWorldPosition.x + {m}[ 1 ] * shadowWorldPosition.y ) \
                 + {m}[ 2 ] * shadowWorldPosition.z ) + {m}[ 3 ] * shadowWorldPosition.w"
            );
            out = out.replace(&format!("{m} * shadowWorldPosition"), &sum);
        }
        if out.contains(&format!("{matrix}[ i ] * shadowWorldPosition")) {
            return Err(format!("{matrix}: 풀리지 않은 반복문"));
        }
    }
    Ok(out)
}

/// WebGLProgram이 컴파일하는 최종 GLSL 한 쌍을 옮긴다.
pub fn translate(vertex: &str, fragment: &str) -> Result<Program, String> {
    convert(vertex, fragment, false)
}

/// [`translate`]와 같되 재질의 그림은 `web_sharp`만큼 치우친 밉에서 읽는다. 정점 셰이더와 자리는 그대로다.
pub fn sharpened(vertex: &str, fragment: &str) -> Result<Program, String> {
    convert(vertex, fragment, true)
}

fn convert(vertex: &str, fragment: &str, sharp: bool) -> Result<Program, String> {
    let (mut v, mut f) = (load(&shadow_sums(vertex)?)?, load(fragment)?);
    if sharp {
        f.push(Item::Uniform(Variable { ty: "float".into(), name: SHARP.into(), size: None }));
    }
    let points = v.iter().any(|i| matches!(i, Item::Function { body, .. } if body.iter().any(|t| t == "gl_PointSize")));
    if points {
        v.push(Item::Uniform(Variable {
            ty: "vec2".into(),
            name: "web_viewport".into(),
            size: None,
        }));
    }
    v.push(Item::Uniform(Variable {
        ty: "float".into(),
        name: "web_depth".into(),
        size: None,
    }));
    let mut uniforms = Uniforms {
        blocks: Default::default(),
        textures: vec![],
        structs: BTreeMap::new(),
    };
    let mut next = [1u32; 3];
    let mut known = HashSet::new();
    for item in v.iter().chain(&f) {
        match item {
            Item::Struct(name, body) => {
                let mut body = body.clone();
                // std140에서 벡터가 없는 구조체 배열은 16바이트 간격으로 채워진다.
                if !body.iter().any(|t| matches!(t.as_str(), "vec3" | "vec4" | "mat3" | "mat4")) {
                    body.extend(["vec4", "std140_pad", ";"].map(String::from));
                }
                uniforms.structs.insert(name.clone(), body);
            }
            Item::Uniform(u) if known.insert(u.name.clone()) => {
                if !sampler(&u.ty) {
                    uniforms.blocks[group(&u.name) as usize].push(u.clone());
                    continue;
                }
                let dimension = match u.ty.as_str() {
                    "sampler2D" => Dimension::D2,
                    "samplerCube" => Dimension::Cube,
                    "sampler2DArray" => Dimension::Array,
                    "sampler2DShadow" => Dimension::Shadow,
                    other => return Err(format!("지원하지 않는 샘플러 {other}")),
                };
                let names = match &u.size {
                    Some(n) => (0..number(n)?).map(|k| format!("{}_{k}", u.name)).collect(),
                    None => vec![u.name.clone()],
                };
                for name in names {
                    let g = group(&u.name);
                    uniforms.textures.push(Texture {
                        name,
                        group: g,
                        binding: next[g as usize],
                        dimension,
                    });
                    next[g as usize] += 2;
                }
            }
            _ => {}
        }
    }
    let mut attributes = vec![];
    let mut location = 0;
    for item in &v {
        if let Item::Varying {
            input: true, var, ..
        } = item
        {
            let (columns, rows, integer) = shape(&var.ty);
            attributes.push(Attribute {
                name: var.name.clone(),
                location,
                components: rows,
                columns,
                integer,
            });
            location += columns;
        }
    }
    // 정점 쪽 출력을 기준으로 자리를 나누고 조각 쪽이 읽는 것만 남긴다.
    let wanted: HashSet<&str> = f
        .iter()
        .filter_map(|i| match i {
            Item::Varying {
                input: true, var, ..
            } => Some(var.name.as_str()),
            _ => None,
        })
        .collect();
    let mut varyings = vec![];
    let mut location = 0;
    for item in &v {
        if let Item::Varying {
            input: false,
            flat,
            var,
        } = item
            && wanted.contains(var.name.as_str())
        {
            varyings.push((var.clone(), *flat, location));
            location += match &var.size {
                Some(n) => number(n)? as u32,
                None => 1,
            };
        }
    }
    if points {
        let var = Variable {
            ty: "vec2".into(),
            name: POINT.into(),
            size: None,
        };
        varyings.push((var, false, location));
    }
    // 조각 쪽에서 읽지 않는 출력은 일반 전역 변수로 남긴다.
    let mut dropped = vec![];
    for item in &v {
        if let Item::Varying {
            input: false, var, ..
        } = item
            && !wanted.contains(var.name.as_str())
        {
            let mut t = vec![var.ty.clone(), var.name.clone()];
            if let Some(n) = &var.size {
                t.push("[".into());
                t.extend(n.clone());
                t.push("]".into());
            }
            dropped.push(Item::Global(vec![var.name.clone()], t));
        }
    }
    dropped.extend(v);
    let vertex = emit(dropped, &uniforms, &varyings, &attributes, true)?;
    let fragment = emit(f, &uniforms, &varyings, &attributes, false)?;
    let (vm, vertex) = compile(&vertex, naga::ShaderStage::Vertex)
        .map_err(|e| format!("정점 셰이더: {e}\n{vertex}"))?;
    let (fm, fragment) = compile(&fragment, naga::ShaderStage::Fragment)
        .map_err(|e| format!("조각 셰이더: {e}\n{fragment}"))?;
    let mut blocks: [Block; 3] = Default::default();
    reflect(&vm, &mut blocks);
    reflect(&fm, &mut blocks);
    Ok(Program {
        points,
        vertex,
        fragment,
        attributes,
        blocks,
        textures: uniforms.textures,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const VERTEX: &str = "
        #define attribute in
        #define varying out
        uniform mat4 modelViewMatrix; uniform mat4 projectionMatrix; uniform bool isOrthographic;
        uniform float morphTargetInfluences[ 3 ];
        attribute vec3 position; attribute mat4 instanceMatrix;
        varying vec2 at[ 2 ]; varying vec3 unused;
        #define scaled( a, b ) ( ( a ) * b )
        void main(){
            float sum = 0.;
            for ( int i = 0; i < 3; i ++ ) sum += morphTargetInfluences[ i ];
            at[ 0 ] = position.xy; at[ 1 ] = scaled( position.xy + sum, 2. ); unused = position;
            gl_Position = projectionMatrix * modelViewMatrix * instanceMatrix * vec4( position, 1. );
            if ( isOrthographic ) gl_Position.x += 1.;
        }";
    const FRAGMENT: &str = "
        #define varying in
        layout(location = 0) out highp vec4 pc_fragColor;
        #define gl_FragColor pc_fragColor
        struct Shadow { float bias; vec2 size; };
        uniform Shadow shadows[ 2 ];
        uniform sampler2D map; uniform sampler2D spare; uniform sampler2D many[ 2 ];
        varying vec2 at[ 2 ];
        vec4 twice( sampler2D source, vec2 p ){ return texture( source, p ) + texture( source, p * 2. ); }
        #if defined( MISSING ) || 1 > 2
        broken
        #elif 2 * 3 == 6
        void main(){ gl_FragColor = twice( map, at[ 0 ] ) + twice( many[ 1 ], at[ 1 ] ) * shadows[ 1 ].bias; }
        #endif";

    #[test]
    fn shadow_coordinates_are_sums_and_positions_are_products() {
        let params = crate::program::Params {
            kind: "MeshStandardMaterial".into(),
            shadows: true,
            lights: crate::program::Lights { spot: 1, spot_shadows: 1, directional: 1, directional_shadows: 1, ..Default::default() },
            ..Default::default()
        };
        let source = &crate::program::LIBRARY.library["MeshStandardMaterial"];
        let (vertex, _) = crate::program::assemble(&params, source).unwrap();
        for matrix in ["spotLightMatrix", "directionalShadowMatrix"] {
            assert!(vertex.contains(&format!("{matrix}[ 0 ] * shadowWorldPosition")), "three.js has changed: {matrix}");
        }
        let after = shadow_sums(&vertex).unwrap();
        assert!(!after.contains("] * shadowWorldPosition;"));
        assert_eq!(after.matches("[ 3 ] * shadowWorldPosition.w").count(), 2);
        assert!(after.contains("gl_Position = projectionMatrix * mvPosition;"));
    }

    #[test]
    fn sources_become_bindable_wgsl() {
        let p = translate(VERTEX, FRAGMENT).unwrap();
        let names: Vec<_> = p.textures.iter().map(|t| (t.name.as_str(), t.binding)).collect();
        assert_eq!(names, [("map", 1), ("many_0", 3), ("many_1", 5)]);
        // 값 세 개짜리 배열은 벡터 하나에 들어가고 구조체 배열은 16바이트 배수로 벌어진다.
        let influence = &p.blocks[Group::Object as usize].slots["morphTargetInfluences"];
        assert_eq!((influence.rows, influence.array.0), (4, 1));
        let slots = &p.blocks[Group::Material as usize].slots;
        assert_eq!(slots["shadows[1].bias"].offset % 16, 0);
        assert!(p.vertex.contains("@vertex") && p.fragment.contains("@fragment"));
        assert!(p.blocks[Group::Frame as usize].slots.contains_key("web_depth"));
    }

    /// 재질의 그림을 저절로 고른 밉에서 읽는 곳만 달라진다.
    #[test]
    fn only_the_pictures_of_a_material_are_sharpened() {
        let source = "
            #define varying in
            layout(location = 0) out highp vec4 pc_fragColor;
            uniform sampler2D map; uniform sampler2D landUse; uniform sampler2D dfgLUT; uniform samplerCube envMap; uniform float amount;
            varying vec2 at[ 2 ];
            vec4 twice( sampler2D source, vec2 p ){ return texture( source, p ) + texture( source, texture( landUse, p ).xy ); }
            void main(){
                pc_fragColor = amount * twice( map, at[ 0 ] ) + textureGrad( map, at[ 1 ], vec2( .1 ), vec2( .2 ) );
                pc_fragColor += textureLod( map, at[ 0 ], 5. ) + texture( map, floor( at[ 1 ] ) );
                pc_fragColor += texture( dfgLUT, at[ 0 ] ) + textureLod( envMap, vec3( at[ 0 ], 1. ), 2. );
            }";
        let (plain, sharp) = (translate(VERTEX, source).unwrap(), sharpened(VERTEX, source).unwrap());
        let count = |p: &Program| ["textureSample(", "textureSampleBias(", "textureSampleGrad(", "textureSampleLevel("].map(|call| p.fragment.matches(call).count());
        assert_eq!((count(&plain), count(&sharp)), ([5, 0, 1, 2], [3, 2, 1, 2]), "{}", sharp.fragment);
        assert!(!plain.fragment.contains(SHARP) && !plain.fragment.contains("exp2"));
        assert_eq!(sharp.fragment.matches("exp2(").count(), 2);
        assert_eq!(plain.vertex, sharp.vertex);
        assert_eq!(format!("{:?}", plain.textures), format!("{:?}", sharp.textures));
        // 새 값은 맨 끝에 놓여 다른 값의 자리를 밀지 않는다.
        for (old, new) in plain.blocks.iter().zip(&sharp.blocks) {
            assert!(old.slots.iter().all(|(name, slot)| new.slots[name].offset == slot.offset));
        }
        assert!(sharp.blocks[Group::Frame as usize].slots.contains_key(SHARP));
    }

    #[test]
    fn derivatives_stay_inside_one_triangle() {
        let plain = translate(VERTEX, FRAGMENT).unwrap();
        assert!(!plain.fragment.contains("barycentric"));
        let source = FRAGMENT.replace("gl_FragColor = ", "gl_FragColor = fwidth( at[ 0 ].x ) * ");
        let p = translate(VERTEX, &source).unwrap();
        assert!(p.fragment.contains("@builtin(barycentric) web_corner"), "{}", p.fragment);
    }

    #[test]
    fn errors_name_the_stage() {
        let e = translate(VERTEX, "void main(){ missing(); }").unwrap_err();
        assert!(e.starts_with("조각 셰이더"), "{e}");
    }
}
