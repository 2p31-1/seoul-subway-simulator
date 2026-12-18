//! The document tree behind the interface, with the HTML fragment parser.
use std::{cell::Cell, collections::HashMap, rc::Rc};

pub type Id = u32;

#[derive(Debug)]
pub enum Kind {
    Element(Element),
    Text(Rc<str>),
}
#[derive(Debug, Default)]
pub struct Element {
    pub tag: Rc<str>,
    pub attributes: Vec<(Rc<str>, Rc<str>)>,
    /// State which is not reflected by an attribute.
    pub value: Option<String>,
    pub checked: Option<bool>,
    pub scroll: (f32, f32),
    pub modal: bool,
}
impl Element {
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|a| &*a.0 == name)
            .map(|a| &*a.1)
    }
    pub fn classes(&self) -> impl Iterator<Item = &str> {
        self.attr("class").unwrap_or("").split_ascii_whitespace()
    }
}
#[derive(Debug)]
pub struct Node {
    pub parent: Option<Id>,
    pub children: Vec<Id>,
    pub kind: Kind,
}

/// What has to be redone before the next frame.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Change {
    None,
    Paint,
    /// Text only: styles are unaffected unless a rule uses :empty.
    Layout,
    Style,
}

pub struct Dom {
    nodes: Vec<Option<Node>>,
    pub body: Id,
    pub root: Id,
    pub change: Cell<Change>,
    /// Elements whose own inline style changed.
    pub restyle: Vec<Id>,
    pub focus: Option<Id>,
    pub hover: Option<Id>,
    pub active: Option<Id>,
    names: HashMap<Box<str>, Rc<str>>,
}

impl Default for Dom {
    fn default() -> Self {
        let mut dom = Self {
            nodes: Vec::new(),
            body: 0,
            root: 0,
            change: Cell::new(Change::Style),
            restyle: Vec::new(),
            focus: None,
            hover: None,
            active: None,
            names: HashMap::new(),
        };
        dom.root = dom.element("html");
        dom.body = dom.element("body");
        dom.insert(dom.root, dom.body, None);
        dom
    }
}

const VOID: [&str; 14] = [
    "br", "hr", "img", "input", "link", "meta", "wbr", "col", "area", "base", "embed", "source",
    "track", "param",
];

