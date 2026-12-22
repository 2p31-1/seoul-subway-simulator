//! src/seoul/changeover.ts
use crate::course::Course;
use crate::js;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Power {
    Ac,
    Dc,
}
impl Power {
    pub fn name(self) -> &'static str {
        match self {
            Power::Ac => "AC",
            Power::Dc => "DC",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Signal {
    Ats,
    Atc,
}
impl Signal {
    pub fn name(self) -> &'static str {
        match self {
            Signal::Ats => "ATS",
            Signal::Atc => "ATC",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Section {
    pub start: f64,
    pub end: f64,
    pub location: &'static str,
    pub power: Option<Power>,
    pub signal: Option<Signal>,
}
pub const CHANGEOVER_WARNING: f64 = 350.;

/// Directional distances use the formation centre. See docs/seoul-changeover.md.
pub fn changeover_sections(course: &Course) -> Vec<Section> {
    let mut sections = vec![];
    let code = course.line.code.as_str();
    let fourth = code == "K4";
    if course.stations.is_empty() || !fourth && !matches!(code, "K1" | "K1S" | "K1D") {
        return sections;
    }
    let forward = course.dir == 1.;
    // Both names are kept, so a section needs no text of its own.
    let gap = |a: &str, b: &str, names: [&'static str; 2], power: Power| {
        let (from, to) = if forward { (a, b) } else { (b, a) };
        let first = course.stations.iter().find(|st| st.stop.name == from)?;
        let second = course.stations.get(first.index + 1).filter(|st| st.stop.name == to)?;
        let centre = (first.d + second.d) / 2.;
        Some(Section {
            start: centre - 33.,
            end: centre + 33.,
            location: names[!forward as usize],
            power: Some(power),
            signal: None,
        })
    };
    let towards = |there: Power, back: Power| if forward { there } else { back };
    if fourth {
        sections.extend(gap(
            "남태령",
            "선바위",
            ["남태령–선바위", "선바위–남태령"],
            towards(Power::Ac, Power::Dc),
        ));
        if let Some(station) = course.stations.iter().find(|st| st.stop.name == "금정") {
            let signal = Some(if forward { Signal::Ats } else { Signal::Atc });
            sections.push(Section {
                start: station.d,
                end: station.d,
                location: "금정",
                power: None,
                signal,
            });
        }
    } else {
        sections.extend(gap("회기", "청량리", ["회기–청량리", "청량리–회기"], towards(Power::Dc, Power::Ac)));
        sections.extend(gap("서울역", "남영", ["서울역–남영", "남영–서울역"], towards(Power::Ac, Power::Dc)));
    }
    sections.sort_by(|a, b| a.start.total_cmp(&b.start));
    sections
}

/// What the cab display says. Printing it gives the text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Notice {
    #[default]
    None,
    /// In the neutral section, with the equipment to switch to if any.
    Neutral(Option<&'static str>),
    /// Ahead of a section: whether it is electric, the target and the action.
    Ahead {
        power: bool,
        target: &'static str,
        action: &'static str,
    },
    /// Past the section without having switched.
    Overdue(&'static str),
    /// Stopped without power, and then pulled out. Set by the simulation.
    Stranded,
    Rescue,
}
impl std::fmt::Display for Notice {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Notice::None => Ok(()),
            Notice::Neutral(Some(target)) => write!(f, "절연구간 · {target} 전환"),
            Notice::Neutral(None) => f.write_str("절연구간 · 타행"),
            Notice::Ahead { power, target, action } => {
                write!(f, "{} · {target} {action}", if *power { "절연구간 예고" } else { "신호 전환 예고" })
            }
            Notice::Overdue(target) => write!(f, "{target} 전환 필요"),
            Notice::Stranded => f.write_str("절연구간 정지 · W 구원"),
            Notice::Rescue => f.write_str("절연구간 · 구원 이동"),
        }
    }
}
#[derive(Clone, Debug)]
pub struct ChangeoverState {
    pub power: Power,
    pub signal: Signal,
    pub automatic: bool,
    pub neutral: bool,
    pub traction_blocked: bool,
    pub distance: f64,
    pub location: &'static str,
    pub notice: Notice,
    pub(crate) sections: Vec<Section>,
    pub(crate) next: usize,
    pub(crate) active: Option<usize>,
}
impl ChangeoverState {
    /// `new ChangeoverState(course, position, final, automatic)`.
    pub fn new(course: &Course, position: f64, last: f64, automatic: bool) -> Self {
        let fourth = course.line.code == "K4" && course.dir == 1.;
        let mut state = Self {
            power: if fourth { Power::Dc } else { Power::Ac },
            signal: if fourth { Signal::Atc } else { Signal::Ats },
            automatic: false,
            neutral: false,
            traction_blocked: false,
            distance: f64::INFINITY,
            location: "",
            notice: Notice::None,
            sections: changeover_sections(course).into_iter().filter(|s| s.start < last).collect(),
            next: 0,
            active: None,
        };
        // Starting at an intermediate station uses the outgoing equipment.
        for section in &state.sections {
            if section.end > position {
                break;
            }
            state.power = section.power.unwrap_or(state.power);
            state.signal = section.signal.unwrap_or(state.signal);
            state.next += 1;
        }
        state.update(position, automatic);
        state
    }
    pub fn required_power(&self) -> Power {
        self.active.and_then(|i| self.sections[i].power).unwrap_or(self.power)
    }
    pub fn required_signal(&self) -> Signal {
        self.active.and_then(|i| self.sections[i].signal).unwrap_or(self.signal)
    }
    pub fn can_switch_power(&self) -> bool {
        !self.automatic && self.required_power() != self.power
    }
    pub fn can_switch_signal(&self) -> bool {
        !self.automatic && self.required_signal() != self.signal
    }

    pub fn update(&mut self, position: f64, automatic: bool) {
        self.automatic = automatic;
        let Some(section) = self.sections.get(self.next).copied() else {
            return;
        };
        if position < section.start - CHANGEOVER_WARNING {
            return;
        }
        self.active = Some(self.next);
        self.location = section.location;
        self.neutral = position >= section.start && position < section.end;
        self.distance = js::max(0., if self.neutral { section.end } else { section.start } - position);
        if automatic && position >= section.start {
            self.power = self.required_power();
            self.signal = self.required_signal();
        }
        let pending = self.power != self.required_power() || self.signal != self.required_signal();
        let target = section
            .power
            .map(Power::name)
            .or(section.signal.map(Signal::name))
            .unwrap_or_default();
        self.traction_blocked = self.neutral || position >= section.end && pending;
        if self.neutral {
            self.notice = Notice::Neutral(pending.then_some(target));
        } else if position < section.start {
            let action = if automatic {
                "자동"
            } else if pending {
                "전환"
            } else {
                "예약"
            };
            self.notice = Notice::Ahead {
                power: section.power.is_some(),
                target,
                action,
            };
        } else if pending {
            self.notice = Notice::Overdue(target);
        } else {
            self.next += 1;
            self.active = None;
            self.distance = f64::INFINITY;
            self.location = "";
            self.notice = Notice::None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{Value, check, course};

    #[test]
    fn states_follow_the_web() {
        check("seoul/changeover", |_, input| {
            let c = course(input);
            let (from, step) = (input["from"].num(), input["step"].num());
            let power = |p: Power| Value::from(p.name());
            let signal = |s: Signal| Value::from(s.name());
            let row = |s: &Section| {
                Value::List(vec![
                    s.start.into(),
                    s.end.into(),
                    s.location.into(),
                    s.power.map(power).into(),
                    s.signal.map(signal).into(),
                ])
            };
            let ride = |automatic: bool| {
                let mut state = ChangeoverState::new(&c, from, c.length, automatic);
                let mut steps: Vec<Vec<Value>> = vec![];
                for i in 0.. {
                    let d = from + i as f64 * step;
                    if d >= c.length {
                        break;
                    }
                    state.update(d, automatic);
                    if i % 97 == 96 {
                        (state.power, state.signal) = (state.required_power(), state.required_signal());
                    }
                    let now = vec![
                        power(state.power),
                        signal(state.signal),
                        state.neutral.into(),
                        state.traction_blocked.into(),
                        state.distance.into(),
                        state.location.into(),
                        state.notice.to_string().into(),
                        state.can_switch_power().into(),
                        state.can_switch_signal().into(),
                    ];
                    if steps.last().is_none_or(|last| last[1..] != now) {
                        steps.push([vec![Value::from(i)], now].concat());
                    }
                }
                Value::List(steps.into_iter().map(Value::List).collect())
            };
            Value::List(vec![
                Value::List(changeover_sections(&c).iter().map(row).collect()),
                ride(false),
                ride(true),
            ])
        });
    }
}
