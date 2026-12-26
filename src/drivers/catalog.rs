// SPDX-License-Identifier: AGPL-3.0-only
//! Passive identities only. No handles, job dispatch or configuration interface.
//! Evidence and scope: docs/compatibility.md.
use std::collections::BTreeMap;

#[derive(Default, Clone, Copy)]
pub struct Capabilities {
    pub buttons: u32,
    pub horizontal: bool,
}
pub type Inventory = BTreeMap<String, Capabilities>;

pub struct Row {
    pub name: String,
    pub detail: String,
    pub status: &'static str,
}
impl Row {
    pub fn new(name: impl Into<String>, detail: impl Into<String>, status: &'static str) -> Self {
        Self {
            name: name.into(),
            detail: detail.into(),
            status,
        }
    }
}

const MCHOSE_V2: &[(&str, &str)] = &[
    ("3837:4018", "MCHOSE A7 V2 Pro"),
    ("3837:4023", "MCHOSE A7 V2 Pro+"),
    ("3837:4019", "MCHOSE A7 V2 Ultra"),
    ("3837:4021", "MCHOSE A7 V2 Ultra+"),
    ("3837:4015", "MCHOSE L7 Pro+"),
    ("3837:00B1", "MCHOSE L7 Ultra"),
    ("3837:4016", "MCHOSE L7 Ultra+"),
];
const MCHOSE: &[(&str, &str)] = &[
    ("3837:4035", "MCHOSE A5 V3 Pro"),
    ("3837:4026", "MCHOSE A5 V3 Ultra+"),
    ("3837:4034", "MCHOSE A5 V3 Ultra+ (3955)"),
    ("3837:4027", "MCHOSE K7 V2 Pro+"),
    ("3837:4028", "MCHOSE K7 V2 Ultra+"),
    ("3837:4030", "MCHOSE A7 V3"),
    ("3837:4033", "MCHOSE A7 V3 Ultra+"),
    ("3837:4037", "MCHOSE K5 Pro"),
    ("3837:4038", "MCHOSE K5 Ultra"),
    ("3837:4036", "MCHOSE R7 Ultra"),
    ("3837:402A", "MCHOSE V7"),
    ("3837:4029", "MCHOSE G3 V3"),
];
pub(super) const LOGITECH: &[(&str, &str)] = &[
    ("046D:C08B", "Logitech G502 HERO"),
    ("046D:C08D", "Logitech G502 Wireless"),
    ("046D:407F", "Logitech G502 Wireless"),
    ("046D:C088", "Logitech G PRO Wireless"),
    ("046D:4079", "Logitech G PRO Wireless"),
    ("046D:4074", "Logitech G305"),
    ("046D:C094", "Logitech PRO X Superlight"),
    ("046D:4093", "Logitech PRO X Superlight"),
    ("046D:C095", "Logitech G502 X Plus"),
    ("046D:4099", "Logitech G502 X Plus"),
];
pub(super) const RAZER: &[(&str, &str)] = &[
    ("1532:007A", "Razer Viper Ultimate"),
    ("1532:007B", "Razer Viper Ultimate"),
    ("1532:00A5", "Razer Viper V2 Pro"),
    ("1532:00A6", "Razer Viper V2 Pro"),
    ("1532:00B8", "Razer Viper V3 HyperSpeed"),
    ("1532:00C0", "Razer Viper V3 Pro"),
    ("1532:00C1", "Razer Viper V3 Pro"),
    ("1532:00B2", "Razer DeathAdder V3"),
    ("1532:00C4", "Razer DeathAdder V3 HyperSpeed"),
    ("1532:00C5", "Razer DeathAdder V3 HyperSpeed"),
    ("1532:00C2", "Razer DeathAdder V3 Pro"),
    ("1532:00B6", "Razer DeathAdder V3 Pro"),
    ("1532:00B7", "Razer DeathAdder V3 Pro"),
    ("1532:00C3", "Razer DeathAdder V3 Pro"),
    ("1532:00BE", "Razer DeathAdder V4 Pro"),
    ("1532:00BF", "Razer DeathAdder V4 Pro"),
];
const TABLES: [&[(&str, &str)]; 4] = [MCHOSE_V2, MCHOSE, LOGITECH, RAZER];

pub fn passive(id: &str, caps: Capabilities) -> Row {
    let model = TABLES.into_iter().flatten().find(|(key, _)| *key == id);
    let (name, status) = match model {
        Some((_, name)) => (*name, "Read only"),
        None if super::telemetry::receiver(id) => ("Logitech LIGHTSPEED", "Read only"),
        None if id.starts_with("046D:") => ("Logitech interface", "Unverified"),
        None if id.starts_with("1532:") => ("Razer interface", "Unverified"),
        None if id.starts_with("3837:") => ("MCHOSE interface", "Unverified"),
        None => ("Mouse interface", "Unsupported"),
    };
    let mut detail = id.to_owned();
    if caps.buttons > 0 {
        detail += &format!("   ·   {} buttons", caps.buttons);
    }
    if caps.horizontal {
        detail += "   ·   Horizontal scroll";
    }
    Row::new(name, detail, status)
}

// Decode only the stable identity block of the shared V2 receiver.
pub fn paired(info: &[u8]) -> Option<Row> {
    let b = info.get(..11)?;
    let id = format!(
        "{:04X}:{:04X}",
        u16::from_le_bytes([b[0], b[1]]),
        u16::from_le_bytes([b[2], b[3]])
    );
    let (_, name) = MCHOSE_V2.iter().find(|(key, _)| *key == id)?;
    if b[9] > 100 || b[10] > 1 {
        return None;
    }
    Some(Row::new(
        *name,
        format!(
            "{}   ·   FW {}.{}.{}.{}   ·   {}%{}",
            id,
            b[4],
            b[5],
            b[6],
            b[7],
            b[9],
            if b[10] == 1 { " +" } else { "" }
        ),
        "Read only",
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_catalogue_entry_is_passive() {
        let mut seen = std::collections::BTreeSet::new();
        for (id, name) in TABLES.into_iter().flatten() {
            assert!(seen.insert(*id));
            let r = passive(
                id,
                Capabilities {
                    buttons: 5,
                    horizontal: true,
                },
            );
            assert_eq!(&r.name, name);
            assert_eq!(r.status, "Read only");
            assert!(r.detail.contains("5 buttons"));
            let path = format!("#vid_{}&pid_{}&mi_02&col02#", &id[..4], &id[5..]).to_lowercase();
            assert!(super::super::choose(super::super::REGISTRY, &[path]).is_err());
        }
        assert_eq!(seen.len(), 45);
    }
    #[test]
    fn receivers_are_not_model_ids() {
        for id in ["046D:C52B", "3837:100B", "1532:FFFF"] {
            assert_eq!(passive(id, Capabilities::default()).status, "Unverified");
        }
    }
    #[test]
    fn paired_requires_a_known_identity() {
        let mut b = [0x37, 0x38, 0x18, 0x40, 1, 2, 3, 4, 0, 74, 0];
        assert_eq!(paired(&b).unwrap().name, "MCHOSE A7 V2 Pro");
        assert!(paired(&b[..10]).is_none());
        b[9] = 101;
        assert!(paired(&b).is_none());
        b[9] = 50;
        b[2] = 0x33;
        assert!(paired(&b).is_none());
    }
}
