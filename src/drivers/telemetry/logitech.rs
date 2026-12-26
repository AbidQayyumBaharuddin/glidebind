// SPDX-License-Identifier: AGPL-3.0-only
//! HID++ 2.0 long reports. Resolve indices per scan, never cache across pairings.
use super::Readings;
type Packet = [u8; 20];
pub(super) fn read(receiver: bool, mut exchange: impl FnMut(Packet) -> Option<Packet>) -> Readings {
    let mut out = Readings::default();
    let addr = if receiver { 1 } else { 255 };
    let mut sw = 0;
    let mut get = |feature: u16, function: u8| -> Option<[u8; 16]> {
        let mut index = 0;
        for root in [true, false] {
            sw = sw % 15 + 1;
            let mut p = [0; 20];
            p[..4].copy_from_slice(&[17, addr, index, if root { sw } else { function | sw }]);
            if root {
                p[4..6].copy_from_slice(&feature.to_be_bytes());
            }
            let r = exchange(p)?;
            if p[..4] != r[..4] {
                return None;
            }
            if root {
                index = r[4];
                if matches!(index, 0 | 255) {
                    return None;
                }
            } else {
                return r[4..].try_into().ok();
            }
        }
        None
    };
    if receiver && get(5, 0x20).map(|p| p[0]) != Some(3) {
        return out;
    }
    if let Some(p) = get(0x1004, 16) {
        out.battery = match p[0] {
            1..=100 => Some(format!("{}%", p[0])),
            0 => match p[1] {
                1 => Some("Critical".into()),
                2 => Some("Low".into()),
                4 => Some("Good".into()),
                8 => Some("Full".into()),
                _ => None,
            },
            _ => None,
        };
    }
    if out.battery.is_none() {
        if let Some(p) = get(0x1000, 0).filter(|p| (1..=100).contains(&p[0])) {
            out.battery = Some(format!("{}%", p[0]))
        } else if let Some(p) = get(0x1001, 0) {
            let mv = u16::from_be_bytes([p[0], p[1]]);
            if (1000..=5500).contains(&mv) {
                out.battery = Some(format!("{mv} mV"))
            }
        }
    }
    if let Some(p) = get(0x2201, 32).filter(|p| p[0] == 0) {
        out.dpi(u16::from_be_bytes([p[1], p[2]]), 0);
    }
    if out.sensitivity.is_none() {
        if let Some(p) = get(0x2202, 0x50).filter(|p| p[0] == 0) {
            out.dpi(
                u16::from_be_bytes([p[1], p[2]]),
                u16::from_be_bytes([p[5], p[6]]),
            )
        }
    }
    out.hz = get(0x8061, 32)
        .and_then(|p| {
            [125, 250, 500, 1000, 2000, 4000, 8000]
                .get(p[0] as usize)
                .copied()
        })
        .or_else(|| {
            get(0x8060, 16).and_then(|p| match p[0] {
                n @ 1..=8 => Some(1000 / n as u16),
                _ => None,
            })
        });
    out
}
#[test]
fn receiver_getters() {
    let mut feature = 0;
    let r = read(true, |mut p| {
        assert_eq!(p[..2], [17, 1]);
        if p[2] == 0 {
            feature = u16::from_be_bytes([p[4], p[5]]);
            p[4] = 7;
        } else {
            assert_eq!(p[2], 7);
            assert_eq!(p[4..], [0; 16]);
            match (feature, p[3] & 240) {
                (5, 32) => p[4] = 3,
                (0x1004, 16) => p[4] = 76,
                (0x2201, 32) => p[5] = 6,
                (0x8061, 32) => p[4] = 5,
                _ => panic!(),
            }
        }
        Some(p)
    });
    assert_eq!(r.parts(), ["76%", "1536 DPI", "4000 Hz"]);
    assert!(read(true, |mut p| {
        p[4] = 1;
        Some(p)
    })
    .parts()
    .is_empty());
    assert!(read(false, |mut p| {
        p[3] ^= 1;
        Some(p)
    })
    .parts()
    .is_empty());
}
#[test]
fn fallback() {
    let r = read(false, |mut p| {
        assert_eq!(p[1], 255);
        if p[2] == 0 {
            p[4] = match &p[4..6] {
                [16, 0] => 1,
                [128, 96] => 2,
                _ => 0,
            }
        } else {
            p[4] = if p[2] == 1 { 35 } else { 2 }
        }
        Some(p)
    });
    assert_eq!(r.parts(), ["35%", "500 Hz"]);
}

#[test]
fn extended_axes_and_voltage() {
    let r = read(false, |mut p| {
        if p[2] == 0 {
            p[4] = match &p[4..6] {
                [16, 1] => 1,
                [34, 2] => 2,
                _ => 0,
            }
        } else if p[2] == 1 {
            assert_eq!(p[3] & 240, 0);
            p[4..6].copy_from_slice(&3900u16.to_be_bytes())
        } else {
            assert_eq!(p[3] & 240, 0x50);
            p[5..7].copy_from_slice(&800u16.to_be_bytes());
            p[9..11].copy_from_slice(&1200u16.to_be_bytes())
        }
        Some(p)
    });
    assert_eq!(r.parts(), ["3900 mV", "800/1200 DPI"]);
}
