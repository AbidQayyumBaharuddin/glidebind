// SPDX-License-Identifier: AGPL-3.0-only
//! The Windows report ID precedes the 90-byte vendor payload.
use super::Readings;
type Packet = [u8; 91];
fn checksum(p: &Packet) -> u8 {
    p[3..89].iter().fold(0, |a, b| a ^ b)
}
pub(super) fn read(id: &str, mut exchange: impl FnMut(Packet) -> Option<Packet>) -> Readings {
    let mut out = Readings::default();
    let tx = if matches!(id, "1532:007A" | "1532:007B") {
        255
    } else {
        31
    };
    let mut get = |class, cmd, len| {
        let mut p = [0; 91];
        p[2] = tx;
        p[6..9].copy_from_slice(&[len, class, cmd]);
        p[89] = checksum(&p);
        let r = exchange(p)?;
        (r[0] == 0
            && r[1] == 2
            && r[2] == tx
            && r[3..6] == [0; 3]
            && (r[6] == len || (cmd == 192 && r[6] == 2))
            && r[7..9] == p[7..9]
            && r[89] == checksum(&r)
            && r[90] == 0)
            .then_some(r)
    };
    if id != "1532:00B2" {
        if let Some(p) = get(7, 128, 2) {
            out.battery = Some(format!("{}%", (u16::from(p[10]) * 100 + 127) / 255))
        }
    }
    if let Some(p) = get(4, 133, 7) {
        let y = u16::from_be_bytes([p[12], p[13]]);
        if y != 0 {
            out.dpi(u16::from_be_bytes([p[10], p[11]]), y)
        }
    }
    out.hz = if matches!(
        id,
        "1532:00C1" | "1532:00B2" | "1532:00C3" | "1532:00BE" | "1532:00BF"
    ) {
        get(0, 192, 1).and_then(|p| match p[10] {
            n @ (1 | 2 | 4 | 8 | 16 | 64) => Some(8000 / n as u16),
            _ => None,
        })
    } else {
        get(0, 133, 1).and_then(|p| match p[9] {
            n @ (1 | 2 | 8) => Some(1000 / n as u16),
            _ => None,
        })
    };
    out
}
#[cfg(test)]
fn reply(mut p: Packet) -> Packet {
    assert_eq!(p[1], 0);
    assert_eq!(p[89], checksum(&p));
    assert_eq!(p[9..89], [0; 80]);
    match &p[6..9] {
        [2, 7, 128] => p[10] = 128,
        [7, 4, 133] => p[10..14].copy_from_slice(&[6, 64, 3, 32]),
        [1, 0, 133] => p[9] = 1,
        [1, 0, 192] => p[10] = 2,
        _ => panic!(),
    }
    p[1] = 2;
    p[89] = checksum(&p);
    p
}
#[test]
fn getters() {
    assert_eq!(
        read("1532:007A", |p| {
            assert_eq!(p[2], 255);
            Some(reply(p))
        })
        .parts(),
        ["50%", "1600/800 DPI", "1000 Hz"]
    );
    assert_eq!(
        read("1532:00B2", |p| {
            assert_eq!(p[2], 31);
            assert_ne!(p[7], 7);
            Some(reply(p))
        })
        .parts(),
        ["1600/800 DPI", "4000 Hz"]
    );
    for i in [0, 1, 2, 6, 7, 8, 89] {
        assert!(read("1532:007B", |p| {
            let mut r = reply(p);
            r[i] ^= 1;
            Some(r)
        })
        .parts()
        .is_empty())
    }
}
