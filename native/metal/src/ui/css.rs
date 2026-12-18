//! Style sheets: rules, selectors and the conditions of the cascade.
use super::dom::{Dom, Id, Kind};
use std::{collections::HashMap, rc::Rc};

#[derive(Clone, Debug)]
pub struct Declaration {
    pub name: Rc<str>,
    pub value: Rc<str>,
    pub important: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Join {
    Descendant,
    Child,
    Next,
    Later,
}
#[derive(Clone, Debug)]
pub struct Selector {
    /// From the subject outwards: the join leads to the following compound.
    parts: Vec<(Vec<Simple>, Join)>,
    pub specificity: u32,
    pub pseudo: Pseudo,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pseudo {
    None,
    Before,
    After,
    Backdrop,
}
#[derive(Clone, Debug)]
enum Simple {
    Any,
    Tag(Rc<str>),
    Id(Rc<str>),
    Class(Rc<str>),
    Attr(Rc<str>, Option<(char, Rc<str>)>),
    Is(Rc<Vec<Selector>>),
    Not(Rc<Vec<Selector>>),
    /// The leading join places each selector relative to the subject.
    Has(Rc<Vec<(Join, Selector)>>),
    Nth(i32, i32, bool),
    LastChild,
    Empty,
    Root,
    Lang(Rc<str>),
    Hover,
    Active,
    Focus,
    FocusVisible,
    Disabled,
    Enabled,
    Checked,
    Never,
}

/// Conditions around a rule, outermost first.
#[derive(Clone, Debug)]
enum Condition {
    Media(Rc<str>),
    Container(Rc<str>),
}
#[derive(Debug)]
struct Rule {
    selector: Selector,
    declarations: Rc<Vec<Declaration>>,
    conditions: Rc<[Condition]>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    pub width: f32,
    pub height: f32,
    /// A touch screen is the primary pointer.
    pub coarse: bool,
    pub insets: [f32; 4],
}

#[derive(Default)]
pub struct Sheet {
    rules: Vec<Rule>,
    /// Rules by the most selective part of their subject.
    buckets: HashMap<Rc<str>, Vec<u32>>,
    general: Vec<u32>,
    /// A rule depends on whether an element is empty.
    pub watches_empty: bool,
}

/// Split at a separator outside brackets and strings.
pub fn split(text: &str, separator: char) -> Vec<&str> {
    let (mut depth, mut quote, mut start) = (0, None, 0);
    let mut out = Vec::new();
    for (i, c) in text.char_indices() {
        match (quote, c) {
            (Some(q), _) => {
                if c == q {
                    quote = None;
                }
            }
            (_, '"' | '\'') => quote = Some(c),
            (_, '(' | '[' | '{') => depth += 1,
            (_, ')' | ']' | '}') => depth -= 1,
            _ if c == separator && depth == 0 => {
                out.push(&text[start..i]);
                start = i + c.len_utf8();
            }
            _ => (),
        }
    }
    out.push(&text[start..]);
    out
}
/// Words separated by white space outside brackets.
pub fn words(text: &str) -> Vec<&str> {
    let (mut depth, mut quote, mut start) = (0, None, None);
    let mut out = Vec::new();
    for (i, c) in text.char_indices() {
        if c.is_whitespace() && depth == 0 && quote.is_none() {
            if let Some(s) = start.take() {
                out.push(&text[s..i]);
            }
            continue;
        }
        start.get_or_insert(i);
        match (quote, c) {
            (Some(q), _) => {
                if c == q {
                    quote = None;
                }
            }
            (_, '"' | '\'') => quote = Some(c),
            (_, '(') => depth += 1,
            (_, ')') => depth -= 1,
            _ => (),
        }
    }
    if let Some(s) = start {
        out.push(&text[s..]);
    }
    out
}

fn strip_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("/*") {
        out.push_str(&rest[..at]);
        rest = rest[at + 2..].split_once("*/").map_or("", |t| t.1);
    }
    out + rest
}

pub fn declarations(body: &str) -> Vec<Declaration> {
    split(body, ';')
        .into_iter()
        .filter_map(|d| {
            let (name, value) = d.split_once(':')?;
            let mut value = value.trim();
            let mut important = false;
            if let Some(v) = value.strip_suffix("important") {
                value = v.trim_end().strip_suffix('!')?.trim_end();
                important = true;
            }
            Some(Declaration {
                name: name.trim().into(),
                value: value.into(),
                important,
            })
        })
        .collect()
}

impl Sheet {
    pub fn add(&mut self, text: &str) {
        let text = strip_comments(text);
        self.block(&text, &Rc::from([]), None);
    }