impl Dom {
    pub fn touch(&self, change: Change) {
        if change > self.change.get() {
            self.change.set(change);
        }
    }
    fn name(&mut self, s: &str) -> Rc<str> {
        if let Some(n) = self.names.get(s) {
            return n.clone();
        }
        let n: Rc<str> = s.into();
        self.names.insert(s.into(), n.clone());
        n
    }
    fn add(&mut self, kind: Kind) -> Id {
        self.nodes.push(Some(Node {
            parent: None,
            children: Vec::new(),
            kind,
        }));
        (self.nodes.len() - 1) as Id
    }
    pub fn element(&mut self, tag: &str) -> Id {
        let tag = self.name(&tag.to_ascii_lowercase());
        self.add(Kind::Element(Element {
            tag,
            ..Default::default()
        }))
    }
    pub fn text(&mut self, s: &str) -> Id {
        self.add(Kind::Text(s.into()))
    }
    pub fn len(&self) -> usize {
        self.nodes.len()
    }
    pub fn get(&self, id: Id) -> Option<&Node> {
        self.nodes.get(id as usize)?.as_ref()
    }
    pub fn node(&self, id: Id) -> &Node {
        self.get(id).expect("live node")
    }
    fn node_mut(&mut self, id: Id) -> Option<&mut Node> {
        self.nodes.get_mut(id as usize)?.as_mut()
    }
    pub fn as_element(&self, id: Id) -> Option<&Element> {
        match &self.get(id)?.kind {
            Kind::Element(e) => Some(e),
            Kind::Text(_) => None,
        }
    }
    pub fn element_mut(&mut self, id: Id) -> Option<&mut Element> {
        match &mut self.node_mut(id)?.kind {
            Kind::Element(e) => Some(e),
            Kind::Text(_) => None,
        }
    }
    pub fn tag(&self, id: Id) -> &str {
        self.as_element(id).map_or("", |e| &e.tag)
    }
    pub fn attr(&self, id: Id, name: &str) -> Option<&str> {
        self.as_element(id)?.attr(name)
    }
    pub fn parent(&self, id: Id) -> Option<Id> {
        self.get(id)?.parent
    }
    pub fn children(&self, id: Id) -> &[Id] {
        self.get(id).map_or(&[], |n| &n.children)
    }
    pub fn elements(&self, id: Id) -> impl Iterator<Item = Id> + '_ {
        self.children(id)
            .iter()
            .copied()
            .filter(|&c| self.as_element(c).is_some())
    }
    pub fn attached(&self, mut id: Id) -> bool {
        while let Some(p) = self.parent(id) {
            id = p;
        }
        id == self.root
    }
    pub fn contains(&self, outer: Id, mut id: Id) -> bool {
        loop {
            if id == outer {
                return true;
            }
            match self.parent(id) {
                Some(p) => id = p,
                None => return false,
            }
        }
    }

    pub fn set_attr(&mut self, id: Id, name: &str, value: &str) {
        if self.attr(id, name) == Some(value) {
            return;
        }
        let key = self.name(name);
        let Some(e) = self.element_mut(id) else {
            return;
        };
        match e.attributes.iter_mut().find(|a| a.0 == key) {
            Some(a) => a.1 = value.into(),
            None => e.attributes.push((key, value.into())),
        }
        match name {
            "title" | "aria-label" | "aria-keyshortcuts" => (),
            "style" => {
                if !self.restyle.contains(&id) {
                    self.restyle.push(id);
                }
            }
            _ => self.touch(Change::Style),
        }
    }
    pub fn remove_attr(&mut self, id: Id, name: &str) {
        if self.attr(id, name).is_none() {
            return;
        }
        if let Some(e) = self.element_mut(id) {
            e.attributes.retain(|a| &*a.0 != name);
        }
        self.touch(Change::Style);
    }
    pub fn set_text(&mut self, id: Id, s: &str) {
        if let Some(Node {
            kind: Kind::Text(t),
            ..
        }) = self.node_mut(id)
            && &**t != s
        {
            *t = s.into();
            self.touch(Change::Layout);
        }
    }
    /// Replace the content by one text node. Returns the released nodes.
    pub fn set_content(&mut self, id: Id, s: &str) -> Vec<Id> {
        if let [only] = self.children(id)
            && let only = *only
            && matches!(self.node(only).kind, Kind::Text(_))
            && !s.is_empty()
        {
            self.set_text(only, s);
            return Vec::new();
        }
        if self.children(id).is_empty() && s.is_empty() {
            return Vec::new();
        }
        let freed = self.clear(id);
        if !s.is_empty() {
            let t = self.text(s);
            self.insert(id, t, None);
        }
        self.touch(Change::Style);
        freed
    }
    pub fn content(&self, id: Id) -> String {
        let mut out = String::new();
        self.collect(id, &mut out);
        out
    }
    fn collect(&self, id: Id, out: &mut String) {
        match self.get(id).map(|n| &n.kind) {
            Some(Kind::Text(t)) => out.push_str(t),
            Some(_) => {
                for &c in self.children(id) {
                    self.collect(c, out);
                }
            }
            None => (),
        }
    }

    pub fn detach(&mut self, id: Id) {
        if let Some(p) = self.parent(id) {
            if let Some(p) = self.node_mut(p) {
                p.children.retain(|&c| c != id);
            }
            if let Some(n) = self.node_mut(id) {
                n.parent = None;
            }
            self.touch(Change::Style);
        }
    }
    pub fn insert(&mut self, parent: Id, child: Id, before: Option<Id>) {
        if self.get(parent).is_none() || self.get(child).is_none() || self.contains(child, parent) {
            return;
        }
        self.detach(child);
        let p = self.node_mut(parent).unwrap();
        let at = before
            .and_then(|b| p.children.iter().position(|&c| c == b))
            .unwrap_or(p.children.len());
        p.children.insert(at, child);
        self.node_mut(child).unwrap().parent = Some(parent);
        self.touch(Change::Style);
    }
    /// Release the descendants of a node, not the node itself.
    pub fn clear(&mut self, id: Id) -> Vec<Id> {
        let mut freed = Vec::new();
        let children = self
            .node_mut(id)
            .map(|n| std::mem::take(&mut n.children))
            .unwrap_or_default();
        for c in children {
            self.free(c, &mut freed);
        }
        if !freed.is_empty() {
            self.touch(Change::Style);
        }
        freed
    }
    fn free(&mut self, id: Id, out: &mut Vec<Id>) {
        for c in std::mem::take(&mut self.node_mut(id).unwrap().children) {
            self.free(c, out);
        }
        for state in [&mut self.focus, &mut self.hover, &mut self.active] {
            if *state == Some(id) {
                *state = None;
            }
        }
        self.nodes[id as usize] = None;
        out.push(id);
    }

    /// Parse a fragment and append it to a node, before one of its children.
    pub fn parse_into(&mut self, parent: Id, before: Option<Id>, html: &str) {
        let mut open = vec![parent];
        let mut rest = html;
        while !rest.is_empty() {
            let here = *open.last().unwrap();
            let anchor = if here == parent { before } else { None };
            if let Some(tail) = rest.strip_prefix("<!--") {
                rest = tail.split_once("-->").map_or("", |t| t.1);
            } else if let Some(tail) = rest.strip_prefix("</") {
                let (name, tail) = tail.split_once('>').unwrap_or((tail, ""));
                let name = name.trim().to_ascii_lowercase();
                if let Some(at) = open.iter().skip(1).rposition(|&e| self.tag(e) == name) {
                    open.truncate(at + 1);
                }
                rest = tail;
            } else if rest.starts_with('<')
                && rest[1..].starts_with(|c: char| c.is_ascii_alphabetic())
            {
                let end = rest[1..]
                    .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
                    .map_or(rest.len(), |i| i + 1);
                let name = rest[1..end].to_ascii_lowercase();
                // A new option or list item closes the open one.
                if matches!(name.as_str(), "option" | "li" | "dt" | "dd")
                    && open.len() > 1
                    && self.tag(here) == name
                {
                    open.pop();
                }
                let here = *open.last().unwrap();
                let id = self.element(&name);
                let closed;
                (rest, closed) = self.attributes(id, &rest[end..]);
                let anchor = if here == parent { before } else { None };
                self.insert(here, id, anchor);
                if !closed && !VOID.contains(&name.as_str()) {
                    open.push(id);
                }
            } else {
                let skip = rest.chars().next().unwrap().len_utf8();
                let end = rest[skip..].find('<').map_or(rest.len(), |i| i + skip);
                let text = decode(&rest[..end]);
                let id = self.text(&text);
                self.insert(here, id, anchor);
                rest = &rest[end..];
            }
        }
    }
    fn attributes<'a>(&mut self, id: Id, mut rest: &'a str) -> (&'a str, bool) {
        loop {
            rest = rest.trim_start();
            if let Some(tail) = rest.strip_prefix("/>") {
                return (tail, true);
            }
            if let Some(tail) = rest.strip_prefix('>') {
                return (tail, false);
            }
            if let Some(tail) = rest.strip_prefix('/') {
                rest = tail;
                continue;
            }
            let end = rest
                .find(|c: char| c.is_whitespace() || matches!(c, '=' | '>' | '/'))
                .unwrap_or(rest.len());
            if end == 0 {
                return ("", false);
            }
            let name = &rest[..end];
            rest = rest[end..].trim_start();
            let mut value = "";
            if let Some(tail) = rest.strip_prefix('=') {
                let tail = tail.trim_start();
                if let Some(q) = tail.chars().next().filter(|c| matches!(c, '"' | '\'')) {
                    let (v, t) = tail[1..].split_once(q).unwrap_or((&tail[1..], ""));
                    value = v;
                    rest = t;
                } else {
                    let end = tail
                        .find(|c: char| c.is_whitespace() || c == '>')
                        .unwrap_or(tail.len());
                    value = &tail[..end];
                    rest = &tail[end..];
                }
            }
            let key = if self.tag(id) == "svg" || name.contains(char::is_uppercase) {
                self.name(name)
            } else {
                self.name(&name.to_ascii_lowercase())
            };
            let value: Rc<str> = decode(value).as_str().into();
            if let Some(e) = self.element_mut(id)
                && e.attr(&key).is_none()
            {
                e.attributes.push((key, value));
            }
        }
    }
    pub fn html(&self, id: Id) -> String {
        let mut out = String::new();
        for &c in self.children(id) {
            self.write(c, &mut out);
        }
        out
    }
    fn write(&self, id: Id, out: &mut String) {
        match &self.node(id).kind {
            Kind::Text(t) => out.push_str(&encode(t)),
            Kind::Element(e) => {
                out.push('<');
                out.push_str(&e.tag);
                for (k, v) in &e.attributes {
                    out.push_str(&format!(" {k}=\"{}\"", encode(v)));
                }
                out.push('>');
                if !VOID.contains(&&*e.tag) {
                    for &c in self.children(id) {
                        self.write(c, out);
                    }
                    out.push_str(&format!("</{}>", e.tag));
                }
            }
        }
    }
}

