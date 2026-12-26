// SPDX-License-Identifier: AGPL-3.0-only
use crate::drivers::{Binding, Edit, State};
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
    TraySource(u32),
    Theme(u32),
    System,
    Custom,
    Swatch(u32),
    Channel(u8),
    SaveColour,
    DiscardColour,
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
    pub tray_source: u32,
    pub devices: Vec<crate::drivers::catalog::Row>,
    pub page: u8,
    pub colour: u32,
    pub previous: u8,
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
        matches!(self.kind, 0 | 5 | 6 | 9..=18) && self.action != Action::None
    }
}
#[derive(Default)]
pub struct Layout {
    pub preview: u32,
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
fn label(d: &State, b: u8) -> String {
    match d.bindings[(b - 3) as usize] {
        Binding::Default => "Default".into(),
        Binding::Key(m, k) => prefix(m) + &key(k),
        Binding::Macro => "Macro".into(),
        Binding::Custom => "Custom".into(),
    }
}
pub const LED: [(u32, &str); 6] = [
    (0xffed493c, "Red"),
    (0xff2169ec, "Blue"),
    (0xff21b532, "Green"),
    (0xffffff00, "Yellow"),
    (0xff45f6fc, "Cyan"),
    (0xffaa21fc, "Purple"),
];
pub fn track_value(t: f32) -> u16 {
    let t = t.clamp(0., 1.);
    let v = if t <= 0.67 {
        200. + 4000. * t / 0.67
    } else {
        4200. + 37800. * (t - 0.67) / 0.33
    };
    (v / 50.).round() as u16 * 50
}
pub fn track_position(v: u16) -> f32 {
    if v <= 4200 {
        0.67 * v.saturating_sub(200) as f32 / 4000.
    } else {
        0.67 + 0.33 * (v - 4200) as f32 / 37800.
    }
}
impl Layout {
    fn line(&mut self, left: &str, right: impl ToString) {
        self.h += 12.;
        self.text(left, right, 20., 1);
        self.h += 4.;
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
        let stage = if let Change(Stage(n)) = action {
            Some(n)
        } else {
            None
        };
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
            kind: stage.map_or(0, |n| 10 + n),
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
        if v.page == 5 {
            l.preview = v.colour;
            l.text("Accent colour", "", 29., 2);
            l.h += 14.;
            l.text(&format!("#{:06X}", v.colour & 0xffffff), "Preview", 62., 19);
            l.line("Palette", "");
            l.row(8);
            for rgb in [
                0xffb900, 0xff8c00, 0xf7630c, 0xe81123, 0xea005e, 0xc239b3, 0x8764b8, 0x744da9,
                0x6b69d6, 0x0078d4, 0x0099bc, 0x00b7c3, 0x00b294, 0x10893e, 0x498205, 0x68768a,
                0xffdb75, 0xffac99, 0xff94bb, 0xc4a7ff, 0x80caff, 0x64dfd0, 0x9cdb85, 0xb7bcc6,
            ] {
                let colour = 0xff000000 | rgb;
                l.btn("", v.colour == colour, Action::Swatch(colour));
                l.items.last_mut().unwrap().kind = 17;
            }
            l.line("Fine tune", "RGB");
            l.row(1);
            for (shift, name) in [(16, "Red"), (8, "Green"), (0, "Blue")] {
                l.btn(name, false, Action::Channel(shift));
                let b = l.items.last_mut().unwrap();
                b.kind = 18;
                b.right = ((v.colour >> shift) & 255).to_string();
            }
            l.h += 12.;
            l.row(2);
            l.btn("Cancel", false, Action::DiscardColour);
            l.btn("Use colour", true, Action::SaveColour);
            l.h += 18.;
            return l;
        }
        let status = v
            .state
            .map(|s| {
                format!(
                    "2.4 GHz     {}%{}",
                    s.battery,
                    if s.charging { " +" } else { "" }
                )
            })
            .unwrap_or_else(|| "Offline".into());
        let status = if v.page == 4 {
            if v.tray_source == 0 {
                v.state.map(|s| s.battery)
            } else {
                v.devices
                    .iter()
                    .find(|r| r.source == v.tray_source)
                    .and_then(|r| r.percent)
            }
            .map_or_else(|| "Tray  —".into(), |n| format!("Tray  {n}%"))
        } else {
            status
        };
        let title = match v.page {
            1 => "Advanced",
            2 => "Side buttons",
            3 => "DPI levels",
            4 => "Devices",
            _ if v.state.is_none() => "GlideBind",
            _ => v.state.map_or("GlideBind", |s| s.model),
        };
        l.text(title, "", 29., 2);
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
                if v.state.is_some() || v.page == 4 {
                    258.
                } else {
                    296.
                },
                "Refresh",
                Action::Refresh,
            );
            if v.state.is_some() || v.page == 4 {
                if v.page == 0 {
                    icon(296., "Advanced", Page(1));
                } else {
                    icon(296., "Overview", Page(0));
                }
            }
            icon(334., "Hide to tray", Action::Hide);
        }
        l.h += 6.;
        l.text(&v.note, status, 18., 3);
        l.h += 11.;
        l.text("", "", 1., 4);
        if v.page == 4 {
            l.line("Compatibility", "Local scan");
            if v.devices.is_empty() && v.note != "Scanning..." {
                l.text("No identifiable mouse interfaces", "", 22., 7);
            }
            for row in &v.devices {
                l.h += 8.;
                l.text(
                    &format!("{}\n{}", row.name, row.detail),
                    row.status,
                    if row.detail.contains('\n') { 80. } else { 58. },
                    8,
                );
            }
            if v.tray_source != 0 || v.devices.iter().any(|r| r.percent.is_some()) {
                l.line("Tray battery", "Every 5 min");
                l.row(1);
                l.btn(
                    "A7 V2 Ultra+ (default)",
                    v.tray_source == 0,
                    Action::TraySource(0),
                );
                for row in v.devices.iter().filter(|r| r.percent.is_some()) {
                    l.btn(
                        format!("{}  ·  {}%", row.name, row.percent.unwrap()),
                        v.tray_source == row.source,
                        Action::TraySource(row.source),
                    );
                }
                if v.tray_source != 0
                    && !v
                        .devices
                        .iter()
                        .any(|r| r.source == v.tray_source && r.percent.is_some())
                {
                    l.text(
                        "Selected source unavailable. Wake it and rescan.",
                        "",
                        24.,
                        7,
                    );
                }
            }
            l.h += 14.;
            l.text("Button counts come from Windows. No serials.", "", 18., 7);
            l.text("Read only means settings cannot be changed.", "", 18., 7);
            l.h += 10.;
            l.row(2);
            l.btn("Scan again", false, Page(4));
            l.btn("Diagnostics", false, Action::Report);
            l.h += 16.;
            return l;
        }
        if let Some(s) = v.state {
            l.readonly = !s.supported();
            let d = s;
            let stage = d.stage;
            let current = d.dpi[stage as usize];
            match v.page {
                3 => {
                    l.line("Stages", format!("{} enabled", d.count));
                    l.row(6);
                    for i in 1..=6 {
                        l.btn(i, i == d.count, Change(Levels(i)));
                    }
                    l.line("Sensitivity", "200 – 42,000 DPI");

                    for i in 0..d.count {
                        let v = d.dpi[i as usize];
                        l.row(1);
                        l.btn(i + 1, i == stage, Change(Stage(i)));
                        l.items.last_mut().unwrap().w = 56.;
                        for (x, w, name, value) in [
                            (83., 32., "−".into(), v.saturating_sub(50).max(200)),
                            (119., 210., v.to_string(), v),
                            (333., 32., "+".into(), (v + 50).min(42000)),
                        ] {
                            l.items.push(Item {
                                x,
                                y: l.h - 39.,
                                w,
                                h: 36.,
                                text: name,
                                right: String::new(),
                                selected: false,
                                action: if l.readonly {
                                    Action::None
                                } else {
                                    Change(LevelDpi(i, value))
                                },
                                kind: if w > 100. { 6 } else { 0 },
                            });
                        }
                    }
                }
                2 => {
                    let side = v.side;
                    l.line("Mapping", "");
                    l.row(2);
                    for (i, name) in [(3, "Forward"), (4, "Back")] {
                        l.btn(
                            format!("{}   {}", name, label(&d, i)),
                            side == i,
                            Action::Side(i),
                        )
                    }
                    l.line("Shortcut", if side == 3 { "Forward" } else { "Back" });
                    if d.bindings[(side - 3) as usize] == Binding::Macro {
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
                    l.line("Recovery", format!("Profile {}", d.slot + 1));
                    l.row(3);
                    l.btn("Back up", false, Action::Backup);
                    l.btn("Restore", false, Action::Restore);
                    l.btn("Diagnostics", false, Action::Report);
                    l.line("Performance mode", "");
                    l.row(3);
                    for i in [0, 2, 3] {
                        l.btn(
                            ["Performance", "", "eSports", "Ultra"][i as usize],
                            d.mode == i,
                            Change(Mode(i)),
                        )
                    }
                    l.line("Lift-off distance", "");
                    l.row(3);
                    for i in 0..3 {
                        l.btn(
                            ["0.7 mm", "1 mm", "2 mm"][i as usize],
                            d.lift == i,
                            Change(Lift(i)),
                        )
                    }
                    l.line("Current stage", "50 DPI steps");
                    l.row(3);
                    l.btn("- 50", false, Change(Dpi((current - 50).max(200))));
                    l.btn(format!("{current} DPI"), true, Action::None);
                    l.btn("+ 50", false, Change(Dpi((current + 50).min(42000))));
                    l.line(
                        "Sleep timer",
                        if d.sleep == 0 {
                            "Off".into()
                        } else {
                            format!("{} min", d.sleep)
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
                            d.sleep == i,
                            Change(Sleep(i)),
                        )
                    }
                    l.line("Debounce", format!("{} ms", d.debounce));
                    l.row(5);
                    for i in [0, 1, 2, 4, 8] {
                        l.btn(format!("{i} ms"), d.debounce == i, Change(Debounce(i)))
                    }
                }
                _ => {
                    l.h += 13.;
                    l.text("Profiles", "", 36., 1);
                    l.h -= 39.;
                    l.row(3);
                    for i in 0..3 {
                        l.btn(i + 1, d.slot == i, Change(Slot(i)));
                        let b = l.items.last_mut().unwrap();
                        b.x = 161. + 70. * i as f32;
                        b.w = 64.;
                    }
                    l.line("Sensitivity", format!("{current} DPI"));
                    l.row(d.count.min(3));
                    for i in 0..d.count {
                        l.btn(d.dpi[i as usize], i == stage, Change(Stage(i)))
                    }

                    l.line(
                        "Polling rate",
                        format!("{} Hz", [125, 500, 1000, 2000, 4000, 8000][d.rate as usize]),
                    );
                    l.row(6);
                    for i in 0..6 {
                        l.btn(
                            ["125", "500", "1K", "2K", "4K", "8K"][i as usize],
                            d.rate == i,
                            Change(Rate(i)),
                        )
                    }
                    l.line(
                        "Sensor",
                        ["Performance", "Custom", "eSports", "Ultra"][(d.mode) as usize],
                    );
                    l.row(3);
                    for (mask, s) in [(16, "Motion sync"), (8, "Angle snap"), (4, "Ripple")] {
                        l.btn(s, d.filters & mask != 0, Change(Toggle(mask)))
                    }
                    for b in l.items.iter_mut().rev().take(3) {
                        b.h = 58.;
                        b.kind = 9;
                    }
                    l.h += 34.;
                    l.text("", "", 1., 4);
                    l.h += 10.;
                    l.row(3);
                    for (name, page) in [("DPI", 3), ("Buttons", 2), ("Devices", 4)] {
                        l.btn(name, false, Page(page));
                        l.items.last_mut().unwrap().kind = 16;
                    }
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
            l.row(2);
            l.btn("Devices", false, Page(4));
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
        Stage(i) => format!("Activate level {} ({})?", i + 1, LED[*i as usize].1),
        Levels(n) => format!("Use {n} levels? Out-of-range stages move to {n}."),
        LevelDpi(i, v) => format!("Set level {} to {v} DPI?", i + 1),
        Dpi(v) => format!("Set {v} DPI?"),
        Slot(_) => format!("Switch to profile {s}?"),
        Rate(_) => format!("Set {s} Hz?"),
        Sleep(_) => format!("Sleep timer: {s}?"),
        _ => format!("Apply {s}?"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scanner_has_no_configuration_actions() {
        for state in [None, Some(crate::device::sample().panel())] {
            let v = View {
                state,
                page: 4,
                devices: vec![crate::drivers::catalog::Row::new(
                    "Mouse",
                    "1234:5678",
                    "Unsupported",
                )],
                ..View::default()
            };
            let l = Layout::new(&v, 0, false, 0);
            assert!(l.items.iter().any(|i| i.right == "Unsupported"));
            assert!(l.items.iter().filter(|i| i.active()).all(|i| matches!(
                i.action,
                Action::Page(0 | 4) | Action::Refresh | Action::Hide | Action::Report
            )));
        }
    }
    #[test]
    fn overview_grid_has_no_overlapping_targets() {
        let mut s = crate::device::sample().panel();
        for count in 1..=6 {
            s.count = count;
            let v = View {
                state: Some(s),
                ..View::default()
            };
            let l = Layout::new(&v, 0, false, 0);
            for (i, a) in l.items.iter().enumerate().filter(|(_, a)| a.active()) {
                for b in l.items.iter().skip(i + 1).filter(|b| b.active()) {
                    assert!(
                        a.x + a.w <= b.x
                            || b.x + b.w <= a.x
                            || a.y + a.h <= b.y
                            || b.y + b.h <= a.y
                    );
                }
            }
        }
    }
    #[test]
    fn scale_and_levels() {
        for v in (200..=42000).step_by(50) {
            assert_eq!(track_value(track_position(v)), v);
        }
        let mut s = crate::device::sample();
        s.d[16] = 6;
        for n in [10, 12, 14, 57, 59, 61] {
            s.d[n..n + 2].copy_from_slice(&42000u16.to_le_bytes());
        }
        for page in [0, 3] {
            let view = View {
                state: Some(s.panel()),
                page,
                ..Default::default()
            };
            let l = Layout::new(&view, 0, false, 0);
            for n in 0..6 {
                assert!(l
                    .items
                    .iter()
                    .any(|i| i.kind == 10 + n && i.action == Change(Stage(n))));
            }
            for scale in [1., 1.25, 1.5, 1.75, 2., 2.5, 3.] {
                for i in &l.items {
                    assert!(
                        (i.x + i.w) * scale <= 386. * scale && (i.y + i.h) * scale <= l.h * scale
                    );
                }
            }
        }
    }
}

#[test]
fn picker_is_local_and_complete() {
    let v = View {
        page: 5,
        colour: 0xffffb900,
        ..View::default()
    };
    let l = Layout::new(&v, 0, false, 0xffabcdef);
    assert_eq!(l.items.iter().filter(|i| i.kind == 17).count(), 24);
    assert_eq!(
        l.items
            .iter()
            .filter(|i| i.kind == 17 && i.selected)
            .count(),
        1
    );
    assert_eq!(
        l.items
            .iter()
            .filter(|i| i.kind == 18)
            .map(|i| i.right.as_str())
            .collect::<Vec<_>>(),
        ["255", "185", "0"]
    );
    assert!(l.items.iter().all(|i| matches!(
        i.action,
        Action::Swatch(_)
            | Action::Channel(_)
            | Action::SaveColour
            | Action::DiscardColour
            | Action::None
    )));
}

#[test]
fn tray_only_offers_valid_batteries() {
    let mut v = View {
        page: 4,
        tray_source: 123,
        devices: vec![crate::drivers::catalog::passive(
            "1038:1838",
            Default::default(),
        )],
        ..Default::default()
    };
    let buttons = |v: &View| {
        Layout::new(v, 0, false, 0)
            .items
            .into_iter()
            .filter_map(|b| match b.action {
                Action::TraySource(key) => Some((key, b.selected)),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(buttons(&v), [(0, false)]);
    v.devices[0].source = 123;
    v.devices[0].percent = Some(0);
    assert_eq!(buttons(&v), [(0, false), (123, true)]);
}