    fn block(&mut self, mut text: &str, conditions: &Rc<[Condition]>, parent: Option<&Rc<Vec<Selector>>>) {
        loop {
            text = text.trim_start_matches(|c: char| c.is_whitespace() || c == ';');
            let Some(brace) = text.find('{') else { return };
            // Statements without a block, such as @import.
            if let Some(semi) = text[..brace].find(';') {
                text = &text[semi + 1..];
                continue;
            }
            let prelude = text[..brace].trim();
            let mut depth = 0;
            let end = text[brace..]
                .char_indices()
                .find(|(_, c)| {
                    depth += match c {
                        '{' => 1,
                        '}' => -1,
                        _ => 0,
                    };
                    depth == 0
                })
                .map_or(text.len(), |(i, _)| brace + i);
            let body = &text[brace + 1..end];
            text = text.get(end + 1..).unwrap_or("");
            let nested = |c: Condition| conditions.iter().cloned().chain([c]).collect::<Rc<[_]>>();
            if let Some(query) = prelude.strip_prefix("@media") {
                self.block(body, &nested(Condition::Media(query.trim().into())), parent);
            } else if let Some(query) = prelude.strip_prefix("@container") {
                self.block(body, &nested(Condition::Container(query.trim().into())), parent);
            } else if !prelude.starts_with('@') {
                self.rule(prelude, body, conditions, parent);
            }
        }
    }
    fn rule(&mut self, prelude: &str, body: &str, conditions: &Rc<[Condition]>, parent: Option<&Rc<Vec<Selector>>>) {
        // Separate the own declarations from nested rules.
        let mut own = String::new();
        let mut inner = String::new();
        for part in split(body, ';') {
            match part.find('{') {
                None => {
                    own.push_str(part);
                    own.push(';');
                }
                Some(_) => {
                    inner.push_str(part);
                    inner.push(';');
                }
            }
        }
        let list: Vec<Selector> = split(prelude, ',')
            .into_iter()
            .filter_map(|s| Selector::parse(s, parent))
            .collect();
        let own = Rc::new(declarations(&own));
        if !own.is_empty() {
            for selector in &list {
                self.watches_empty |= selector.mentions_empty();
                let index = self.rules.len() as u32;
                match selector.key() {
                    Some(k) => self.buckets.entry(k).or_default().push(index),
                    None => self.general.push(index),
                }
                self.rules.push(Rule {
                    selector: selector.clone(),
                    declarations: own.clone(),
                    conditions: conditions.clone(),
                });
            }
        }
        if !inner.is_empty() {
            self.block(&inner, conditions, Some(&Rc::new(list)));
        }
    }

