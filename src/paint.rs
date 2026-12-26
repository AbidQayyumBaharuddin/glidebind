// SPDX-License-Identifier: AGPL-3.0-only
use crate::{
    layout::{track_position, LED},
    layout::{Action, Layout},
    wide,
};
use std::{
    mem::{size_of, zeroed},
    ptr::null_mut,
};
use windows_sys::Win32::UI::WindowsAndMessaging::GetClientRect;
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{Gdi::*, GdiPlus::*},
};
pub fn ink(rgb: u32) -> u32 {
    let channel = |shift: u32| {
        let v = ((rgb >> shift) & 255) as f64 / 255.;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    if 0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0) > 0.179 {
        0xff000000
    } else {
        0xffffffff
    }
}
pub fn swap(c: u32) -> u32 {
    (c & 255) << 16 | (c & 65280) | (c >> 16) & 255
}
#[derive(Default, Clone, Copy)]
pub struct Style {
    pub light: bool,
    pub accent: u32,
    pub theme: u32,
    pub custom: bool,
    pub glass: bool,
}
pub struct Renderer(usize);
impl Renderer {
    pub fn init() -> Option<Self> {
        unsafe {
            let mut token = 0;
            let input = GdiplusStartupInput {
                GdiplusVersion: 1,
                SuppressExternalCodecs: 1,
                ..zeroed()
            };
            (GdiplusStartup(&mut token, &input, null_mut()) == 0).then_some(Self(token))
        }
    }
}
impl Drop for Renderer {
    fn drop(&mut self) {
        unsafe {
            GdiplusShutdown(self.0);
        }
    }
}
fn rect(x: f32, y: f32, w: f32, h: f32) -> RectF {
    RectF {
        X: x,
        Y: y,
        Width: w,
        Height: h,
    }
}
struct Canvas(*mut GpGraphics);
impl Canvas {
    unsafe fn text(&self, r: RectF, s: &str, color: u32, size: f32, semi: bool, align: i32) {
        if s.is_empty() {
            return;
        }
        let mut family = null_mut();
        let mut font = null_mut();
        let mut fmt = null_mut();
        let mut fill = null_mut();
        GdipCreateFontFamilyFromName(
            wide(
                if matches!(s.chars().next(), Some('\u{e000}'..='\u{f8ff}')) {
                    "Segoe MDL2 Assets"
                } else if semi {
                    "Segoe UI Semibold"
                } else {
                    "Segoe UI"
                },
            )
            .as_ptr(),
            null_mut(),
            &mut family,
        );
        GdipCreateFont(family, size, 0, UnitPixel, &mut font);
        GdipCreateStringFormat(4096, 0, &mut fmt);
        GdipSetStringFormatAlign(fmt, align);
        GdipSetStringFormatLineAlign(fmt, 1);
        GdipSetStringFormatTrimming(fmt, 3);
        GdipCreateSolidFill(color, &mut fill);
        GdipDrawString(self.0, wide(s).as_ptr(), -1, font, &r, fmt, fill.cast());
        GdipDeleteBrush(fill.cast());
        GdipDeleteFont(font);
        GdipDeleteFontFamily(family);
        GdipDeleteStringFormat(fmt);
    }
    unsafe fn tile(&self, r: RectF, fill: u32, line: u32, width: f32) {
        let mut path = null_mut();
        GdipCreatePath(0, &mut path);
        for (x, y, a) in [
            (0., 0., 180.),
            (r.Width - 16., 0., 270.),
            (r.Width - 16., r.Height - 16., 0.),
            (0., r.Height - 16., 90.),
        ] {
            GdipAddPathArc(path, r.X + x, r.Y + y, 16., 16., a, 90.);
        }
        GdipClosePathFigure(path);
        let mut brush = null_mut();
        GdipCreateSolidFill(fill, &mut brush);
        GdipFillPath(self.0, brush.cast(), path);
        GdipDeleteBrush(brush.cast());
        let mut pen = null_mut();
        GdipCreatePen1(line, width, UnitPixel, &mut pen);
        GdipDrawPath(self.0, pen, path);
        GdipDeletePen(pen);
        GdipDeletePath(path);
    }
    unsafe fn dot(&self, x: f32, y: f32, w: f32, h: f32, c: u32, edge: u32) {
        let mut brush = null_mut();
        GdipCreateSolidFill(c, &mut brush);
        GdipFillEllipse(self.0, brush.cast(), x, y, w, h);
        GdipDeleteBrush(brush.cast());
        let mut pen = null_mut();
        GdipCreatePen1(edge, 0.7, UnitPixel, &mut pen);
        GdipDrawEllipse(self.0, pen, x, y, w, h);
        GdipDeletePen(pen);
    }
}
pub struct Frame<'a> {
    pub layout: &'a Layout,
    pub style: Style,
    pub scale: f32,
    pub scroll: f32,
    pub hover: Option<usize>,
    pub focus: Option<usize>,
}
impl Renderer {
    // GDI+ borrows the premultiplied pixel buffer until the bitmap is disposed.
    pub unsafe fn draw(&self, hwnd: HWND, frame: Frame) {
        let Frame {
            layout,
            style: s,
            scale,
            scroll,
            hover,
            focus,
        } = frame;
        let mut bounds = zeroed();
        GetClientRect(hwnd, &mut bounds);
        let (w, h) = (bounds.right, bounds.bottom);
        if w <= 0 || h <= 0 || w > 8192 || h > 8192 {
            return;
        }
        let mut pixels = vec![0u32; (w * h) as usize];
        let mut bitmap = null_mut();
        if GdipCreateBitmapFromScan0(
            w,
            h,
            4 * w,
            0x000e200b,
            pixels.as_mut_ptr().cast(),
            &mut bitmap,
        ) != 0
        {
            return;
        }
        let mut g = null_mut();
        if GdipGetImageGraphicsContext(bitmap.cast(), &mut g) != 0 {
            GdipDisposeImage(bitmap.cast());
            return;
        }
        let c = Canvas(g);
        let fg = if s.light { 0xff181818 } else { 0xfffafafa };
        let dim = if s.light { 0xff505050 } else { 0xffe2e2e2 };
        GdipGraphicsClear(
            g,
            match (s.light, s.glass) {
                (true, true) => 0x20ffffff,
                (false, true) => 0x17101010,
                (true, false) => 0xfff5f5f5,
                _ => 0xff202020,
            },
        );
        GdipSetSmoothingMode(g, 4);
        GdipSetTextRenderingHint(g, 3);
        GdipScaleWorldTransform(g, scale, scale, 0);
        let available = h as f32 / scale;
        for (i, item) in layout.items.iter().enumerate() {
            let y = item.y - scroll;
            if y + item.h < 0. || y > available {
                continue;
            }
            let mut r = rect(item.x, y, item.w, item.h);
            match item.kind {
                5 => {
                    if hover == Some(i) || focus == Some(i) {
                        c.tile(
                            r,
                            if s.light { 0x14000000 } else { 0x22ffffff },
                            if focus == Some(i) { fg } else { 0 },
                            scale,
                        );
                    }
                    let glyph = match item.action {
                        Action::Refresh => "\u{e72c}",
                        Action::Page(1) => "\u{e713}",
                        Action::Page(_) => "\u{e72b}",
                        _ => "\u{e8bb}",
                    };
                    c.text(r, glyph, fg, 14., false, 1);
                }
                6 => {
                    let v = item.text.parse::<u16>().unwrap_or_default();
                    let start = r.X + 10.;
                    let end = start + 130.;
                    let thumb = start + 130. * track_position(v);
                    let mut p = null_mut();
                    GdipCreatePen1(0x66888888, 3., UnitPixel, &mut p);
                    GdipDrawLine(g, p, start, y + 18., end, y + 18.);
                    GdipDeletePen(p);
                    for step in [200, 1200, 2200, 3200, 4200, 10000, 20000, 30000, 42000] {
                        c.dot(
                            start + 130. * track_position(step) - 1.5,
                            y + 16.5,
                            3.,
                            3.,
                            dim,
                            0,
                        );
                    }
                    c.dot(thumb - 6., y + 12., 12., 12., s.accent, fg);
                    if focus == Some(i) || hover == Some(i) {
                        c.tile(r, 0, fg, scale);
                    }
                    c.text(rect(end + 6., y, 64., 36.), &item.text, fg, 13., true, 1);
                }
                0 | 10..=15 => {
                    let text = if item.selected { ink(s.accent) } else { fg };
                    let fill = if item.selected {
                        s.accent
                    } else if s.light {
                        0xbcffffff
                    } else {
                        0x364d4d4d
                    };
                    let edge = if focus == Some(i) {
                        fg
                    } else {
                        (if hover == Some(i) {
                            0x69000000
                        } else {
                            0x20000000
                        }) | if s.light { 0 } else { 0xffffff }
                    };
                    c.tile(
                        r,
                        fill,
                        edge,
                        if focus == Some(i) { 2. * scale } else { scale },
                    );
                    if let n @ 10..=15 = item.kind {
                        c.dot(
                            r.X + (r.Width - 8. * item.text.len() as f32 - 18.) / 2.,
                            y + 13.,
                            10.,
                            10.,
                            LED[(n - 10) as usize].0,
                            text,
                        );
                        r.X += 17.;
                        r.Width -= 17.;
                    }
                    c.text(r, &item.text, text, 13., true, 1);
                }
                4 => {
                    let mut p = null_mut();
                    GdipCreatePen1(0x408c8c8c, 1., UnitPixel, &mut p);
                    GdipDrawLine(g, p, 21., y, 365., y);
                    GdipDeletePen(p);
                }
                _ => {
                    if item.kind == 2 {
                        c.tile(rect(25., y + 1., 18., 24.), 0, fg, 1.5 * scale);
                        let mut p = null_mut();
                        GdipCreatePen1(fg, 1.5 * scale, UnitPixel, &mut p);
                        GdipDrawLine(g, p, 34., y + 1., 34., y + 13.);
                        GdipDrawLine(g, p, 25., y + 13., 43., y + 13.);
                        GdipDeletePen(p);
                        c.dot(31.5, y + 5., 5., 7., s.accent, 0);
                        r.X += 29.;
                        r.Width -= 29.;
                    }
                    let tip = hover
                        .or(focus)
                        .and_then(|i| layout.items.get(i))
                        .filter(|it| it.kind == 5 && item.kind == 3);
                    let mut label = r;
                    if item.kind == 3 {
                        label.Width -= 112.;
                    }
                    c.text(
                        label,
                        tip.map_or(&item.text, |it| &it.text),
                        if matches!(item.kind, 3 | 7) { dim } else { fg },
                        match item.kind {
                            2 => 21.,
                            3 | 7 => 12.,
                            _ => 14.,
                        },
                        item.kind == 2,
                        0,
                    );
                    let hint = hover
                        .or(focus)
                        .and_then(|i| layout.items.get(i))
                        .filter(|it| (10..=15).contains(&it.kind))
                        .map(|it| {
                            format!(
                                "{} LED  /  Stage {}",
                                LED[(it.kind - 10) as usize].1,
                                it.kind - 9
                            )
                        });
                    c.text(
                        r,
                        if item.text == "Sensitivity" {
                            hint.as_deref().unwrap_or(&item.right)
                        } else {
                            &item.right
                        },
                        dim,
                        13.,
                        false,
                        2,
                    );
                }
            }
        }
        if layout.h > available + 1. {
            let mut b = null_mut();
            GdipCreateSolidFill(0xcc888888, &mut b);
            GdipFillRectangle(
                g,
                b.cast(),
                381.,
                12. + scroll * (available - 54.) / (layout.h - available),
                2.,
                30.,
            );
            GdipDeleteBrush(b.cast());
        }
        GdipDeleteGraphics(g);
        GdipDisposeImage(bitmap.cast());
        let dc = GetDC(hwnd);
        let mut bmi: BITMAPINFO = zeroed();
        bmi.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            ..zeroed()
        };
        SetDIBitsToDevice(
            dc,
            0,
            0,
            w as u32,
            h as u32,
            0,
            0,
            0,
            h as u32,
            pixels.as_ptr().cast(),
            &bmi,
            DIB_RGB_COLORS,
        );
        ReleaseDC(hwnd, dc);
    }
}
