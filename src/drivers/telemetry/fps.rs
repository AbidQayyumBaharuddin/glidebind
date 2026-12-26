// SPDX-License-Identifier: AGPL-3.0-only
//! Fixed status queries only. See docs/compatibility.md for per-family evidence.
use super::{transfer, Readings, HANDLE, HIDP_CAPS};
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Protocol {
    Steel(u8),
    Compx,
    Bit { cable: bool },
    Beken,
}
use Protocol::*;
pub(super) fn protocol(id: &str) -> Option<Protocol> {
    Some(match id {
        "1038:1838" | "1038:1878" | "1038:1852" | "1038:185C" | "1038:1860" | "1038:1858"
        | "1038:1874" | "1038:1840" | "1038:1848" => Steel(0xd2),
        "1038:183A" | "1038:187A" | "1038:1854" | "1038:185E" | "1038:1862" | "1038:185A"
        | "1038:1876" | "1038:1842" | "1038:184A" => Steel(0x92),
        "1038:1830" | "1038:1872" => Steel(0xaa),
        "1038:1870" | "1038:1836" | "1038:1850" | "1038:183C" | "1038:183E" => Steel(0xab),
        "3554:F58A" | "3554:F58C" | "3554:F58E" | "3554:F58F" | "3554:F505" | "373B:1272"
        | "373B:1085" | "373B:11FE" | "373B:101B" | "3554:F50D" | "3554:F510" | "3554:F50F" => {
            Compx
        }
        "373B:1154" | "373B:124F" | "373B:1155" | "373B:1216" | "373B:133F" | "373B:124C" => Bit {
            cable: id == "373B:1154",
        },
        "1D57:FA60" | "1D57:FA65" => Beken,
        _ => return None,
    })
}
impl Protocol {
    pub(super) fn accepts(self, path: &str, c: &HIDP_CAPS) -> bool {
        let (page, usage, input, output) = (
            c.UsagePage,
            c.Usage,
            c.InputReportByteLength,
            c.OutputReportByteLength,
        );
        match self {
            Steel(_) => {
                (path.contains("&mi_03&") || path.contains("&mi_03#"))
                    && page >= 0xff00
                    && (4..=65).contains(&input)
                    && (3..=65).contains(&output)
            }
            Compx => (page, usage, input, output) == (0xff02, 2, 17, 17),
            Bit { .. } => (page, usage, input, output) == (0xff05, 1, 64, 64),
            Beken => page == 10 && input == 5,
        }
    }
    fn request(self) -> Option<Vec<u8>> {
        match self {
            Beken => None,
            Steel(0xaa) => Some(vec![0, 0xaa, 1]),
            Steel(cmd) => Some(vec![0, cmd]),
            Compx => {
                let mut p = vec![0; 17];
                p[0] = 8;
                p[1] = 4;
                p[16] = 0x49;
                Some(p)
            }
            Bit { cable } => Some(vec![8, 0x7d, 0x72, 2, 0, u8::from(!cable), 7, 1]),
        }
    }
    fn decode(self, r: &[u8]) -> Option<Readings> {
        let mut data = Readings::default();
        let level = match (self, r) {
            (Steel(0xab), [0, 0xab, n @ 1..=4, ..]) => {
                data.hz = Some(1000 >> (*n - 1));
                return Some(data);
            }
            (Steel(0xaa), [0, n, _, 0..=1, ..]) => *n,
            (Steel(cmd @ (0xd2 | 0x92)), [0, echo, n, ..])
                if *echo == cmd && (1..=21).contains(&(n & 127)) =>
            {
                ((n & 127) - 1) * 5
            }
            (Compx, [8, 4, 0, 0, 0, 1..=10, n, ..])
                if r.len() == 17 && r.iter().fold(0u8, |a, b| a.wrapping_add(*b)) == 0x55 =>
            {
                *n
            }
            (Bit { .. }, [8, 0x72, 0, _, _, 7, 1, n, ..]) if r.len() == 64 => *n,
            (Beken, [3, model, 0x40 | 0x41 | 0x43, state, n]) => {
                data.model = Some(match model {
                    0x4d => "Attack Shark X3",
                    0x4e => "Attack Shark X3 Max",
                    1 => "Attack Shark X3 Pro",
                    0x55 => "Attack Shark X11",
                    7 => "Attack Shark X11 SE",
                    8 => "Attack Shark X8 Pro",
                    0xe5 => "Attack Shark V3 Pro",
                    0x0e => "Attack Shark G3 Pro",
                    0xb1 => "Attack Shark X1",
                    0x10 => "Attack Shark X6 / R1",
                    _ => return None,
                });
                if *n == 0 && (*state == 1 || *model == 0x10) {
                    return None;
                }
                if *model == 0x10 {
                    n.checked_mul(10)?
                } else if *state == 1 {
                    *n
                } else if matches!(state, 2 | 3) {
                    data.battery = Some("External power".into());
                    return Some(data);
                } else {
                    return None;
                }
            }
            _ => return None,
        };
        if level > 100 {
            return None;
        }
        data.battery = Some(format!("{level}%"));
        Some(data)
    }
    pub(super) unsafe fn read(self, h: HANDLE, c: &HIDP_CAPS) -> Option<Readings> {
        if let Some(mut p) = self.request() {
            p.resize(c.OutputReportByteLength as usize, 0);
            transfer(h, &mut p, true, 350)?;
        }
        let mut packet = vec![0; c.InputReportByteLength as usize];
        let mut previous = None;
        let start = std::time::Instant::now();
        let budget = if self == Beken { 4800 } else { 650 };
        for _ in 0..32 {
            let left = budget as i64 - start.elapsed().as_millis() as i64;
            if left <= 0 {
                return None;
            }
            transfer(h, &mut packet, false, left as u32)?;
            if let Some(data) = self.decode(&packet) {
                if self != Beken || previous.as_ref() == Some(&packet) {
                    return Some(data);
                }
                previous = Some(packet.clone());
            } else {
                previous = None
            }
        }
        None
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn steel() {
        assert_eq!(Steel(0xab).decode(&[0, 0xab, 4]).unwrap().hz, Some(125));
        assert!(Steel(0xab).decode(&[0, 0xab, 0]).is_none());
        assert_eq!(
            Steel(0xd2).decode(&[0, 0xd2, 0x91]).unwrap().parts(),
            ["80%"]
        );
        assert!(Steel(0xd2).decode(&[0, 0x92, 17]).is_none());
        assert!(Steel(0x92).decode(&[0, 0x92, 0xff]).is_none());
        assert_eq!(Steel(0xaa).decode(&[0, 76, 0, 0]).unwrap().parts(), ["76%"]);
    }
    #[test]
    fn compx_and_bit() {
        let mut p = Compx.request().unwrap();
        p[5] = 2;
        p[6] = 54;
        p[16] -= 56;
        assert_eq!(Compx.decode(&p).unwrap().parts(), ["54%"]);
        p[6] += 1;
        assert!(Compx.decode(&p).is_none());
        let bit = protocol("373B:1216").unwrap();
        let mut r = [0; 64];
        r[..8].copy_from_slice(&[8, 114, 0, 0, 1, 7, 1, 80]);
        assert_eq!(bit.decode(&r).unwrap().parts(), ["80%"]);
        r[5] = 8;
        assert!(bit.decode(&r).is_none());
    }
    #[test]
    fn shared() {
        assert!(Beken.request().is_none());
        assert_eq!(
            Beken.decode(&[3, 0x4d, 64, 1, 60]).unwrap().model,
            Some("Attack Shark X3")
        );
        assert!(Beken.decode(&[3, 0xff, 64, 1, 80]).is_none());
        assert!(Beken.decode(&[3, 0x4e, 64, 1, 101]).is_none());
        assert_eq!(Beken.decode(&[3, 0x10, 64, 4, 8]).unwrap().parts(), ["80%"]);
    }
}

#[test]
fn interface_and_getter_boundaries() {
    let mut caps: HIDP_CAPS = unsafe { std::mem::zeroed() };
    caps.UsagePage = 0xff00;
    caps.InputReportByteLength = 65;
    caps.OutputReportByteLength = 65;
    assert!(Steel(0xab).accepts("#vid_1038&pid_1870&mi_03#", &caps));
    assert!(!Steel(0xab).accepts("&mi_02#", &caps));
    caps.UsagePage = 1;
    assert!(!Steel(0xab).accepts("&mi_03#", &caps));
    assert_eq!(
        protocol("373B:1154").unwrap().request().unwrap(),
        [8, 125, 114, 2, 0, 0, 7, 1]
    );
    assert!(Beken.decode(&[3, 0x4d, 64, 1, 0]).is_none());
    for (id, _) in super::super::catalog::FPS {
        if let Some(p) = protocol(id) {
            assert!(p.decode(&[]).is_none());
            if let Some(buf) = p.request() {
                assert!(matches!(
                    buf.as_slice(),
                    [0, 0xaa, 1]
                        | [0, 0xab | 0xd2 | 0x92]
                        | [8, 4, ..]
                        | [8, 125, 114, 2, 0, 0..=1, 7, 1]
                ))
            }
        }
    }
}
