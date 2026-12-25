// SPDX-License-Identifier: AGPL-3.0-only
use crate::device::{dpi, Edit, State};
use Edit::*;
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Change(Edit),
    Apply,
    Cancel,
    Page(u8),
    Refresh,
    Hide,
    Backup,
    Restore,
    Report,
    Theme(u32),
    System,
    Custom,
    Side(u8),
    Mod(u8),
    Functions(bool),
    None,
}
use Action::{Change, Page};
#[derive(Default)]
pub struct View {
    pub state: Option<State>,
    pub note: String,
    pub page: u8,
    pub pending: Option<(Edit, String)>,
    pub side: u8,
    pub mods: u8,
    pub functions: bool,
}
pub struct Item {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub text: String,
    pub right: String,
    pub selected: bool,
    pub action: Action,
    pub kind: u8,
}
impl Item {
    pub fn active(&self) -> bool {
        matches!(self.kind, 0 | 5) && self.action != Action::None
    }
}
#[derive(Default)]
pub struct Layout {
    pub items: Vec<Item>,
    pub h: f32,
    n: u8,
    col: u8,
    readonly: bool,
}
fn prefix(m: u8) -> String {
    [(1, "Ctrl+"), (2, "Shift+"), (4, "Alt+")]
        .iter()
        .filter_map(|(v, s)| (m & v != 0).then_some(*s))
        .collect()
}
fn key(k: u8) -> String {
    match k {
        4..=29 => ((k + 61) as char).to_string(),
        58..=69 => format!("F{}", k - 57),
        _ => "Custom".into(),
    }
}
fn label(d: &[u8], b: u8) -> String {
    let i = 20 + 4 * b as usize;
    match d[i] & 15 {
        0 => "Default".into(),
        2 if d[i + 1] < 8 => prefix(d[i + 1]) + &key(d[i + 2]),
        _ => "Custom".into(),
    }
}
impl Layout {
    fn line(&mut self, left: &str, right: impl ToString) {
        self.h += 14.;
        self.text(left, right, 19., 1);
        self.h += 6.;
    }
    fn text(&mut self, left: &str, right: impl ToString, h: f32, kind: u8) {
        self.items.push(Item {
            x: 24.,
            y: self.h,
            w: 338.,
            h,
            text: left.into(),
            right: right.to_string(),
            selected: false,
            action: Action::None,
            kind,
        });
        self.h += h;
    }
    fn row(&mut self, n: u8) {
        self.n = n;
        self.col = 0;
    }
    fn btn(&mut self, s: impl ToString, on: bool, mut action: Action) {
        if self.readonly && matches!(action, Change(_) | Action::Restore | Action::Apply) {
            action = Action::None
        }
        let w = 350. / self.n as f32;
        if self.col == 0 {
            self.h += 42.;
        }
        self.items.push(Item {
            x: 21. + self.col as f32 * w,
            y: self.h - 39.,
            w: w - 6.,
            h: 36.,
            text: s.to_string(),
            right: String::new(),
            action,
            selected: on,
            kind: 0,
        });
        self.col = (self.col + 1) % self.n;
    }
    fn style(&mut self, theme: u32, custom: bool, accent: u32) {
        self.line("App theme", "");
        self.row(3);
        for (i, s) in ["Windows", "Light", "Dark"].iter().enumerate() {
            self.btn(s, i as u32 == theme, Action::Theme(i as u32))
        }
        self.line("Accent colour", format!("#{:06X}", accent & 0xffffff));
        self.row(2);
        self.btn("Windows", !custom, Action::System);
        self.btn("Custom...", custom, Action::Custom);
    }
    pub fn new(v: &View, theme: u32, custom: bool, accent: u32) -> Self {
        let mut l = Self {
            h: 18.,
            ..Default::default()
        };
        let status = v
            .state
            .map(|s| {
                format!(
                    "2.4 GHz    {}%{}",
                    s.info[9],
                    if s.info[10] == 1 { " +" } else { "" }
                )
            })
            .unwrap_or_else(|| "Offline".into());
        l.text("A7 V2 Ultra+", "", 29., 2);
        if v.pending.is_none() {
            let mut icon = |x, name: &str, action| {
                l.items.push(Item {
                    x,
                    y: 15.,
                    w: 34.,
                    h: 34.,
                    text: name.into(),
                    right: String::new(),
                    selected: false,
                    action,
                    kind: 5,
                })
            };
            icon(
                if v.state.is_some() { 258. } else { 296. },
                "Refresh",
                Action::Refresh,
            );
            if v.state.is_some() {
                if v.page == 0 {
                    icon(296., "Advanced", Page(1));
                } else {
                    icon(296., "Overview", Page(0));
                }
            }
            icon(334., "Hide to tray", Action::Hide);
        }
        l.h += 6.;
        l.text(&v.note, status, 17., 3);
        if let Some(s) = v.state {
            l.readonly = !s.supported();
            let d = s.d;
            let stage = d[2] & 15;
            let current = dpi(&d, stage);
            match v.page {
                2 => {
                    let side = v.side;
                    l.line("Side buttons", "Select a button");
                    l.row(2);
                    for (i, name) in [(3, "Forward"), (4, "Back")] {
                        l.btn(
                            format!("{}   {}", name, label(&d, i)),
                            side == i,
                            Action::Side(i),
                        )
                    }
                    l.line("Assign a key", if side == 3 { "Forward" } else { "Back" });
                    if d[20 + 4 * side as usize] & 15 == 4 {
                        l.line("Macro protected", "Use M HUB")
                    } else {
                        l.row(3);
                        for m in [1, 2, 4] {
                            l.btn(
                                prefix(m).trim_end_matches('+'),
                                v.mods & m != 0,
                                Action::Mod(m),
                            )
                        }
                        l.row(2);
                        l.btn("Letters", !v.functions, Action::Functions(false));
                        l.btn("Function keys", v.functions, Action::Functions(true));
                        l.row(if v.functions { 6 } else { 7 });
                        for k in if v.functions { 58..=69 } else { 4..=29 } {
                            l.btn(
                                key(k),
                                label(&d, side) == prefix(v.mods) + &key(k),
                                Change(Button(side, v.mods, k)),
                            )
                        }
                        if v.functions {
                            l.row(1)
                        }
                        l.btn(
                            "Reset",
                            label(&d, side) == "Default",
                            Change(Button(side, 0, 0)),
                        );
                    }
                }
                1 => {
                    l.style(theme, custom, accent);
                    l.line("Recovery", format!("Active profile {}", d[0] + 1));
                    l.row(3);
                    l.btn("Back up", false, Action::Backup);
                    l.btn("Restore", false, Action::Restore);
                    l.btn("Diagnostics", false, Action::Report);
                    l.line("Performance mode", "");
                    l.row(3);
                    for i in [0, 2, 3] {
                        l.btn(
                            ["Performance", "", "eSports", "Ultra"][i as usize],
                            d[17] >> 6 == i,
                            Change(Mode(i)),
                        )
                    }
                    l.line("Lift-off distance", "");
                    l.row(3);
                    for i in 0..3 {
                        l.btn(
                            ["0.7 mm", "1 mm", "2 mm"][i as usize],
                            d[17] & 3 == i,
                            Change(Lift(i)),
                        )
                    }
                    l.line("Current stage", "50 DPI steps");
                    l.row(3);
                    l.btn("- 50", false, Change(Dpi((current - 50).max(100))));
                    l.btn(format!("{current} DPI"), true, Action::None);
                    l.btn("+ 50", false, Change(Dpi((current + 50).min(42000))));
                    l.line(
                        "Sleep timer",
                        if d[19] == 0 {
                            "Off".into()
                        } else {
                            format!("{} min", d[19])
                        },
                    );
                    l.row(5);
                    for i in [0, 1, 5, 10, 30] {
                        l.btn(
                            if i == 0 {
                                "Off".into()
                            } else {
                                format!("{i}m")
                            },
                            d[19] == i,
                            Change(Sleep(i)),
                        )
                    }
                    l.line("Debounce", format!("{} ms", d[18]));
                    l.row(5);
                    for i in [0, 1, 2, 4, 8] {
                        l.btn(format!("{i} ms"), d[18] == i, Change(Debounce(i)))
                    }
                }
                _ => {
                    l.line("Onboard profile", format!("Profile {}", d[0] + 1));
                    l.row(3);
                    for i in 0..3 {
                        l.btn(format!("Profile {}", i + 1), d[0] == i, Change(Slot(i)))
                    }
                    l.line("Sensitivity", format!("{current} DPI"));
                    l.row(d[16].min(3));
                    for i in 0..d[16] {
                        l.btn(dpi(&d, i), i == stage, Change(Stage(i)))
                    }
                    l.line(
                        "Wireless polling",
                        format!(
                            "{} Hz",
                            [125, 500, 1000, 2000, 4000, 8000][(d[2] >> 4) as usize]
                        ),
                    );
                    l.row(6);
                    for i in 0..6 {
                        l.btn(
                            ["125", "500", "1K", "2K", "4K", "8K"][i as usize],
                            d[2] >> 4 == i,
                            Change(Rate(i)),
                        )
                    }
                    l.line(
                        "Sensor",
                        ["Performance", "Custom", "eSports", "Ultra"][(d[17] >> 6) as usize],
                    );
                    l.row(3);
                    for (mask, s) in [(16, "Motion sync"), (8, "Angle snap"), (4, "Ripple")] {
                        l.btn(s, d[17] & mask != 0, Change(Toggle(mask)))
                    }
                    l.row(1);
                    l.btn(
                        format!(
                            "Side buttons      Forward   {}     Back   {}      >",
                            label(&d, 3),
                            label(&d, 4)
                        ),
                        false,
                        Page(2),
                    );
                }
            }
            if let Some((_, question)) = &v.pending {
                l.h += 14.;
                l.text("", "", 1., 4);
                l.h += 10.;
                l.line(question, "");
                l.row(2);
                l.btn("Cancel", false, Action::Cancel);
                l.btn("Apply", true, Action::Apply)
            }
        } else {
            l.style(theme, custom, accent);
            l.row(1);
            l.btn("Diagnostics", false, Action::Report);
        }
        l.h += 15.;
        l
    }
}
pub fn question(e: &Edit, s: &str) -> String {
    match e {
        Button(i, m, k) => format!(
            "{} {}?",
            if *i == 3 { "Forward" } else { "Back" },
            if *k == 0 {
                "reset".into()
            } else {
                prefix(*m) + s
            }
        ),
        Toggle(_) => format!("Toggle {s}?"),
        Stage(_) => format!("Select {s} DPI?"),
        Dpi(v) => format!("Set {v} DPI?"),
        Slot(_) => format!("Switch to {s}?"),
        Rate(_) => format!("Set {s} Hz?"),
        Sleep(_) => format!("Sleep timer: {s}?"),
        _ => format!("Apply {s}?"),
    }
}
