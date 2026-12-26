// SPDX-License-Identifier: AGPL-3.0-only
//! Exact collection matches and fixed read requests. No configuration entry points.
use super::{
    open, transfer, Handle, HidD_GetFeature, HidD_SetFeature, Readings, GENERIC_READ,
    GENERIC_WRITE, HIDP_CAPS,
};
use std::time::{Duration, Instant};
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Device {
    Pulsar,
    Xm,
    Egg,
    Cw,
    Dw,
    Ulx,
    Slx,
    Haste,
    Dart,
    Haste2,
    Core,
}
use Device::*;
pub(super) fn device(id: &str) -> Option<Device> {
    Some(match id {
        "3554:F507" | "3554:F508" | "3554:F509" => Pulsar,
        "3367:1960" | "3367:1961" => Xm,
        "3367:1970" | "3367:1972" | "3367:1984" | "3367:1968" | "3367:1982" => Egg,
        "04A5:8005" | "04A5:8006" => Cw,
        "04A5:8008" | "04A5:800A" => Dw,
        "361D:0100" => Ulx,
        "361D:0300" | "361D:0301" => Slx,
        "03F0:048E" | "03F0:028E" => Haste,
        "0951:16E1" => Dart,
        "03F0:0F98" | "03F0:0D97" => Haste2,
        "03F0:0AB5" | "03F0:0DA0" => Core,
        _ => return None,
    })
}
impl Device {
    pub(super) fn accepts(self, c: &HIDP_CAPS, reply: bool) -> bool {
        let (p, u, i, o, f) = (
            c.UsagePage,
            c.Usage,
            c.InputReportByteLength,
            c.OutputReportByteLength,
            c.FeatureReportByteLength,
        );
        match self {
            Pulsar => (p, u, i, o) == (0xff02, 2, 17, 17),
            Xm if reply => (p, u, i) == (0xff01, 0, 17),
            Xm => (p, u, f) == (0xff02, 2, 17),
            Egg => p == 0xff01 && u == 2 && matches!(f, 64 | 1041),
            Cw => (p >= 0xff00 || p == 255) && o == 65 && (4..=65).contains(&i),
            Dw if reply => p == 0xff04 && i == 16,
            Dw => p == 0xff03 && o == 16,
            Ulx | Slx => {
                p == 0xff00
                    && (self == Slx || u == 1)
                    && (6..=65).contains(&i)
                    && (4..=65).contains(&o)
            }
            Haste | Dart => (p, u, i, o) == (0xff00, 1, 65, 65),
            Haste2 | Core => matches!((p, u), (0xff00, 1) | (0xff90, 0xff00)) && i == 64 && o == 64,
        }
    }
}
struct Endpoint(Handle, HIDP_CAPS);
fn endpoint(paths: &[String], id: &str, reply: bool) -> Option<Endpoint> {
    let mut matches = paths.iter().filter(|p| {
        crate::platform::device_id(p).as_deref() == Some(id)
            && unsafe { open(p, id, 0, reply) }.is_some()
    });
    let path = matches.next()?;
    if matches.next().is_some() {
        return None;
    }
    let access = if reply {
        GENERIC_READ
    } else {
        GENERIC_READ | GENERIC_WRITE
    };
    let (h, c) = unsafe { open(path, id, access, reply) }?;
    Some(Endpoint(h, c))
}
struct Wire {
    tx: Endpoint,
    rx: Option<Endpoint>,
}
impl Wire {
    fn output(&self, bytes: &[u8]) -> Option<()> {
        let mut buf = vec![0; self.tx.1.OutputReportByteLength as usize];
        buf.get_mut(..bytes.len())?.copy_from_slice(bytes);
        unsafe { transfer(self.tx.0 .0, &mut buf, true, 350) }
    }
    fn input(&self, ms: u32) -> Option<Vec<u8>> {
        let ep = self.rx.as_ref().unwrap_or(&self.tx);
        let mut r = vec![0; ep.1.InputReportByteLength as usize];
        unsafe { transfer(ep.0 .0, &mut r, false, ms) }?;
        Some(r)
    }
    fn ask(&self, q: &[u8], prefix: &[u8]) -> Option<Vec<u8>> {
        if self.rx.is_some() && q.len() == 17 {
            if unsafe { HidD_SetFeature(self.tx.0 .0, q.as_ptr().cast(), 17) } == 0 {
                return None;
            }
        } else {
            self.output(q)?
        }
        let start = Instant::now();
        for _ in 0..32 {
            let remaining = Duration::from_millis(550).checked_sub(start.elapsed())?;
            let r = self.input(remaining.as_millis() as u32)?;
            if r.starts_with(prefix) {
                return Some(r);
            }
        }
        None
    }
    fn egg(&self, configuration: bool) -> Option<Vec<u8>> {
        let n = self.tx.1.FeatureReportByteLength as usize;
        if configuration && n != 1041 {
            return None;
        }
        let mut req = vec![0u8; n];
        req[0] = 0xa1;
        req[1] = if configuration { 0x12 } else { 0xb4 };
        if unsafe { HidD_SetFeature(self.tx.0 .0, req.as_ptr().cast(), n as u32) } == 0 {
            return None;
        }
        std::thread::sleep(Duration::from_millis(if configuration { 360 } else { 150 }));
        let mut r = vec![0u8; n];
        let report = if configuration { 0xa0 } else { 0xa1 };
        r[0] = report;
        if unsafe { HidD_GetFeature(self.tx.0 .0, r.as_mut_ptr().cast(), n as u32) } == 0
            || r[..2] != [report, 1]
        {
            return None;
        }
        // Never retain the rest of a bulk profile.
        r.truncate(72);
        Some(r)
    }
}
fn le(r: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([r[i], r[i + 1]])
}
fn percent(d: &mut Readings, p: u8) {
    if p <= 100 {
        d.battery = Some(format!("{p}%"))
    }
}
fn estimate(d: &mut Readings, mv: u16, curve: &[(u16, u16)]) {
    if !(3000..=4500).contains(&mv) {
        return;
    }
    let mut pct = 0;
    for pair in curve.windows(2) {
        let [(lo, a), (hi, b)] = [pair[0], pair[1]];
        if mv < lo {
            break;
        }
        pct = a + ((mv.min(hi) - lo) * (b - a) + (hi - lo) / 2) / (hi - lo);
    }
    d.battery = Some(format!("~{pct}%"))
}
fn zowie(kind: Device, r: &[u8]) -> Readings {
    let mut d = Readings::default();
    let mv = match (kind, r) {
        (Cw, [0, lo, hi, p, ..]) => {
            let v = u16::from_le_bytes([*lo, *hi]);
            if (3000..=4500).contains(&v) && (1..=100).contains(p) {
                percent(&mut d, *p);
                return d;
            }
            v
        }
        (Dw, [9, hi, lo, _, 0xc8, ..]) => u16::from_be_bytes([*hi, *lo]).saturating_mul(10),
        _ => return d,
    };
    estimate(
        &mut d,
        mv,
        &[
            (3500, 0),
            (3680, 10),
            (3760, 25),
            (3890, 50),
            (4000, 75),
            (4200, 100),
        ],
    );
    d
}
fn egg_settings(d: &mut Readings, r: &[u8]) {
    if r.len() < 71 || r[..2] != [0xa0, 1] {
        return;
    }
    d.hz = match r[21] {
        2 => Some(4000),
        4 => Some(2000),
        8 | 128 => Some(1000),
        64 => Some(125),
        _ => None,
    };
    if r[29] >= 4 {
        return;
    }
    let i = 51 + 5 * r[29] as usize;
    let (x, y) = (le(r, i + 1), le(r, i + 3));
    if (50..=30000).contains(&x) && r[i] <= 1 && (r[i] == 0 || (50..=30000).contains(&y)) {
        d.dpi(x, if r[i] == 1 { y } else { 0 })
    }
}
fn checksum(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0u8, |a, b| a.wrapping_add(*b))
}
#[derive(Clone, Copy)]
enum Block {
    Battery,
    Header,
    Stage(u8),
}
fn packet(block: Block) -> Option<[u8; 17]> {
    let mut p = [0; 17];
    p[0] = 8;
    match block {
        Block::Battery => p[1] = 4,
        Block::Header => {
            p[1] = 8;
            p[5] = 6
        }
        Block::Stage(n) if n < 8 => {
            p[1] = 8;
            p[4] = 12 + n * 4;
            p[5] = 4
        }
        _ => return None,
    }
    p[16] = 0x55u8.wrapping_sub(checksum(&p));
    Some(p)
}
fn compx(
    kind: Device,
    battery_only: bool,
    mut ask: impl FnMut(&[u8], &[u8]) -> Option<Vec<u8>>,
) -> Readings {
    let mut get = |block| {
        let p = packet(block)?;
        let r = ask(&p, &[if kind == Xm { 9 } else { 8 }, p[1], 0, 0, p[4]])?;
        if r.len() != 17
            || checksum(&r) != 0x55
            || !(1..=10).contains(&r[5])
            || (p[1] == 8 && p[5] != r[5])
        {
            return None;
        }
        Some(r)
    };
    let mut d = Readings::default();
    if let Some(p) = get(Block::Battery) {
        percent(&mut d, p[6])
    }
    if battery_only {
        return d;
    }
    let Some(p) = get(Block::Header) else {
        return d;
    };
    if checksum(&p[6..8]) == 85 {
        d.hz = match p[6] {
            n @ (1 | 2 | 4 | 8) => Some(1000 / n as u16),
            n @ (16 | 32 | 64) if kind == Pulsar => Some(n as u16 * 125),
            _ => None,
        };
    }
    if checksum(&p[10..12]) != 85 {
        return d;
    }
    let Some(p) = get(Block::Stage(p[10])) else {
        return d;
    };
    if checksum(&p[6..10]) == 85 {
        if kind == Xm {
            d.dpi((1 + p[6] as u16) * 50, (1 + p[7] as u16) * 50)
        } else if p[6] == p[7] {
            let x = 1 + u16::from_le_bytes([p[6], (p[8] >> 2) & 3]);
            if x <= 520 {
                d.dpi(x * 50, 0)
            }
        }
    }
    d
}
fn hyper_settings(d: &mut Readings, r: &[u8], universal: bool) {
    if universal {
        if r.len() != 64 || r[..2] != [0x33, 2] {
            return;
        }
        d.hz = match r[2] {
            n @ (1 | 2 | 4 | 8 | 16 | 32 | 64) => Some(8000 / n as u16),
            _ => None,
        };
        let stage = r[4];
        if stage >= 5 || r[3] & (1 << stage) == 0 {
            return;
        }
        let code = le(r, 5 + 5 * stage as usize);
        if code < 520 {
            d.dpi((code + 1) * 50, 0)
        }
    } else if r.len() == 65 && r[..4] == [0, 0x53, 0, 0] && r[5] < 5 && r[6] & (1 << r[5]) != 0 {
        let code = le(r, 13 + 2 * r[5] as usize);
        if (2..=160).contains(&code) {
            d.dpi(code * 100, 0)
        }
    }
}
fn hyper(
    mut ask: impl FnMut(&[u8], &[u8]) -> Option<Vec<u8>>,
    kind: Device,
    id: &str,
    battery_only: bool,
) -> Readings {
    let mut d = Readings::default();
    if matches!(kind, Haste2 | Core) {
        if id != "03F0:0D97" && !ask(&[0x52, 1], &[0x53, 1]).is_some_and(|r| r[2] == 1) {
            return d;
        }
        if let Some(r) = ask(&[0x50, 2], &[0x51, 2]) {
            if r[3] <= 2 {
                percent(&mut d, r[2])
            }
        }
        if !battery_only && kind == Haste2 {
            if let Some(r) = ask(&[0x32, 2, 0], &[0x33, 2]) {
                hyper_settings(&mut d, &r, true)
            }
        }
    } else {
        if id != "03F0:048E" && ask(&[0, 0x46], &[0, 0x46, 0, 0, 1, 1]).is_none() {
            return d;
        }
        if let Some(r) = ask(&[0, 0x51], &[0, 0x51, 0, 0]) {
            if r[5] != 0 && r[6] <= 2 {
                percent(&mut d, r[5])
            }
        }
        if !battery_only && kind == Haste {
            if let Some(r) = ask(&[0, 0x53], &[0, 0x53, 0, 0]) {
                hyper_settings(&mut d, &r, false)
            }
            if let Some(r) = ask(&[0, 0x50, 3], &[0, 0x50, 3, 0, 0x31]) {
                if let Some(code @ 0..=3) = r.get(54) {
                    d.hz = Some(125u16 << code)
                }
            }
        }
    }
    d
}
fn final_frame(d: &mut Readings, id: u8, r: &[u8]) {
    if r.len() < 4 || r[0] != id || usize::from(r[1]) != 2 + r[3] as usize {
        return;
    }
    let Some(p) = r.get(4..4 + r[3] as usize) else {
        return;
    };
    match (r[2], p.len()) {
        (16, 2) => {
            let x = le(p, 0);
            if (50..=40000).contains(&x) {
                d.dpi(x, 0)
            }
        }
        (17, 2) => {
            let hz = le(p, 0);
            if matches!(hz, 125 | 250 | 500 | 1000 | 2000 | 4000 | 8000) {
                d.hz = Some(hz)
            }
        }
        (38, 3..) => percent(d, p[0]),
        (5, 2) if d.battery.is_none() => estimate(
            d,
            le(p, 0),
            &[
                (3000, 0),
                (3620, 5),
                (3660, 10),
                (3740, 25),
                (3880, 50),
                (4170, 75),
                (4380, 100),
            ],
        ),
        _ => {}
    }
}
fn finalmouse(w: &Wire, kind: Device) -> Option<Readings> {
    let (out, first) = if kind == Ulx { (4, 21) } else { (1, 57) };
    // Only empty GET frames. The status burst includes configuration and battery.
    for cmd in [first, 96] {
        w.output(&[out, 2, 128 | cmd, 0])?
    }
    let mut d = Readings::default();
    let start = Instant::now();
    for _ in 0..96 {
        if start.elapsed() >= Duration::from_millis(950) {
            break;
        }
        let Some(r) = w.input(if d.battery.is_some() { 100 } else { 400 }) else {
            break;
        };
        final_frame(&mut d, out + 1, &r);
    }
    Some(d)
}
pub(super) fn query(
    paths: &[String],
    id: &str,
    kind: Device,
    battery_only: bool,
) -> Option<Readings> {
    let rx = if matches!(kind, Xm | Dw) {
        Some(endpoint(paths, id, true)?)
    } else {
        None
    };
    let w = Wire {
        tx: endpoint(paths, id, false)?,
        rx,
    };
    Some(match kind {
        Cw => zowie(kind, &w.ask(&[0, 0xa5, 3], &[0])?),
        Dw => zowie(kind, &w.ask(&[8, 0xb4, 0x15], &[9])?),
        Egg => {
            let mut d = Readings::default();
            let b = w.egg(false)?;
            percent(&mut d, b[16]);
            if !battery_only {
                if let Some(r) = w.egg(true) {
                    egg_settings(&mut d, &r)
                }
            }
            d
        }
        Pulsar | Xm => compx(kind, battery_only, |q, p| w.ask(q, p)),
        Haste | Dart | Core | Haste2 => hyper(|q, p| w.ask(q, p), kind, id, battery_only),
        Ulx | Slx => finalmouse(&w, kind)?,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_collection_routes() {
        for (id, _) in super::super::super::catalog::FPS {
            if let Some(k) = device(id) {
                let c: HIDP_CAPS = unsafe { std::mem::zeroed() };
                assert!(!k.accepts(&c, false));
                assert!(device(&format!("{id}1")).is_none());
            }
        }
        let mut c: HIDP_CAPS = unsafe { std::mem::zeroed() };
        c.UsagePage = 0xff03;
        c.OutputReportByteLength = 16;
        assert!(Dw.accepts(&c, false));
        assert!(!Dw.accepts(&c, true));
        c.UsagePage = 0xff04;
        c.InputReportByteLength = 16;
        assert!(Dw.accepts(&c, true));
        assert!(!Dw.accepts(&c, false));
    }
    #[test]
    fn pulsar_and_xm() {
        for kind in [Pulsar, Xm] {
            let mut cmds = vec![];
            let d = compx(kind, false, |q, prefix| {
                assert_eq!(checksum(q), 85);
                cmds.push((q[1], q[4], q[5]));
                let mut r = vec![0; 17];
                r[..5].copy_from_slice(prefix);
                assert_eq!(r[0], if kind == Xm { 9 } else { 8 });
                let data: &[u8] = match (q[1], q[4]) {
                    (4, 0) => &[83, 0],
                    (8, 0) => &[2, 83, 3, 82, 1, 84],
                    (8, 16) => &[31, 31, 0, 23],
                    _ => panic!(),
                };
                r[5] = data.len() as u8;
                r[6..6 + data.len()].copy_from_slice(data);
                r[16] = 85u8.wrapping_sub(checksum(&r));
                Some(r)
            });
            assert_eq!(d.parts(), ["83%", "1600 DPI", "500 Hz"]);
            assert_eq!(cmds, [(4, 0, 0), (8, 0, 6), (8, 16, 4)]);
        }
        assert!(packet(Block::Stage(8)).is_none());
        assert!(compx(Pulsar, false, |_, _| Some(vec![0; 17]))
            .parts()
            .is_empty());
    }
    #[test]
    fn battery_refresh_avoids_profile_requests() {
        compx(Xm, true, |q, _| {
            assert_eq!(q[1], 4);
            None
        });
        let d = hyper(
            |q, _| {
                assert_eq!(q, [0x50, 2]);
                Some(vec![0x51, 2, 56, 1])
            },
            Haste2,
            "03F0:0D97",
            true,
        );
        assert_eq!(d.parts(), ["56%"]);
    }
    #[test]
    fn hyperx_live_and_legacy() {
        let d = hyper(
            |q, _| {
                Some(match q {
                    [82, 1] => vec![83, 1, 1],
                    [80, 2] => vec![81, 2, 72, 0],
                    [50, 2, 0] => {
                        let mut p = vec![0; 64];
                        p[..5].copy_from_slice(&[51, 2, 8, 7, 2]);
                        p[15] = 31;
                        p
                    }
                    _ => panic!(),
                })
            },
            Haste2,
            "03F0:0F98",
            false,
        );
        assert_eq!(d.parts(), ["72%", "1600 DPI", "1000 Hz"]);
        let d = hyper(
            |q, _| {
                let mut p = vec![0; 65];
                match q {
                    [0, 81] => p[5] = 64,
                    [0, 83] => {
                        p[1] = 83;
                        p[5] = 1;
                        p[6] = 3;
                        p[15] = 8
                    }
                    [0, 80, 3] => p[54] = 2,
                    _ => panic!(),
                };
                Some(p)
            },
            Haste,
            "03F0:048E",
            false,
        );
        assert_eq!(d.parts(), ["64%", "800 DPI", "500 Hz"]);
        let mut p = [0; 64];
        p[..5].copy_from_slice(&[51, 2, 0, 1, 255]);
        let mut d = Readings::default();
        hyper_settings(&mut d, &p, true);
        assert!(d.parts().is_empty());
    }
    #[test]
    fn finalmouse_status_burst() {
        for id in [2, 5] {
            let mut d = Readings::default();
            for r in [
                vec![id, 4, 5, 2, 40, 15],
                vec![id, 4, 16, 2, 32, 3],
                vec![id, 4, 17, 2, 0xa0, 15],
                vec![id, 5, 38, 3, 66, 40, 15],
            ] {
                final_frame(&mut d, id, &r)
            }
            assert_eq!(d.parts(), ["66%", "800 DPI", "4000 Hz"]);
        }
        let mut d = Readings::default();
        final_frame(&mut d, 2, &[5, 4, 16, 2, 32, 3]);
        final_frame(&mut d, 2, &[2, 4, 16, 2, 32]);
        assert!(d.parts().is_empty())
    }
    #[test]
    fn zowie_levels() {
        assert_eq!(zowie(Cw, &[0, 40, 15, 64]).parts(), ["64%"]);
        assert_eq!(zowie(Dw, &[9, 1, 133, 0, 200]).parts(), ["~50%"]);
        assert!(zowie(Dw, &[9, 1, 133, 0, 0]).parts().is_empty());
        assert!(zowie(Cw, &[0, 0, 0, 99]).parts().is_empty());
    }
    #[test]
    fn egg_config() {
        let mut r = [0; 72];
        r[..2].copy_from_slice(&[0xa0, 1]);
        r[21] = 2;
        r[29] = 3;
        r[66..71].copy_from_slice(&[1, 32, 3, 64, 6]);
        let mut d = Readings::default();
        egg_settings(&mut d, &r);
        assert_eq!(d.parts(), ["800/1600 DPI", "4000 Hz"]);
        r[1] = 3;
        let mut d = Readings::default();
        egg_settings(&mut d, &r);
        assert!(d.parts().is_empty());
    }
}
