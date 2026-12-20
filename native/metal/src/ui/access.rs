//! What assistive technology and interface tests see of the page.
use super::{css::Pseudo, dom::Id, style::Display, view::View};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Element {
    /// Node number, stable while the element exists.
    pub id: u32,
    /// button, link, field, select, range, toggle or text.
    pub kind: &'static str,
    pub label: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub value: String,
    /// Left, top, width and height in CSS pixels.
    pub rect: [f32; 4],
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub disabled: bool,
    /// Pressed, chosen or switched on.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub on: bool,
    /// Has to be scrolled into view first.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
}

/// The text field which has the focus, for the system keyboard.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Field {
    /// The input's type attribute: text, search or time.
    pub kind: String,
    pub value: String,
    pub rect: [f32; 4],
}

fn kind(view: &View, id: Id) -> Option<&'static str> {
    let dom = &view.page.dom;
    Some(match dom.tag(id) {
        "button" => "button",
        "a" if dom.attr(id, "href").is_some() => "link",
        "select" => "select",
        "input" => match dom.attr(id, "type").unwrap_or("text") {
            "checkbox" => "toggle",
            "range" => "range",
            _ => "field",
        },
        _ if dom.parent(id).is_some_and(|p| dom.attr(p, "id") == Some("native-menu")) => "button",
        _ => return None,
    })
}