    /// Matching declarations in cascade order, normal before important.
    pub fn matching(&self, dom: &Dom, id: Id, pseudo: Pseudo, view: &Viewport, container: Option<f32>) -> Vec<Rc<Vec<Declaration>>> {
        let mut found: Vec<(u32, u32)> = Vec::new();
        let mut test = |list: &[u32]| {
            for &i in list {
                let rule = &self.rules[i as usize];
                if rule.selector.pseudo == pseudo
                    && rule.conditions.iter().all(|c| match c {
                        Condition::Media(q) => media(q, view),
                        Condition::Container(q) => container.is_some_and(|w| container_query(q, w)),
                    })
                    && rule.selector.matches(dom, id)
                {
                    found.push((rule.selector.specificity, i));
                }
            }
        };
        let e = dom.as_element(id).unwrap();
        test(&self.general);
        let mut bucket = |key: String| {
            if let Some(list) = self.buckets.get(key.as_str()) {
                test(list);
            }
        };
        bucket(e.tag.to_string());
        if let Some(v) = e.attr("id") {
            bucket(format!("#{v}"));
        }
        for c in e.classes() {
            bucket(format!(".{c}"));
        }
        found.sort_unstable();
        found.dedup();
        found
            .into_iter()
            .map(|(_, i)| self.rules[i as usize].declarations.clone())
            .collect()
    }
}

impl Selector {
    pub fn parse(text: &str, parent: Option<&Rc<Vec<Selector>>>) -> Option<Self> {
        let mut text = text.trim().to_owned();
        if parent.is_some() && !text.contains('&') {
            text.insert_str(0, "& ");
        }
        let mut parts: Vec<(Vec<Simple>, Join)> = Vec::new();
        let (mut ids, mut classes, mut tags) = (0, 0, 0);
        let mut pseudo = Pseudo::None;
        let mut rest = text.as_str();
        let mut compound: Vec<Simple> = Vec::new();
        let mut weigh = |s: &[Selector]| {
            let m = s.iter().map(|s| s.specificity).max().unwrap_or(0);
            ids += m >> 16;
            classes += m >> 8 & 255;
            tags += m & 255;
        };
        let mut extra = (0, 0, 0);
        while let Some(c) = rest.chars().next() {
            let name = |s: &str| {
                let end = s
                    .find(|c: char| !(c.is_alphanumeric() || matches!(c, '-' | '_')))
                    .unwrap_or(s.len());
                (Rc::<str>::from(&s[..end]), end)
            };
            match c {
                '#' => {
                    let (n, end) = name(&rest[1..]);
                    compound.push(Simple::Id(n));
                    extra.0 += 1;
                    rest = &rest[end + 1..];
                }
                '.' => {
                    let (n, end) = name(&rest[1..]);
                    compound.push(Simple::Class(n));
                    extra.1 += 1;
                    rest = &rest[end + 1..];
                }
                '*' => {
                    compound.push(Simple::Any);
                    rest = &rest[1..];
                }
                '&' => {
                    let p = parent?;
                    weigh(p);
                    compound.push(Simple::Is(p.clone()));
                    rest = &rest[1..];
                }
                '[' => {
                    let (body, tail) = rest[1..].split_once(']')?;
                    let simple = match body.find('=') {
                        None => Simple::Attr(body.trim().into(), None),
                        Some(i) => {
                            let (op, at) = match body.as_bytes()[i - 1] {
                                b'~' | b'^' | b'$' | b'*' | b'|' => (body.as_bytes()[i - 1] as char, i - 1),
                                _ => ('=', i),
                            };
                            let value = body[i + 1..].trim().trim_matches(['"', '\'']);
                            Simple::Attr(body[..at].trim().into(), Some((op, value.into())))
                        }
                    };
                    compound.push(simple);
                    extra.1 += 1;
                    rest = tail;
                }
                ':' => {
                    let double = rest[1..].starts_with(':');
                    let body = &rest[1 + usize::from(double)..];
                    let (n, mut end) = name(body);
                    let mut argument = "";
                    if body[end..].starts_with('(') {
                        let mut depth = 0;
                        let close = body[end..].char_indices().find(|(_, c)| {
                            depth += match c {
                                '(' => 1,
                                ')' => -1,
                                _ => 0,
                            };
                            depth == 0
                        })?;
                        argument = &body[end + 1..end + close.0];
                        end += close.0 + 1;
                    }
                    rest = &body[end..];
                    let list = || {
                        Rc::new(
                            split(argument, ',')
                                .into_iter()
                                .filter_map(|s| Selector::parse(s, None))
                                .collect::<Vec<_>>(),
                        )
                    };
                    let mut class = true;
                    compound.push(match &*n {
                        "before" | "after" | "backdrop" => {
                            pseudo = match &*n {
                                "before" => Pseudo::Before,
                                "after" => Pseudo::After,
                                _ => Pseudo::Backdrop,
                            };
                            extra.2 += 1;
                            continue;
                        }
                        "is" | "not" => {
                            let l = list();
                            weigh(&l);
                            class = false;
                            if &*n == "is" { Simple::Is(l) } else { Simple::Not(l) }
                        }
                        "where" => {
                            class = false;
                            Simple::Is(list())
                        }
                        "has" => {
                            class = false;
                            let l: Vec<(Join, Selector)> = split(argument, ',')
                                .into_iter()
                                .filter_map(|s| {
                                    let s = s.trim();
                                    let (join, s) = match s.as_bytes().first()? {
                                        b'>' => (Join::Child, &s[1..]),
                                        b'+' => (Join::Next, &s[1..]),
                                        b'~' => (Join::Later, &s[1..]),
                                        _ => (Join::Descendant, s),
                                    };
                                    Some((join, Selector::parse(s, None)?))
                                })
                                .collect();
                            let inner: Vec<Selector> = l.iter().map(|s| s.1.clone()).collect();
                            weigh(&inner);
                            Simple::Has(Rc::new(l))
                        }
                        "first-child" => Simple::Nth(0, 1, false),
                        "last-child" => Simple::LastChild,
                        "nth-child" | "nth-of-type" => {
                            let (a, b) = nth(argument)?;
                            Simple::Nth(a, b, &*n == "nth-of-type")
                        }
                        "empty" => Simple::Empty,
                        "root" => Simple::Root,
                        "lang" => Simple::Lang(argument.trim().into()),
                        "hover" => Simple::Hover,
                        "active" => Simple::Active,
                        "focus" => Simple::Focus,
                        "focus-visible" => Simple::FocusVisible,
                        "disabled" => Simple::Disabled,
                        "enabled" => Simple::Enabled,
                        "checked" => Simple::Checked,
                        _ => Simple::Never,
                    });
                    extra.1 += u32::from(class);
                }
                _ if c.is_whitespace() || matches!(c, '>' | '+' | '~') => {
                    let end = rest
                        .find(|c: char| !(c.is_whitespace() || matches!(c, '>' | '+' | '~')))
                        .unwrap_or(rest.len());
                    let join = match rest[..end].trim() {
                        ">" => Join::Child,
                        "+" => Join::Next,
                        "~" => Join::Later,
                        _ => Join::Descendant,
                    };
                    rest = &rest[end..];
                    parts.push((std::mem::take(&mut compound), join));
                }
                _ => {
                    let (n, end) = name(rest);
                    if end == 0 {
                        return None;
                    }
                    compound.push(Simple::Tag(n));
                    extra.2 += 1;
                    rest = &rest[end..];
                }
            }
        }
        parts.push((compound, Join::Descendant));
        // Keep each join with the compound on its right.
        let joins: Vec<Join> = parts.iter().map(|p| p.1).collect();
        for i in 1..parts.len() {
            parts[i].1 = joins[i - 1];
        }
        parts.reverse();
        let pack = (ids + extra.0) << 16 | (classes + extra.1).min(255) << 8 | (tags + extra.2).min(255);
        Some(Self {
            parts,
            specificity: pack,
            pseudo,
        })
    }

