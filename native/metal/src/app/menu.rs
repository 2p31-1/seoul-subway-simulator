//! The menu of the application. winit makes one in English which names the
//! executable. This puts it into the words of the Korean system.
use crate::audio::apple::{Id, NsString, class, msg, pool, sel, string};

/// What an entry says, by what it does.
const SAID: [(&str, &str); 5] = [
    ("orderFrontStandardAboutPanel:\0", "{}에 관하여"),
    ("hide:\0", "{} 가리기"),
    ("hideOtherApplications:\0", "기타 가리기"),
    ("unhideAllApplications:\0", "모두 보기"),
    ("terminate:\0", "{} 종료"),
];

/// Name the entries of the menu which winit has made for `app`. Returns what
/// they say now, from top to bottom.
pub(super) fn name(app: &str) -> Vec<String> {
    // SAFETY: called on the main thread. The menus and their entries belong to
    // the shared application, and messages to null do nothing.
    pool(|| unsafe {
        let shared = msg!(class("NSApplication\0"), "sharedApplication"; Id);
        let first = msg!(msg!(shared, "mainMenu"; Id), "itemArray"; Id);
        let menu = msg!(msg!(first, "firstObject"; Id), "submenu"; Id);
        let count = msg!(menu, "numberOfItems"; isize);
        let mut all = Vec::new();
        for i in 0..count {
            let item = msg!(menu, "itemAtIndex:", i => isize; Id);
            if msg!(item, "isSeparatorItem"; bool) {
                continue;
            }
            let action = msg!(item, "action"; Id);
            let services = msg!(shared, "servicesMenu"; Id);
            let said = if !services.is_null() && msg!(item, "submenu"; Id) == services {
                Some("서비스")
            } else {
                SAID.iter().find(|(does, _)| sel(does) == action).map(|(_, said)| *said)
            };
            if let Some(title) = said.and_then(|said| NsString::new(&said.replace("{}", app))) {
                msg!(item, "setTitle:", title.0 => Id; ());
            }
            all.push(string(msg!(item, "title"; Id)));
        }
        all
    })
}
