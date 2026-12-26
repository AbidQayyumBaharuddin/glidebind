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
    pub source: u32,
    pub percent: Option<u8>,
    pub detail: String,
    pub status: &'static str,
}
impl Row {
    pub fn new(name: impl Into<String>, detail: impl Into<String>, status: &'static str) -> Self {
        Self {
            name: name.into(),
            source: 0,
            percent: None,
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
// Display labels only. Reader capabilities are independently allowlisted.
pub(super) const FPS: &[(&str, &str)] = &[
    ("1038:1836", "SteelSeries Aerox 3"),
    ("1038:1838", "SteelSeries Aerox 3 Wireless"),
    ("1038:183A", "SteelSeries Aerox 3 Wireless"),
    ("1038:1878", "SteelSeries Aerox 3 Wireless"),
    ("1038:187A", "SteelSeries Aerox 3 Wireless"),
    ("1038:1850", "SteelSeries Aerox 5"),
    ("1038:1852", "SteelSeries Aerox 5 Wireless"),
    ("1038:1854", "SteelSeries Aerox 5 Wireless"),
    ("1038:185C", "SteelSeries Aerox 5 Wireless"),
    ("1038:185E", "SteelSeries Aerox 5 Wireless"),
    ("1038:1860", "SteelSeries Aerox 5 Wireless"),
    ("1038:1862", "SteelSeries Aerox 5 Wireless"),
    ("1038:1858", "SteelSeries Aerox 9 Wireless"),
    ("1038:185A", "SteelSeries Aerox 9 Wireless"),
    ("1038:1874", "SteelSeries Aerox 9 Wireless"),
    ("1038:1876", "SteelSeries Aerox 9 Wireless"),
    ("1038:182A", "SteelSeries Prime"),
    ("1038:1856", "SteelSeries Prime"),
    ("1038:182C", "SteelSeries Prime+"),
    ("1038:1840", "SteelSeries Prime Wireless"),
    ("1038:1842", "SteelSeries Prime Wireless"),
    ("1038:184D", "SteelSeries Prime Mini"),
    ("1038:1848", "SteelSeries Prime Mini Wireless"),
    ("1038:184A", "SteelSeries Prime Mini Wireless"),
    ("1038:1824", "SteelSeries Rival 3"),
    ("1038:184C", "SteelSeries Rival 3"),
    ("1038:1830", "SteelSeries Rival 3 Wireless"),
    ("1038:1870", "SteelSeries Rival 3 Gen 2"),
    ("1038:1872", "SteelSeries Rival 3 Wireless Gen 2"),
    ("1038:183C", "SteelSeries Rival 5"),
    ("1038:183E", "SteelSeries Rival 5"),
    ("1038:1832", "SteelSeries Sensei Ten"),
    ("1038:1834", "SteelSeries Sensei Ten"),
    ("373B:1154", "ATK Zero"),
    ("373B:124F", "ATK Zero 8K receiver"),
    ("373B:1155", "ATK Zero 8K receiver"),
    ("373B:11FE", "ATK A9 series receiver"),
    ("373B:101B", "ATK Fire X receiver"),
    ("373B:1085", "ATK / VXE 1K receiver"),
    ("373B:133F", "ATK / VXE 1K receiver"),
    ("373B:1216", "ATK / VXE NK receiver"),
    ("3554:F58A", "VXE R1 series receiver"),
    ("3554:F505", "VGN / VXE 4K receiver"),
    ("1D57:FA60", "Shared Beken receiver"),
    ("1D57:FA65", "Shared Beken receiver"),
    ("1D57:FA61", "Attack Shark X3 family"),
    ("1D57:212C", "Attack Shark G3 Pro family"),
    ("3554:F58C", "VXE R1 Pro / Pro Max"),
    ("3554:F58E", "VXE R1 SE receiver"),
    ("3554:F58F", "VXE R1 SE / SE+"),
    ("373B:1272", "VXE R1 Pro / Pro Max"),
    ("373B:124C", "VXE R1 NK"),
    ("3554:F50D", "Lamzu Atlantis / Thorn"),
    ("3554:F510", "Lamzu Atlantis / Thorn"),
    ("3554:F50F", "Lamzu Atlantis / Thorn"),
    ("3554:F507", "Pulsar X2 V2 family"),
    ("3554:F508", "Pulsar X2 V2 family"),
    ("3554:F509", "Pulsar X2 V2 family"),
    ("3367:1960", "Endgame Gear XM2we"),
    ("3367:1961", "Endgame Gear XM2we"),
    ("3367:1972", "Endgame Gear OP1w 4K"),
    ("3367:1984", "Endgame Gear OP1w 4K v2"),
    ("3367:1968", "Endgame Gear XM2w 4K"),
    ("3367:1982", "Endgame Gear XM2w 4K v2"),
    ("3367:1970", "Endgame Gear 4K receiver"),
    ("361D:0100", "Finalmouse UltralightX"),
    ("361D:0300", "Finalmouse Starlight X"),
    ("361D:0301", "Finalmouse Starlight X"),
    ("04A5:8005", "ZOWIE EC-CW"),
    ("04A5:8006", "ZOWIE EC-CW receiver"),
    ("04A5:8008", "ZOWIE U2 receiver"),
    ("04A5:800A", "ZOWIE DW receiver"),
    ("03F0:0F98", "HyperX Pulsefire Haste 2"),
    ("03F0:0D97", "HyperX Pulsefire Haste 2"),
    ("03F0:0AB5", "HyperX Pulsefire Haste 2 Core"),
    ("03F0:0DA0", "HyperX Pulsefire Haste 2 Mini"),
    ("03F0:028E", "HyperX Pulsefire Haste Wireless"),
    ("03F0:048E", "HyperX Pulsefire Haste Wireless"),
    ("0951:16E1", "HyperX Pulsefire Dart"),
];
const TABLES: [&[(&str, &str)]; 5] = [MCHOSE_V2, MCHOSE, LOGITECH, RAZER, FPS];

pub fn passive(id: &str, caps: Capabilities) -> Row {
    let model = TABLES.into_iter().flatten().find(|(key, _)| *key == id);
    let (name, status) = match model {
        Some((_, name)) => (*name, "Read only"),
        None if super::telemetry::receiver(id) => ("Logitech LIGHTSPEED", "Read only"),
        None if id.starts_with("1038:") => ("SteelSeries interface", "Unverified"),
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
    if matches!(id, "1D57:FA60" | "1D57:FA65") {
        detail.push_str("\nAttack Shark and others · model unknown");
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
        assert_eq!(seen.len(), 124);
    }
    #[test]
    fn shared_ids_never_guess_the_paired_mouse() {
        for id in ["1D57:FA60", "1D57:FA65"] {
            let row = passive(id, Default::default());
            assert_eq!(row.name, "Shared Beken receiver");
            assert!(row.detail.contains("model unknown"));
        }
        for id in ["3554:FA09", "373B:FFFF", "1D57:FFFF"] {
            assert_eq!(passive(id, Default::default()).status, "Unsupported");
        }
        assert_eq!(
            passive("1038:FFFF", Default::default()).status,
            "Unverified"
        );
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