    fn key(&self) -> Option<Rc<str>> {
        let mut best = None;
        for s in &self.parts[0].0 {
            match s {
                Simple::Id(n) => return Some(format!("#{n}").into()),
                Simple::Class(n) => best = Some(format!(".{n}").into()),
                Simple::Tag(n) if best.is_none() => best = Some(n.clone()),
                _ => (),
            }
        }
        best
    }
    fn mentions_empty(&self) -> bool {
        self.parts.iter().flat_map(|p| &p.0).any(|s| match s {
            Simple::Empty => true,
            Simple::Is(l) | Simple::Not(l) => l.iter().any(Self::mentions_empty),
            Simple::Has(l) => l.iter().any(|s| s.1.mentions_empty()),
            _ => false,
        })
    }

    pub fn matches(&self, dom: &Dom, id: Id) -> bool {
        self.from(dom, id, 0)
    }
    fn from(&self, dom: &Dom, id: Id, at: usize) -> bool {
        let (compound, join) = &self.parts[at];
        if !compound.iter().all(|s| s.matches(dom, id)) {
            return false;
        }
        if at + 1 == self.parts.len() {
            return true;
        }
        match join {
            Join::Child => dom.parent(id).is_some_and(|p| self.from(dom, p, at + 1)),
            Join::Descendant => {
                let mut up = dom.parent(id);
                while let Some(p) = up {
                    if self.from(dom, p, at + 1) {
                        return true;
                    }
                    up = dom.parent(p);
                }
                false
            }
            Join::Next => previous(dom, id).last().is_some_and(|&s| self.from(dom, s, at + 1)),
            Join::Later => previous(dom, id).iter().any(|&s| self.from(dom, s, at + 1)),
        }
    }
    /// First or all descendants which match, in document order.
    pub fn search(&self, dom: &Dom, root: Id, all: bool, out: &mut Vec<Id>) {
        for c in dom.elements(root) {
            if self.matches(dom, c) && !out.contains(&c) {
                out.push(c);
                if !all {
                    return;
                }
            }
            self.search(dom, c, all, out);
            if !all && !out.is_empty() {
                return;
            }
        }
    }
}

fn previous(dom: &Dom, id: Id) -> Vec<Id> {
    dom.parent(id)
        .map(|p| dom.elements(p).take_while(|&c| c != id).collect())
        .unwrap_or_default()
}
fn nth(s: &str) -> Option<(i32, i32)> {
    let s = s.replace(' ', "");
    match s.as_str() {
        "even" => return Some((2, 0)),
        "odd" => return Some((2, 1)),
        _ => (),
    }
    match s.split_once('n') {
        None => Some((0, s.parse().ok()?)),
        Some((a, b)) => {
            let a = match a {
                "" | "+" => 1,
                "-" => -1,
                _ => a.parse().ok()?,
            };
            let b = if b.is_empty() { 0 } else { b.parse().ok()? };
            Some((a, b))
        }
    }
}

impl Simple {
    fn matches(&self, dom: &Dom, id: Id) -> bool {
        let Some(e) = dom.as_element(id) else {
            return false;
        };
        let formlike = || matches!(&*e.tag, "button" | "input" | "select" | "fieldset" | "option");
        match self {
            Self::Any => true,
            Self::Never => false,
            Self::Tag(t) => *t == e.tag,
            Self::Id(v) => e.attr("id") == Some(v),
            Self::Class(c) => e.classes().any(|x| x == &**c),
            Self::Attr(name, test) => match (e.attr(name), test) {
                (None, _) => false,
                (Some(_), None) => true,
                (Some(v), Some((op, x))) => match op {
                    '=' => v == &**x,
                    '~' => v.split_ascii_whitespace().any(|w| w == &**x),
                    '^' => v.starts_with(&**x),
                    '$' => v.ends_with(&**x),
                    '*' => v.contains(&**x),
                    _ => v == &**x || v.starts_with(&format!("{x}-")),
                },
            },
            Self::Is(l) => l.iter().any(|s| s.matches(dom, id)),
            Self::Not(l) => !l.iter().any(|s| s.matches(dom, id)),
            Self::Has(l) => l.iter().any(|(join, s)| match join {
                Join::Descendant => {
                    // The inner selector may only look below the subject.
                    let mut found = Vec::new();
                    s.search(dom, id, false, &mut found);
                    !found.is_empty()
                }
                Join::Child => dom.elements(id).any(|c| s.matches(dom, c)),
                Join::Next | Join::Later => {
                    let after: Vec<Id> = dom
                        .parent(id)
                        .map(|p| dom.elements(p).skip_while(|&c| c != id).skip(1).collect())
                        .unwrap_or_default();
                    if *join == Join::Next {
                        after.first().is_some_and(|&c| s.matches(dom, c))
                    } else {
                        after.iter().any(|&c| s.matches(dom, c))
                    }
                }
            }),
            Self::Nth(a, b, typed) => {
                let n = 1 + previous(dom, id)
                    .iter()
                    .filter(|&&s| !typed || dom.tag(s) == &*e.tag)
                    .count() as i32;
                if *a == 0 {
                    n == *b
                } else {
                    (n - b) % a == 0 && (n - b) / a >= 0
                }
            }
            Self::LastChild => dom
                .parent(id)
                .is_some_and(|p| dom.elements(p).last() == Some(id)),
            Self::Empty => dom.children(id).iter().all(|&c| match &dom.node(c).kind {
                Kind::Text(t) => t.is_empty(),
                Kind::Element(_) => false,
            }),
            Self::Root => id == dom.root,
            Self::Lang(l) => {
                let mut at = Some(id);
                while let Some(x) = at {
                    if let Some(v) = dom.attr(x, "lang") {
                        return v == &**l || v.starts_with(&format!("{l}-"));
                    }
                    at = dom.parent(x);
                }
                false
            }
            Self::Hover => dom.hover.is_some_and(|h| dom.contains(id, h)),
            Self::Active => dom.active.is_some_and(|h| dom.contains(id, h)),
            Self::Focus | Self::FocusVisible => {
                dom.focus == Some(id)
                    && (matches!(self, Self::Focus) || dom.attr(id, "data-focus-ring").is_some() || matches!(&*e.tag, "input"))
            }
            Self::Disabled => formlike() && e.attr("disabled").is_some(),
            Self::Enabled => formlike() && e.attr("disabled").is_none(),
            Self::Checked => e.checked.unwrap_or(e.attr("checked").is_some()),
        }
    }
}

/// A media query list. Unknown features are false.
pub fn media(query: &str, v: &Viewport) -> bool {
    split(query, ',').iter().any(|q| {
        let q = q.trim();
        let (q, negate) = match q.strip_prefix("not ") {
            Some(q) => (q, true),
            None => (q, false),
        };
        negate != q.split(" and ").all(|term| {
            let term = term.trim();
            let Some(body) = term.strip_prefix('(') else {
                return matches!(term, "screen" | "all" | "only screen");
            };
            let body = body.trim_end_matches(')');
            let (name, value) = body.split_once(':').unwrap_or((body, ""));
            feature(name.trim(), value.trim(), v)
        })
    })
}
fn pixels(value: &str) -> f32 {
    value
        .trim()
        .trim_end_matches("px")
        .parse()
        .unwrap_or(f32::NAN)
}
fn feature(name: &str, value: &str, v: &Viewport) -> bool {
    match name {
        "max-width" => v.width <= pixels(value),
        "min-width" => v.width >= pixels(value),
        "max-height" => v.height <= pixels(value),
        "min-height" => v.height >= pixels(value),
        "orientation" => (value == "landscape") == (v.width > v.height),
        "pointer" | "any-pointer" => (value == "coarse") == v.coarse,
        "hover" | "any-hover" => (value == "hover") != v.coarse,
        "display-mode" => value == "standalone",
        "prefers-color-scheme" => value == "dark",
        _ => false,
    }
}
fn container_query(query: &str, width: f32) -> bool {
    query.split(" and ").all(|term| {
        let body = term.trim().trim_start_matches('(').trim_end_matches(')');
        let (name, value) = body.split_once(':').unwrap_or((body, ""));
        match name.trim() {
            "max-width" => width <= pixels(value),
            "min-width" => width >= pixels(value),
            _ => false,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEW: Viewport = Viewport {
        width: 844.,
        height: 390.,
        coarse: true,
        insets: [0.; 4],
    };

    fn page(html: &str) -> Dom {
        let mut dom = Dom::default();
        dom.parse_into(dom.body, None, html);
        dom
    }
    fn find(dom: &Dom, s: &str) -> Vec<String> {
        let mut out = Vec::new();
        Selector::parse(s, None)
            .unwrap()
            .search(dom, dom.root, true, &mut out);
        out.iter()
            .map(|&i| dom.attr(i, "id").unwrap_or("?").to_owned())
            .collect()
    }

    #[test]
    fn selectors_of_the_web_sheets() {
        let dom = page(
            r#"<div id=game class="touch-cab a" data-mode=drive lang=ko><p id=p1></p><p id=p2 hidden>x</p>
            <b id=b1></b><button id=x disabled data-act=door aria-pressed=true><i id=i>y</i></button><input id=c type=checkbox checked role=switch></div>"#,
        );
        for (s, expected) in [
            ("#game>p", "p1 p2"),
            ("#game p+b", "b1"),
            ("p~button", "x"),
            (":not(p):nth-child(3)", "b1"),
            ("#game:not(.touch-cab) p", ""),
            ("div:has(#p2[hidden]) i", "i"),
            ("div:has(>i)", ""),
            ("div:has(> b)", "game"),
            ("p:has(+p)", "p1"),
            ("p:empty", "p1"),
            ("#game:lang(ko) :is(p,b):nth-of-type(1)", "p1 b1"),
            ("button:disabled[data-act=door]", "x"),
            ("input[role=switch]:checked", "c"),
            (":last-child:not(body)", "game i c"),
            ("p:first-child", "p1"),
        ] {
            assert_eq!(find(&dom, s).join(" "), expected, "{s}");
        }
        let weight = |s| Selector::parse(s, None).unwrap().specificity;
        assert_eq!(weight("#game:lang(ko) :is(.a,#b) .badge"), 0x20200);
        assert_eq!(weight("#heads-up:has(#x:not([hidden])) b"), 0x20101);
        assert_eq!(weight("a::before"), 2);
    }

    #[test]
    fn nested_and_conditional_rules() {
        let dom = page("<div id=a class=k><i id=i></i></div>");
        let mut sheet = Sheet::default();
        sheet.add(
            "/* note */@import 'x';i{a:1;b:2!important}@media(max-width:900px){i{a:2}@media(pointer:fine){i{a:3}}}\
             @media(orientation:portrait),(max-height:400px){.k{& i{a:4;& u{a:5}}}}@container (max-width:100px){i{a:9}}@font-face{src:x}",
        );
        let id = dom.children(dom.children(dom.body)[0])[0];
        let get = |width| {
            sheet
                .matching(&dom, id, Pseudo::None, &VIEW, width)
                .iter()
                .flat_map(|d| d.iter())
                .map(|d| format!("{}{}{}", d.name, d.value, if d.important { "!" } else { "" }))
                .collect::<Vec<_>>()
                .join(" ")
        };
        assert_eq!(get(None), "a1 b2! a2 a4");
        assert_eq!(get(Some(90.)), "a1 b2! a2 a9 a4");
    }
}