fn squeezed(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn label(view: &View, id: Id) -> String {
    let dom = &view.page.dom;
    let named = |name| dom.attr(id, name).filter(|v| !v.trim().is_empty());
    if let Some(v) = named("aria-label") {
        return squeezed(v);
    }
    if matches!(dom.tag(id), "input" | "select") {
        // A label around the field, or one which names it.
        let mut at = dom.parent(id);
        while let Some(n) = at {
            if dom.tag(n) == "label" {
                // Not the options of a select inside it.
                let own = dom.children(n).iter().filter(|&&c| !dom.contains(c, id));
                let text: Vec<String> = own.map(|&c| dom.content(c)).collect();
                return squeezed(&text.join(" "));
            }
            at = dom.parent(n);
        }
        if let Some(name) = named("id") {
            let found = view.page.query(dom.body, &format!("label[for=\"{name}\"]"), false);
            if let Some(&l) = found.first() {
                return squeezed(&dom.content(l));
            }
        }
        return named("placeholder").or(named("title")).map(squeezed).unwrap_or_default();
    }
    let mut text = String::new();
    read(view, id, &mut text);
    let text = squeezed(&text);
    if text.is_empty() { named("title").map(squeezed).unwrap_or_default() } else { text }
}

/// Text as it is read out: boxes on lines of their own are separate words.
/// Controls inside speak for themselves.
fn read(view: &View, id: Id, out: &mut String) {
    let dom = &view.page.dom;
    for &c in dom.children(id) {
        if dom.as_element(c).is_none() {
            out.push_str(&dom.content(c));
            continue;
        }
        if kind(view, c).is_some() {
            continue;
        }
        let inline = view.page.styles.get(&(c, Pseudo::None)).is_none_or(|s| s.display == Display::Inline);
        let parent = view.page.styles.get(&(id, Pseudo::None)).map(|s| s.display);
        // Children of a flex box or a grid are boxes whatever they say.
        let boxed = matches!(parent, Some(Display::Flex | Display::InlineFlex | Display::Grid | Display::InlineGrid));
        let gap = if inline && !boxed { "" } else { " " };
        out.push_str(gap);
        read(view, c, out);
        out.push_str(gap);
    }
}

/// Everything that can be seen and, for controls, touched: whatever lies
/// under a dialog or outside its scroll container is left out.
pub fn elements(view: &mut View) -> Vec<Element> {
    view.paint();
    let mut out = Vec::new();
    let dom = &view.page.dom;
    // The last thing opened is the only one in reach: a dialog or a list.
    let open = view.page.query(dom.body, "[open]", false);
    let modal = open.into_iter().rfind(|&d| dom.as_element(d).is_some_and(|e| e.modal));
    walk(view, modal.unwrap_or(dom.body), &mut out);
    out
}

fn walk(view: &View, id: Id, out: &mut Vec<Element>) {
    let dom = &view.page.dom;
    if dom.as_element(id).is_none() || dom.attr(id, "aria-hidden") == Some("true") {
        return;
    }
    let style = view.page.styles.get(&(id, Pseudo::None));
    if style.is_none_or(|s| s.opacity < 0.05) {
        return;
    }
    let control = kind(view, id);
    let own = dom.children(id).iter().any(|&c| dom.as_element(c).is_none() && !dom.content(c).trim().is_empty());
    if control.is_some() || own {
        let visible = style.is_some_and(|s| s.text.visible);
        let rect = view.page.rect(id).unwrap_or_default();
        let [x, y, w, h] = rect;
        let centre = [x + w / 2., y + h / 2.];
        let inside = w >= 1. && h >= 1. && centre[0] >= 0. && centre[1] >= 0.
            && centre[0] < view.page.view.width && centre[1] < view.page.view.height;
        let on_top = || {
            let hit = view.at(centre[0], centre[1]);
            hit.is_some_and(|hit| dom.contains(id, hit))
        };
        if visible && inside && (control.is_none() || on_top()) {
            let label = label(view, id);
            let flag = |name| dom.attr(id, name) == Some("true");
            let value = match control {
                Some("field" | "range") => view.page.field_value(id),
                Some("select") => view.page.selected(id).map(|o| squeezed(&dom.content(o))).unwrap_or_default(),
                _ => String::new(),
            };
            if !label.is_empty() || !value.is_empty() {
                out.push(Element {
                    id,
                    kind: control.unwrap_or("text"),
                    label,
                    value,
                    rect,
                    disabled: dom.attr(id, "disabled").is_some(),
                    on: flag("aria-pressed") || flag("aria-selected") || flag("aria-checked") || view.page.matches(id, ":checked"),
                    hidden: false,
                });
            }
        }
        if control.is_some() || own {
            // The label already holds what is inside, except controls.
            for &c in dom.children(id) {
                let holds = || !view.page.query(c, "button,a[href],input,select", false).is_empty();
                if control.is_none() && (kind(view, c).is_some() || holds()) {
                    walk(view, c, out);
                }
            }
            return;
        }
    }
    for &c in dom.children(id) {
        walk(view, c, out);
    }
}

pub fn field(view: &mut View) -> Option<Field> {
    let id = view.page.dom.focus?;
    if kind(view, id) != Some("field") {
        return None;
    }
    view.page.update();
    Some(Field {
        kind: view.page.dom.attr(id, "type").unwrap_or("text").to_owned(),
        value: view.page.value(id),
        rect: view.page.rect(id).unwrap_or_default(),
    })
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    #[test]
    fn lists_what_can_be_seen_and_touched() {
        let mut v = View::new(300, 300, 1., true, Default::default());
        v.page.add_style("button,label,p{position:absolute;left:0;width:200px;height:40px}#top{z-index:3;background:#000}", "");
        let body = v.page.dom.body;
        v.page.dom.parse_into(
            body,
            None,
            "<button style='top:0' aria-label='문 닫기' aria-pressed='true'><i></i></button>\
             <button style='top:50px' disabled>일시 <b>정지</b></button>\
             <button style='top:100px' hidden>안 보임</button>\
             <button style='top:150px'>가려짐</button><div id='top' style='position:absolute;left:0;top:150px;width:300px;height:50px'></div>\
             <button style='top:200px;height:8px'>오금행<small style='display:block'>압구정 방면</small></button>\
             <p style='top:210px'>다음 역 <b>압구정</b></p>\
             <label style='top:250px'>출발역<select><option>옥수</option><option selected>금호</option></select></label>",
        );
        v.page.update();
        let list = elements(&mut v);
        let seen: Vec<_> = list.iter().map(|e| (e.kind, e.label.as_str(), e.value.as_str())).collect();
        assert_eq!(
            seen,
            [
                ("button", "문 닫기", ""),
                ("button", "일시 정지", ""),
                ("button", "오금행 압구정 방면", ""),
                ("text", "다음 역 압구정", ""),
                ("text", "출발역", ""),
                ("select", "출발역", "금호")
            ]
        );
        assert!(list[0].on && list[1].disabled && !list[1].on);

        // Nothing beside a modal dialog can be reached.
        v.page.dom.parse_into(body, None, "<button style='top:250px'>뒤</button><dialog open style='position:fixed;left:0;top:0;width:200px;height:60px'><button style='top:0'>닫기</button></dialog>");
        let dialog = v.page.query(body, "dialog", false)[0];
        v.page.update();
        assert!(elements(&mut v).len() > 1);
        v.page.dom.element_mut(dialog).unwrap().modal = true;
        v.page.dom.touch(crate::ui::dom::Change::Style);
        v.page.update();
        let seen: Vec<_> = elements(&mut v).into_iter().map(|e| e.label).collect();
        assert_eq!(seen, ["닫기"]);
    }
}