fn encode(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
fn decode(s: &str) -> String {
    let Some(first) = s.find('&') else {
        return s.to_owned();
    };
    let mut out = s[..first].to_owned();
    let mut rest = &s[first..];
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let Some(end) = rest.bytes().take(12).position(|b| b == b';') else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let name = &rest[1..end];
        let c = match name {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some('\u{a0}'),
            _ => name.strip_prefix('#').and_then(|n| {
                char::from_u32(match n.strip_prefix(['x', 'X']) {
                    Some(h) => u32::from_str_radix(h, 16).ok()?,
                    None => n.parse().ok()?,
                })
            }),
        };
        match c {
            Some(c) => {
                out.push(c);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out + rest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fragments_round_trip_through_the_tree() {
        let mut dom = Dom::default();
        let body = dom.body;
        let html = r#"<button class="ib" data-act="a&amp;b" disabled><svg viewBox="0 0 24 24"><path d="M1 2"></path></svg>문 <b>열기</b></button><select><option value="1">가</option><option value="2">나</option></select>"#;
        dom.parse_into(body, None, &html.replace("></path>", "/>").replace("가</option>", "가"));
        assert_eq!(dom.html(body), html.replace("disabled", "disabled=\"\""));
        let button = dom.children(body)[0];
        assert_eq!(dom.attr(button, "data-act"), Some("a&b"));
        assert_eq!(dom.content(button), "문 열기");
        let freed = dom.set_content(button, "닫기");
        assert_eq!(freed.len(), 5);
        assert!(dom.get(freed[0]).is_none());
        dom.change.set(Change::None);
        assert!(dom.set_content(button, "닫기").is_empty());
        assert_eq!(dom.change.get(), Change::None);
        dom.set_content(button, "열기");
        assert_eq!(dom.change.get(), Change::Layout);
        dom.insert(button, body, None);
        assert_eq!(dom.parent(body), Some(dom.root), "no cycles");
    }
}
