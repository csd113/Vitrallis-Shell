//! Small native icons and the shared System Settings surface; no runtime assets.
use vitrallis_native::theme;
#[path = "system_storage.rs"]
mod storage;
#[path = "system_tor.rs"]
mod tor;
#[path = "system_wireless.rs"]
mod wireless;
use super::{Screen, advance, card, fill, progress, rect, text, text_left};
use crate::{
    layout::{Layout, Rect},
    platform::system::{Power, Status, Wifi},
    settings::{Page, PanelLayout, Settings},
};
use sdl2::{pixels::Color, render::Texture};

pub(super) const ASSETS: [&[u8]; 3] = [
    include_bytes!("../../assets/system/wifi.png"),
    include_bytes!("../../assets/system/sun.png"),
    include_bytes!("../../assets/system/speaker.png"),
];

const INK: Color = theme::TEXT;
const TEXT: Color = theme::TEXT;
const MUTED: Color = theme::MUTED;
const ACCENT: Color = theme::ACCENT;
const AMBER: Color = theme::WARNING;

#[derive(Clone, Copy)]
pub(super) enum Icon {
    Sun,
    Speaker,
    Wifi,
    Bolt,
    Plug,
}
#[allow(
    clippy::arithmetic_side_effects,
    reason = "Fallback icon dimensions are checked as 1..=4096 before multiplication and division; normalized coordinates stay in -16..=15 and translated positions saturate"
)]
fn icon(
    canvas: &mut Screen,
    r: Rect,
    kind: Icon,
    color: Color,
    textures: &[Option<Texture<'_>>],
) -> Result<(), String> {
    let index = match kind {
        Icon::Wifi => Some(0),
        Icon::Sun => Some(1),
        Icon::Speaker => Some(2),
        Icon::Bolt | Icon::Plug => None,
    };
    if let Some(texture) = index
        .and_then(|slot| textures.get(slot))
        .and_then(Option::as_ref)
    {
        return canvas.copy(texture, None, rect(r)?);
    }
    if r.w <= 0_i32 || r.h <= 0_i32 {
        return Ok(());
    }
    if r.w > 4096_i32 || r.h > 4096_i32 {
        return Err("Fallback icon dimensions exceed screen limits".into());
    }
    canvas.set_draw_color(color);
    for y in 0_i32..r.h {
        for x in 0_i32..r.w {
            let dx = x * 32_i32 / r.w - 16_i32;
            let dy = y * 32_i32 / r.h - 16_i32;
            if pixel(kind, dx, dy) {
                canvas.draw_point((r.x.saturating_add(x), r.y.saturating_add(y)))?;
            }
        }
    }
    Ok(())
}
#[allow(
    clippy::arithmetic_side_effects,
    reason = "The input guard bounds x and y to -16_i32..=16_i32; squared distances, absolute values and fixed offsets stay below 1024"
)]
fn pixel(kind: Icon, x: i32, y: i32) -> bool {
    if !(-16_i32..=16_i32).contains(&x) || !(-16_i32..=16_i32).contains(&y) {
        return false;
    }
    let radius = x * x + y * y;
    match kind {
        Icon::Sun => {
            (25..=64).contains(&radius)
                || ((121..=196).contains(&radius)
                    && (x.abs() <= 1 || y.abs() <= 1 || (x.abs() - y.abs()).abs() <= 1))
        }
        Icon::Speaker => {
            ((-13..=-7).contains(&x) && y.abs() <= 5)
                || ((-7..=0).contains(&x) && y.abs() <= x + 11)
                || (x >= 4
                    && ((49..=81).contains(&radius) || (144..=196).contains(&radius))
                    && y.abs() <= x + 2)
        }
        Icon::Wifi => {
            let dy = y - 11;
            let distance = x * x + dy * dy;
            (dy <= -3
                && x.abs() <= -dy * 2
                && ((64..=100).contains(&distance)
                    || (225..=289).contains(&distance)
                    || (441..=529).contains(&distance)))
                || (x * x + (y - 9) * (y - 9) <= 7)
        }
        Icon::Bolt => polygon(x, y),
        Icon::Plug => {
            ((-8..=8).contains(&x) && (-3..=5).contains(&y))
                || ((4..=7).contains(&x.abs()) && (-12..=-3).contains(&y))
                || (x.abs() <= 2 && (5..=12).contains(&y))
        }
    }
}
#[allow(
    clippy::arithmetic_side_effects,
    reason = "The guard bounds the sample to -16_i32..=16_i32 and the six fixed bolt vertices share that range; cross products stay below 2048 and winding within -6..=6"
)]
fn polygon(x: i32, y: i32) -> bool {
    const POINTS: [(i32, i32); 6] = [(6, -14), (-9, 3), (-1, 3), (-5, 14), (10, -5), (2, -5)];
    if !(-16_i32..=16_i32).contains(&x) || !(-16_i32..=16_i32).contains(&y) {
        return false;
    }
    let mut winding = 0_i32;
    for (&(ax, ay), &(bx, by)) in POINTS.iter().zip(POINTS.iter().cycle().skip(1)) {
        let cross = (bx - ax) * (y - ay) - (x - ax) * (by - ay);
        if ay <= y && by > y && cross > 0_i32 {
            winding += 1_i32;
        }
        if ay > y && by <= y && cross < 0_i32 {
            winding -= 1_i32;
        }
    }
    winding != 0
}

/// Left-aligned single-line label. Measurement, padding and the overflow
/// policy come from the shared renderer helpers so every Settings surface
/// shortens long values the same way.
fn label(
    canvas: &mut Screen,
    value: &str,
    bounds: Rect,
    scale: i32,
    color: Color,
) -> Result<(), String> {
    text_left(canvas, value, bounds, scale, color)
}
#[allow(
    clippy::arithmetic_side_effects,
    reason = "Radius is checked as 0..=128, so squared sums stay at most 32768 and negation is safe; translated coordinates use saturation"
)]
fn circle(canvas: &mut Screen, x: i32, y: i32, radius: i32, color: Color) -> Result<(), String> {
    canvas.set_draw_color(color);
    if !(0_i32..=128_i32).contains(&radius) {
        return Err("Circle radius exceeds screen limits".into());
    }
    for dy in -radius..=radius {
        let dx = (0_i32..=radius)
            .take_while(|dx| dx * dx + dy * dy <= radius * radius)
            .last()
            .unwrap_or(0_i32);
        canvas.draw_line(
            (x.saturating_sub(dx), y.saturating_add(dy)),
            (x.saturating_add(dx), y.saturating_add(dy)),
        )?;
    }
    Ok(())
}

pub(super) fn status(
    canvas: &mut Screen,
    layout: &Layout,
    status: &Status,
    preferences: &crate::preferences::Preferences,
    textures: &[Option<Texture<'_>>],
) -> Result<(), String> {
    let scale = layout.text_scale;
    let clock = preferences.clock(status.clock.as_deref());
    let clock_width = i32::try_from(clock.len())
        .map_err(|error| format!("clock length: {error}"))?
        .saturating_mul(advance(scale));
    // Fixed slots from the right edge: battery, charge marker, radio mark, clock.
    let width = 128_i32.saturating_mul(scale).saturating_add(clock_width);
    let x = i32::from(layout.width)
        .saturating_sub(layout.title.x)
        .saturating_sub(width);
    label(
        canvas,
        &status
            .ip
            .map_or_else(|| "IP --".into(), |ip| format!("IP {ip}")),
        Rect {
            x: layout.title.x,
            y: layout.title.h / 2,
            w: x.saturating_sub(layout.title.x)
                .saturating_sub(8_i32.saturating_mul(scale)),
            h: layout.title.h / 2,
        },
        scale,
        MUTED,
    )?;
    let y = layout.title.h.saturating_mul(3_i32) / 4_i32;
    battery(canvas, status, x, y, scale)?;
    if let Some((kind, color)) = power_icon(status) {
        icon(
            canvas,
            status_icon(x, y, scale, 67, 16),
            kind,
            color,
            textures,
        )?;
    }
    if status.saver.enabled {
        saver_mark(canvas, status_icon(x, y, scale, 83, 11), scale)?;
    }
    let wifi = Rect {
        x: x.saturating_add(94_i32.saturating_mul(scale)),
        y: y.saturating_sub(8_i32.saturating_mul(scale)),
        w: 18_i32.saturating_mul(scale),
        h: 16_i32.saturating_mul(scale),
    };
    icon(
        canvas,
        wifi,
        Icon::Wifi,
        match status.wifi {
            Some(Wifi::Connected) => ACCENT,
            Some(Wifi::Connecting) => AMBER,
            _ => MUTED,
        },
        textures,
    )?;
    if matches!(status.wifi, None | Some(Wifi::Off | Wifi::Disconnected)) {
        canvas.set_draw_color(MUTED);
        canvas.draw_line(
            (wifi.x, wifi.y.saturating_add(wifi.h)),
            (wifi.x.saturating_add(wifi.w), wifi.y),
        )?;
    }
    label(
        canvas,
        &clock,
        Rect {
            x: x.saturating_add(128_i32.saturating_mul(scale)),
            y: y.saturating_sub(6_i32.saturating_mul(scale)),
            w: clock_width,
            h: 12_i32.saturating_mul(scale),
        },
        scale,
        INK,
    )
}

fn power_icon(status: &Status) -> Option<(Icon, Color)> {
    if status.charging == Some(true) {
        Some((Icon::Bolt, ACCENT))
    } else if status.external_power == Some(true) {
        Some((Icon::Plug, MUTED))
    } else {
        None
    }
}

fn saver_mark(canvas: &mut Screen, bounds: Rect, scale: i32) -> Result<(), String> {
    const LEAF: [&[u8; 11]; 11] = [
        b".......###.",
        b".....#####.",
        b"....######.",
        b"...#####.#.",
        b"..####.###.",
        b"..###.####.",
        b"..##.####..",
        b"..#.####...",
        b".######....",
        b".#.###.....",
        b"#..........",
    ];
    canvas.set_draw_color(ACCENT);
    let top = bounds.y.saturating_add(2_i32.saturating_mul(scale));
    for (line, mask) in (0_i32..).zip(LEAF) {
        for (column, &digit) in (0_i32..).zip(mask) {
            if digit == b'#' {
                canvas.fill_rect(rect(Rect {
                    x: bounds.x.saturating_add(column.saturating_mul(scale)),
                    y: top.saturating_add(line.saturating_mul(scale)),
                    w: scale,
                    h: scale,
                })?)?;
            }
        }
    }
    Ok(())
}

const fn status_icon(x: i32, y: i32, scale: i32, offset: i32, width: i32) -> Rect {
    Rect {
        x: x.saturating_add(offset.saturating_mul(scale)),
        y: y.saturating_sub(8_i32.saturating_mul(scale)),
        w: width.saturating_mul(scale),
        h: 16_i32.saturating_mul(scale),
    }
}

fn battery(canvas: &mut Screen, status: &Status, x: i32, y: i32, scale: i32) -> Result<(), String> {
    let battery = Rect {
        x,
        y: y.saturating_sub(6_i32.saturating_mul(scale)),
        w: 25_i32.saturating_mul(scale),
        h: 12_i32.saturating_mul(scale),
    };
    let color = if status.battery.is_some_and(|p| p.value() <= 15) {
        AMBER
    } else {
        ACCENT
    };
    canvas.set_draw_color(if status.battery.is_some() {
        color
    } else {
        MUTED
    });
    canvas.draw_rect(rect(battery)?)?;
    fill(
        canvas,
        Rect {
            x: x.saturating_add(battery.w),
            y: y.saturating_sub(2_i32.saturating_mul(scale)),
            w: 2_i32.saturating_mul(scale),
            h: 4_i32.saturating_mul(scale),
        },
        MUTED,
    )?;
    if let Some(value) = status.battery {
        let w = battery
            .w
            .saturating_sub(4_i32.saturating_mul(scale))
            .saturating_mul(i32::from(value.value()))
            / 100_i32;
        if w > 0_i32 {
            fill(
                canvas,
                Rect {
                    x: x.saturating_add(2_i32.saturating_mul(scale)),
                    y: battery.y.saturating_add(2_i32.saturating_mul(scale)),
                    w,
                    h: battery.h.saturating_sub(4_i32.saturating_mul(scale)),
                },
                color,
            )?;
        }
    }
    let percent = status
        .battery
        .map_or_else(|| "--".into(), |p| format!("{}%", p.value()));
    label(
        canvas,
        &percent,
        Rect {
            x: x.saturating_add(34_i32.saturating_mul(scale)),
            y: y.saturating_sub(6_i32.saturating_mul(scale)),
            w: 32_i32.saturating_mul(scale),
            h: 12_i32.saturating_mul(scale),
        },
        scale,
        INK,
    )?;
    Ok(())
}

pub(super) fn panel(
    canvas: &mut Screen,
    layout: &Layout,
    settings: &Settings,
    textures: &[Option<Texture<'_>>],
) -> Result<(), String> {
    if settings.confirmation.is_some() {
        return confirmation(canvas, layout, settings, &PanelLayout::new(layout));
    }
    match settings.page {
        Page::Tor | Page::TorDetails => return tor::panel(canvas, layout, settings),
        Page::Applications => return preferences_panel(canvas, layout, settings),
        Page::KeepRunning => return checklist_panel(canvas, layout, settings),
        Page::Wireless => return wireless::panel(canvas, layout, settings),
        Page::Storage => return storage::panel(canvas, layout, settings),
        Page::Updates => return update_panel(canvas, layout, settings),
        Page::Display => return display_panel(canvas, layout, settings, textures),
        Page::DateTime => return datetime_panel(canvas, layout, settings),
        Page::Power => return saver_panel(canvas, layout, settings),
        Page::Device => return device_panel(canvas, layout, settings, textures),
        Page::HomeTitle => return home_title_panel(canvas, layout, settings),
        Page::About => return about_panel(canvas, layout, settings),
        Page::Timezones => return zones_panel(canvas, layout, settings),
        Page::Home => (),
    }
    home_panel(canvas, layout, settings)
}

/// The overview uses simple category labels and one summary for the focused item.
fn home_panel(canvas: &mut Screen, layout: &Layout, settings: &Settings) -> Result<(), String> {
    let rows = settings.home_rows();
    for (index, ((bounds, (title, _)), description)) in PanelLayout::home(layout)
        .into_iter()
        .zip(&rows)
        .zip(crate::settings::HOME_DESCRIPTIONS)
        .enumerate()
    {
        card(canvas, bounds, settings.selected == index)?;
        let content = Rect {
            x: bounds.x.saturating_add(8_i32),
            w: bounds.w.saturating_sub(16_i32),
            ..bounds
        };
        let line = 8_i32.saturating_mul(layout.text_scale);
        if bounds.h < line.saturating_mul(2_i32).saturating_add(4_i32)
            || content.w < 21_i32.saturating_mul(line)
        {
            label(canvas, title, content, layout.text_scale, TEXT)?;
            continue;
        }
        let half = bounds.h / 2_i32;
        label(
            canvas,
            title,
            Rect { h: half, ..content },
            layout.text_scale,
            TEXT,
        )?;
        label(
            canvas,
            description,
            Rect {
                y: content.y.saturating_add(half),
                h: bounds.h.saturating_sub(half),
                ..content
            },
            layout.text_scale,
            MUTED,
        )?;
    }
    let summary = if settings.message.is_empty() {
        rows.get(settings.selected)
            .map_or("", |(_, detail)| detail.as_str())
    } else {
        &settings.message
    };
    text(
        canvas,
        summary,
        Rect {
            y: layout
                .footer
                .y
                .saturating_sub(12_i32.saturating_mul(layout.text_scale)),
            h: 12_i32.saturating_mul(layout.text_scale),
            ..layout.footer
        },
        layout.text_scale,
        MUTED,
    )?;
    for (position, (bounds, (index, title))) in PanelLayout::home_footer(layout)
        .into_iter()
        .zip(Settings::home_footer_controls())
        .enumerate()
    {
        card(canvas, bounds, settings.selected == index)?;
        text(
            canvas,
            title,
            bounds,
            layout.text_scale,
            if position < 2 {
                ACCENT
            } else if settings.status.power_controls && !settings.pending {
                AMBER
            } else {
                theme::DISABLED
            },
        )?;
    }
    Ok(())
}

pub(super) fn saver_prompt(
    canvas: &mut Screen,
    layout: &Layout,
    prompt: &crate::saver_prompt::Prompt,
) -> Result<(), String> {
    let frame = crate::saver_prompt::panel(layout);
    let scale = layout.text_scale;
    let padding = 8_i32.saturating_mul(scale);
    canvas.set_draw_color(crate::renderer::theme::BACKGROUND);
    canvas.fill_rect(rect(frame)?)?;
    card(canvas, frame, true)?;
    for (row, line) in ["Battery Saver is on.", &prompt.name, &prompt.readout()]
        .into_iter()
        .enumerate()
    {
        let row_index = i32::try_from(row).unwrap_or(0_i32);
        text(
            canvas,
            line,
            Rect {
                x: frame.x.saturating_add(padding),
                y: frame
                    .y
                    .saturating_add(padding)
                    .saturating_add(row_index.saturating_mul(24_i32.saturating_mul(scale))),
                w: frame.w.saturating_sub(padding.saturating_mul(2_i32)),
                h: 20_i32.saturating_mul(scale),
            },
            scale,
            if row == 0 { AMBER } else { TEXT },
        )?;
    }
    for (index, (bounds, caption)) in crate::saver_prompt::buttons(layout)
        .into_iter()
        .zip(["Return to App", "Close App"])
        .enumerate()
    {
        card(canvas, bounds, prompt.selected == index)?;
        text(
            canvas,
            caption,
            bounds,
            scale,
            if index == 1 && !prompt.can_close() {
                theme::DISABLED
            } else {
                ACCENT
            },
        )?;
    }
    Ok(())
}
fn saver_panel(canvas: &mut Screen, layout: &Layout, settings: &Settings) -> Result<(), String> {
    let status = &settings.status;
    let saver = &status.saver;
    let toggle = if settings.pending {
        "Applying..."
    } else if saver.enabled {
        "On  /  Enter or tap to turn off"
    } else if saver.recovering {
        "Off  /  Enter or tap to retry restore"
    } else if status.power_controls {
        "Off  /  Enter or tap to turn on"
    } else {
        "Unavailable on this platform"
    };
    let charge = status.battery.map_or_else(
        || "Unavailable".into(),
        |pct| {
            let suffix = if status.charging == Some(true) {
                " (charging)"
            } else if status.external_power == Some(true) {
                " (plugged in)"
            } else {
                ""
            };
            format!("{}%{suffix}", pct.value())
        },
    );
    let screen = if saver.screen.is_empty() {
        "No cap"
    } else {
        &saver.screen
    };
    let cpu = if saver.cpu.is_empty() {
        "No cap"
    } else {
        &saver.cpu
    };
    for (index, (bounds, (title, detail))) in PanelLayout::rows(layout, 4)
        .into_iter()
        .zip([
            ("Battery Saver", toggle),
            ("Battery level", charge.as_str()),
            ("Brightness", screen),
            ("CPU maximum", cpu),
        ])
        .enumerate()
    {
        option_row(
            canvas,
            layout,
            bounds,
            title,
            detail,
            index == 0 && settings.selected == 0,
            MUTED,
        )?;
    }
    panel_footer(canvas, layout, settings)
}

/// Shared two-line option row used by every Settings category.
fn option_row(
    canvas: &mut Screen,
    layout: &Layout,
    bounds: Rect,
    title: &str,
    detail: &str,
    selected: bool,
    detail_color: Color,
) -> Result<(), String> {
    card(canvas, bounds, selected)?;
    let content = Rect {
        x: bounds.x.saturating_add(12_i32),
        w: bounds.w.saturating_sub(24_i32),
        ..bounds
    };
    label(
        canvas,
        title,
        Rect {
            h: bounds.h / 2,
            ..content
        },
        layout.text_scale,
        if selected { INK } else { TEXT },
    )?;
    label(
        canvas,
        detail,
        Rect {
            y: bounds.y.saturating_add((bounds.h) / 2_i32),
            h: bounds.h / 2,
            ..content
        },
        layout.text_scale,
        detail_color,
    )
}

/// Display & Sound: the two hardware sliders.
fn display_panel(
    canvas: &mut Screen,
    layout: &Layout,
    settings: &Settings,
    textures: &[Option<Texture<'_>>],
) -> Result<(), String> {
    if settings.confirmation.is_some() {
        return confirmation(canvas, layout, settings, &PanelLayout::new(layout));
    }
    let geometry = PanelLayout::new(layout);
    for index in 0..2 {
        slider(canvas, layout, settings, &geometry, index, textures)?;
    }
    panel_footer(canvas, layout, settings)
}

/// Date & Time: clock format and the time-zone listing.
fn datetime_panel(canvas: &mut Screen, layout: &Layout, settings: &Settings) -> Result<(), String> {
    let rows = PanelLayout::rows(layout, 2);
    let zone = settings
        .status
        .timezone
        .clone()
        .unwrap_or_else(|| "Unavailable".into());
    for (index, bounds) in rows.into_iter().enumerate() {
        let (title, detail, color) = if index == 0 {
            (
                "Clock format",
                if settings.policy.ampm {
                    "< 12 hour >".into()
                } else {
                    "< 24 hour >".into()
                },
                ACCENT,
            )
        } else {
            (
                "Time zone",
                zone.clone(),
                if zone.starts_with("Unavailable") {
                    MUTED
                } else {
                    ACCENT
                },
            )
        };
        option_row(
            canvas,
            layout,
            bounds,
            title,
            &detail,
            settings.selected == index,
            color,
        )?;
    }
    panel_footer(canvas, layout, settings)
}

/// Applications: background lifetime policy and the keep-running list.
fn preferences_panel(
    canvas: &mut Screen,
    layout: &Layout,
    settings: &Settings,
) -> Result<(), String> {
    for (index, (bounds, (title, detail))) in PanelLayout::rows(
        layout,
        i32::try_from(crate::settings::preferences::APP_ROWS).unwrap_or(3_i32),
    )
    .into_iter()
    .zip(settings.preference_rows())
    .enumerate()
    {
        option_row(
            canvas,
            layout,
            bounds,
            &title,
            &detail,
            settings.selected == index,
            if settings.selected == index {
                ACCENT
            } else {
                MUTED
            },
        )?;
    }
    panel_footer(canvas, layout, settings)
}

fn checklist_panel(
    canvas: &mut Screen,
    layout: &Layout,
    settings: &Settings,
) -> Result<(), String> {
    let scale = layout.text_scale;
    let setup = Rect {
        y: layout.title.h,
        h: 20_i32.saturating_mul(scale),
        ..layout.title
    };
    label(
        canvas,
        if settings.policy_apps.is_empty() {
            "No eligible apps"
        } else if settings.policy.background_seconds == 0 {
            "Auto-close is off. Checks are saved."
        } else {
            "Checked apps stay open when you leave."
        },
        setup,
        scale,
        MUTED,
    )?;
    for (index, (bounds, (name, duplicate_id, checked))) in PanelLayout::checklist(layout)
        .into_iter()
        .zip(settings.checklist_rows())
        .enumerate()
    {
        card(canvas, bounds, settings.selected == index)?;
        let marker = 36_i32.saturating_mul(scale);
        text(
            canvas,
            if checked { "[x]" } else { "[ ]" },
            Rect {
                w: marker,
                ..bounds
            },
            scale,
            ACCENT,
        )?;
        let content = Rect {
            x: bounds.x.saturating_add(marker),
            w: bounds.w.saturating_sub(marker).saturating_sub(6),
            ..bounds
        };
        if let Some(id) = duplicate_id {
            let half = content.h / 2_i32;
            label(canvas, name, Rect { h: half, ..content }, scale, INK)?;
            label(
                canvas,
                id,
                Rect {
                    y: content.y.saturating_add(half),
                    h: content.h.saturating_sub(half),
                    ..content
                },
                scale,
                MUTED,
            )?;
        } else {
            label(canvas, name, content, scale, INK)?;
        }
    }
    panel_footer(canvas, layout, settings)
}

/// About: read-only system information, no editable controls.
fn about_panel(canvas: &mut Screen, layout: &Layout, settings: &Settings) -> Result<(), String> {
    let scale = layout.text_scale;
    let inset = 6_i32.saturating_mul(scale);
    let count = 8_i32;
    let height = layout
        .footer
        .y
        .saturating_sub(layout.title.h)
        .saturating_sub(inset.saturating_mul(2))
        / count;
    for (index, (title, value)) in (0_i32..count).zip(about_rows(settings)) {
        let row = Rect {
            x: layout.title.x.saturating_add(inset),
            w: layout.title.w.saturating_sub(inset.saturating_mul(2)),
            y: layout
                .title
                .h
                .saturating_add(inset)
                .saturating_add(height.saturating_mul(index)),
            h: height,
        };
        let split = 112_i32.saturating_mul(scale);
        label(canvas, &title, Rect { w: split, ..row }, scale, MUTED)?;
        label(
            canvas,
            &value,
            Rect {
                x: row.x.saturating_add(split),
                w: row.w.saturating_sub(split),
                ..row
            },
            scale,
            INK,
        )?;
    }
    panel_footer(canvas, layout, settings)
}

/// About values reuse the refreshed device status; nothing is fabricated.
fn about_rows(settings: &Settings) -> Vec<(String, String)> {
    let status = &settings.status;
    vec![
        ("Version".into(), display_version().to_owned()),
        (
            "CPU".into(),
            status
                .hardware
                .cpu
                .clone()
                .unwrap_or_else(|| "Unavailable".into()),
        ),
        (
            "CPU speed".into(),
            status
                .hardware
                .cpu_speed
                .clone()
                .unwrap_or_else(|| "Unavailable".into()),
        ),
        (
            "GPU".into(),
            status
                .hardware
                .gpu
                .clone()
                .or_else(|| settings.active_gpu.clone())
                .unwrap_or_else(|| "Unavailable".into()),
        ),
        (
            "Renderer".into(),
            if settings.renderer.is_empty() {
                "Unavailable".into()
            } else {
                settings.renderer.clone()
            },
        ),
        (
            "Network".into(),
            status.ip.map_or_else(
                || format!("Wi-Fi {}", wifi_label(status.wifi).to_lowercase()),
                |ip| format!("{ip}  Wi-Fi {}", wifi_label(status.wifi).to_lowercase()),
            ),
        ),
        (
            "Battery".into(),
            status.battery.map_or_else(
                || "Unavailable".into(),
                |percent| {
                    format!(
                        "{}{}",
                        percent.value(),
                        if status.charging == Some(true) {
                            "% charging"
                        } else {
                            "%"
                        }
                    )
                },
            ),
        ),
        (
            "Date & time".into(),
            format!(
                "{}  {}",
                settings
                    .status
                    .timezone
                    .clone()
                    .unwrap_or_else(|| "Time zone unavailable".into()),
                settings
                    .status
                    .clock
                    .clone()
                    .unwrap_or_else(|| "--:--".into())
            ),
        ),
    ]
}

/// Time zones remain a bounded, paged selector under Date & Time.
fn zones_panel(canvas: &mut Screen, layout: &Layout, settings: &Settings) -> Result<(), String> {
    let scale = layout.text_scale;
    // The "current" marker owns the right end of the row, so a long zone name
    // is shortened before it instead of growing into the marker, and the marker
    // itself always has room for its whole word.
    let marker = 60_i32.saturating_mul(scale);
    let inset = 12_i32.saturating_mul(scale);
    let gap = 8_i32.saturating_mul(scale);
    for (index, bounds) in PanelLayout::rows(layout, 5).into_iter().enumerate() {
        let Some(zone) = settings
            .status
            .timezones
            .get(settings.zone_start.saturating_add(index))
        else {
            continue;
        };
        card(canvas, bounds, settings.selected == index)?;
        label(
            canvas,
            zone,
            Rect {
                x: bounds.x.saturating_add(inset),
                w: bounds
                    .w
                    .saturating_sub(inset)
                    .saturating_sub(marker)
                    .saturating_sub(gap),
                ..bounds
            },
            scale,
            INK,
        )?;
        if settings.status.timezone.as_ref() == Some(zone) {
            text(
                canvas,
                "current",
                Rect {
                    x: bounds
                        .x
                        .saturating_add(bounds.w)
                        .saturating_sub(marker)
                        .saturating_sub(gap),
                    w: marker,
                    ..bounds
                },
                scale,
                ACCENT,
            )?;
        }
    }
    panel_footer(canvas, layout, settings)
}

fn panel_footer(canvas: &mut Screen, layout: &Layout, settings: &Settings) -> Result<(), String> {
    let storage_hint = storage::hint(settings);
    let hint = match settings.page {
        Page::Home => "Enter: open   Esc: close",
        Page::Display => "Left/right: adjust   Esc: back",
        Page::DateTime => "Left/right: change   Enter: select",
        Page::Device if settings.selected == 2 => "Left/Right or Enter/tap",
        Page::Device if settings.selected == 3 => "Enter or tap to edit Home title",
        Page::Device => "Left/right: adjust   Enter: select",
        Page::Wireless if settings.selected < 2 => "Left: off   Right: on   Enter: toggle",
        Page::Wireless => "Enter: open   Esc: back",
        Page::Applications => "Enter: select   Esc: back",
        Page::KeepRunning => "Enter/Space or tap to check",
        Page::HomeTitle => "",
        Page::About => "Esc: back",
        Page::Power => "Enter or tap: toggle   Esc: back",
        Page::Timezones => "Arrows: select   Enter: apply",
        Page::Storage => &storage_hint,
        Page::Updates | Page::Tor | Page::TorDetails => "Esc: back   Enter: select",
    };
    let display_hint = if matches!(
        settings.page,
        Page::Display | Page::DateTime | Page::Wireless
    ) || (settings.page == Page::Device && settings.selected < 2)
    {
        if settings.pending {
            "Applying setting..."
        } else {
            match settings.system_state {
                crate::settings::SystemState::Loading => "Reading device information...",
                crate::settings::SystemState::Unavailable => "Device information unavailable",
                crate::settings::SystemState::Stale => {
                    "Device information is stale; waiting for refresh"
                }
                crate::settings::SystemState::Ready => hint,
            }
        }
    } else {
        hint
    };
    let half = layout.footer.h / 2_i32;
    text(
        canvas,
        if settings.message.is_empty() {
            display_hint
        } else {
            &settings.message
        },
        Rect {
            h: half,
            ..layout.footer
        },
        layout.text_scale,
        MUTED,
    )?;
    for (bounds, control) in PanelLayout::footer(layout)
        .into_iter()
        .zip(settings.footer_controls())
    {
        let Some((index, label)) = control else {
            continue;
        };
        let footer_bounds = Rect {
            y: bounds.y.saturating_add(half),
            h: half,
            ..bounds
        };
        if settings.selected == index {
            card(canvas, footer_bounds, true)?;
        }
        text(canvas, label, footer_bounds, layout.text_scale, ACCENT)?;
    }
    Ok(())
}

fn slider(
    canvas: &mut Screen,
    layout: &Layout,
    settings: &Settings,
    geometry: &PanelLayout,
    index: usize,
    textures: &[Option<Texture<'_>>],
) -> Result<(), String> {
    let r = *geometry
        .controls
        .get(index)
        .ok_or("Missing slider control geometry")?;
    let scale = layout.text_scale;
    let track = *geometry
        .tracks
        .get(index)
        .ok_or("Missing slider track geometry")?;
    // Keep drag feedback and keyboard steps separate from confirmed mixer state.
    let value = if index == 1 {
        settings.status.volume
    } else {
        settings.value(index)
    };
    let available = value.is_some();
    card(canvas, r, settings.selected == index)?;
    let size = r.h.saturating_mul(3_i32) / 5_i32;
    icon(
        canvas,
        Rect {
            x: r.x.saturating_add((r.h.saturating_sub(size)) / 2_i32),
            y: r.y.saturating_add((r.h.saturating_sub(size)) / 2_i32),
            w: size,
            h: size,
        },
        if index == 0 { Icon::Sun } else { Icon::Speaker },
        if available { ACCENT } else { MUTED },
        textures,
    )?;
    label(
        canvas,
        &format!(
            "{}{}",
            if index == 0 { "Brightness" } else { "Volume" },
            if available {
                ""
            } else if settings.system_state == crate::settings::SystemState::Loading {
                " / loading"
            } else {
                " / unavailable"
            }
        ),
        Rect {
            x: track.x,
            y: r.y.saturating_add(3_i32.saturating_mul(scale)),
            w: track.w,
            h: r.h / 2,
        },
        scale,
        INK,
    )?;
    let display = if index == 1 && settings.status.muted == Some(true) {
        "Muted".into()
    } else {
        value.map_or_else(|| "--".into(), |p| format!("{}%", p.value()))
    };
    text(
        canvas,
        &display,
        Rect {
            x: track
                .x
                .saturating_add(track.w)
                .saturating_add(10_i32.saturating_mul(scale)),
            y: r.y,
            w: 48_i32.saturating_mul(scale),
            h: r.h,
        },
        scale,
        if available { INK } else { MUTED },
    )?;
    let position = if settings.selected == index && available {
        settings.preview.or(value)
    } else {
        value
    };
    let value_width = position.map_or(0_i32, |percent| {
        track.w.saturating_mul(i32::from(percent.value())) / 100_i32
    });
    progress(canvas, track, value_width, false)?;
    if value.is_some() {
        let width = value_width;
        circle(
            canvas,
            track.x.saturating_add(width),
            track.y.saturating_add((track.h) / 2_i32),
            5_i32.saturating_mul(scale),
            INK,
        )?;
        circle(
            canvas,
            track.x.saturating_add(width),
            track.y.saturating_add((track.h) / 2_i32),
            2_i32.saturating_mul(scale),
            ACCENT,
        )?;
    }
    Ok(())
}
fn confirmation(
    canvas: &mut Screen,
    layout: &Layout,
    settings: &Settings,
    geometry: &PanelLayout,
) -> Result<(), String> {
    let shutdown = settings
        .confirmation
        .is_some_and(|(power, _)| power == Power::Shutdown);
    let bounds = Rect {
        x: layout.title.x,
        y: layout.title.h.saturating_add(8_i32),
        w: layout.title.w,
        h: geometry.controls[2]
            .y
            .saturating_sub(layout.title.h)
            .saturating_sub(16_i32),
    };
    text(
        canvas,
        if shutdown {
            "Power off this device?"
        } else {
            "Restart this device?"
        },
        Rect {
            h: bounds.h / 2,
            ..bounds
        },
        layout.text_scale,
        INK,
    )?;
    text(
        canvas,
        "Apps will close. Save your work.",
        Rect {
            y: bounds.y.saturating_add((bounds.h) / 2_i32),
            h: bounds.h / 2,
            ..bounds
        },
        layout.text_scale,
        MUTED,
    )?;
    for (index, r) in geometry.confirmation.iter().copied().enumerate() {
        card(canvas, r, settings.selected == index)?;
        text(
            canvas,
            if index == 0 {
                "Cancel"
            } else if shutdown {
                "Power off"
            } else {
                "Restart"
            },
            r,
            layout.text_scale,
            if index == 0 { INK } else { AMBER },
        )?;
    }
    text(
        canvas,
        "Esc: back   Enter: select",
        layout.footer,
        layout.text_scale,
        MUTED,
    )
}

/// Screen timeout, touch calibration, startup splash and the Home title.
fn device_panel(
    canvas: &mut Screen,
    layout: &Layout,
    settings: &Settings,
    textures: &[Option<Texture<'_>>],
) -> Result<(), String> {
    let rows = PanelLayout::rows(
        layout,
        i32::try_from(crate::settings::DEVICE_ROWS).unwrap_or(4_i32),
    );
    for (index, bounds) in rows.into_iter().enumerate() {
        let (title, detail, color, kind) = match index {
            0 => (
                "Screen timeout",
                timeout_label(settings.status.screen_timeout),
                ACCENT,
                Icon::Sun,
            ),
            2 => (
                "Boot splash",
                if settings.startup_splash.0 {
                    "On - show when Vitrallis starts"
                } else {
                    "Off - skip the animation"
                }
                .into(),
                ACCENT,
                Icon::Bolt,
            ),
            3 => (
                "Home title",
                if settings.home_title.as_str().is_empty() {
                    "(blank)".into()
                } else {
                    settings.home_title.as_str().to_owned()
                },
                ACCENT,
                Icon::Sun,
            ),
            _ => (
                "Calibrate touchscreen",
                if settings.status.calibration {
                    "Tap targets; any key cancels".into()
                } else {
                    "Unavailable on this device".into()
                },
                if settings.status.calibration {
                    ACCENT
                } else {
                    MUTED
                },
                Icon::Bolt,
            ),
        };
        card(canvas, bounds, settings.selected == index)?;
        let size = bounds.h.saturating_mul(3_i32) / 5_i32;
        icon(
            canvas,
            Rect {
                x: bounds.x.saturating_add(10_i32),
                y: bounds
                    .y
                    .saturating_add((bounds.h.saturating_sub(size)) / 2_i32),
                w: size,
                h: size,
            },
            kind,
            ACCENT,
            textures,
        )?;
        let content = Rect {
            x: bounds.x.saturating_add(size).saturating_add(20_i32),
            w: bounds.w.saturating_sub(size).saturating_sub(32_i32),
            ..bounds
        };
        label(
            canvas,
            title,
            Rect {
                h: bounds.h / 2,
                ..content
            },
            layout.text_scale,
            if settings.selected == index {
                INK
            } else {
                TEXT
            },
        )?;
        label(
            canvas,
            &detail,
            Rect {
                y: bounds.y.saturating_add((bounds.h) / 2_i32),
                h: bounds.h / 2,
                ..content
            },
            layout.text_scale,
            color,
        )?;
    }
    panel_footer(canvas, layout, settings)
}

fn home_title_panel(
    canvas: &mut Screen,
    layout: &Layout,
    settings: &Settings,
) -> Result<(), String> {
    let [value, hint] = Settings::title_preview(layout);
    let scale = layout.text_scale;
    label(
        canvas,
        if settings.title_draft.is_empty() {
            "(blank)"
        } else {
            &settings.title_draft
        },
        value,
        scale,
        TEXT,
    )?;
    let (message, color) = if settings.message.is_empty() {
        ("Type or tap. Clear for blank.", MUTED)
    } else {
        (settings.message.as_str(), AMBER)
    };
    label(canvas, message, hint, scale, color)?;
    for (index, caption, bounds) in settings.title_targets(layout) {
        card(canvas, bounds, settings.selected == index)?;
        text(canvas, &caption, bounds, scale, TEXT)?;
    }
    Ok(())
}

const fn wifi_label(wifi: Option<Wifi>) -> &'static str {
    match wifi {
        Some(Wifi::Connected) => "Connected",
        Some(Wifi::Connecting) => "Connecting",
        Some(Wifi::Off) => "Off",
        Some(Wifi::Disconnected) => "Not connected",
        None => "Unavailable",
    }
}

fn timeout_label(timeout: Option<u16>) -> String {
    timeout.map_or_else(
        || "Unavailable".into(),
        |seconds| match seconds {
            0 => "< Never >".into(),
            30 => "< 30 seconds >".into(),
            60 => "< 1 minute >".into(),
            _ => format!("< {} minutes >", seconds / 60),
        },
    )
}

fn update_detail(
    settings: &Settings,
    confirming: Option<crate::settings::UpdateConfirmation>,
) -> String {
    use crate::{settings::UpdateConfirmation, updater::State};
    if crate::updater::handoff::enabled() {
        if confirming.is_some() {
            return "Save work and close apps. Setup needs admin\napproval to install missing Debian libraries,\nchange login and enable battery protection.\nX11-only apps will no longer run.".into();
        }
        if let State::Failed(message) = &settings.updater.state {
            return message.clone();
        }
        if settings.updater.state.busy() {
            return "Follow setup in Terminal. No command needed.".into();
        }
        return "X11 upgrade assistant. Finish switching to Wayland\nwhen ready. Your files, settings and App Center\ndata stay in place. X11-only apps will not run.".into();
    }
    match (confirming, &settings.updater.state) {
        (Some(UpdateConfirmation::Install), State::Available(release))
            if cfg!(all(target_os = "linux", target_arch = "arm")) => format!(
            "Install Vitrallis Shell {}?\nDownload size: {} MB\nUpdates Shell, apps, Arti and the compositor.\nStart a new login session for the compositor.",
            release.version,
            release.download_size_mb()
        ),
        (Some(UpdateConfirmation::Install), State::Available(release)) => format!(
            "Install Vitrallis Shell {}?\nDownload size: {} MB\nShell, Terminal, Notepad, Files and Arti are replaced together.\nRelaunch after installation.",
            release.version,
            release.download_size_mb()
        ),
        (Some(UpdateConfirmation::Install), _) => {
            "Update no longer available. Cancel and check again.".into()
        }
        (Some(UpdateConfirmation::Restore), _) => "Restore the retained previous build?\nThe active build is kept as the new previous build.\nApps and user data are not changed.\nRelaunch Shell to start the restored build.".into(),
        (None, _) => settings.updater.detail(),
    }
}

fn update_panel(canvas: &mut Screen, layout: &Layout, settings: &Settings) -> Result<(), String> {
    use crate::updater::State;
    let geometry = PanelLayout::new(layout);
    let confirming = settings
        .update_confirmation
        .as_ref()
        .map(|(confirmation, _)| *confirmation);
    let detail = update_detail(settings, confirming);
    let message = format!("Running Vitrallis Shell {}\n{detail}", display_version());
    let top = layout.title.h.saturating_add(8_i32);
    let line_height = 12_i32.saturating_mul(layout.text_scale);
    let capacity = usize::try_from(
        layout
            .title
            .w
            .checked_div(8_i32.saturating_mul(layout.text_scale))
            .unwrap_or(0_i32),
    )
    .map_err(|error| format!("update text width: {error}"))?
    .max(1);
    let downloading = matches!(
        settings.updater.state,
        State::Downloading {
            received: _,
            total: _
        }
    );
    let progress_height = if downloading { 20_i32 } else { 0_i32 };
    let max_lines = usize::try_from(
        geometry.controls[2]
            .y
            .saturating_sub(top)
            .saturating_sub(8_i32)
            .saturating_sub(progress_height)
            .checked_div(line_height)
            .unwrap_or(0_i32),
    )
    .map_err(|error| format!("update text height: {error}"))?;
    let lines = update_lines(&message, capacity);
    for (index, line) in lines.iter().take(max_lines).enumerate() {
        label(
            canvas,
            line,
            Rect {
                x: layout.title.x,
                y: top.saturating_add(
                    i32::try_from(index)
                        .map_err(|error| format!("update line index: {error}"))?
                        .saturating_mul(line_height),
                ),
                w: layout.title.w,
                h: line_height,
            },
            layout.text_scale,
            INK,
        )?;
    }
    if let State::Downloading { received, total } = settings.updater.state {
        update_progress(canvas, layout, &geometry, received, total)?;
    }
    // Once relaunch is committed, input is held while service children finish.
    // Do not advertise Back or another relaunch action during that short wait.
    if settings.updater.relaunch_pending()
        || (crate::updater::handoff::enabled() && settings.updater.state.busy())
    {
        return Ok(());
    }
    let action = update_action(confirming, &settings.updater.state);
    for (index, bounds) in geometry.confirmation.iter().copied().enumerate() {
        card(canvas, bounds, settings.selected == index)?;
        text(
            canvas,
            if index == 0 {
                if confirming.is_some() {
                    "Cancel"
                } else {
                    "Back"
                }
            } else {
                action
            },
            bounds,
            layout.text_scale,
            if index == 1 && confirming.is_some() {
                AMBER
            } else if index == 1 && settings.updater.state.busy() {
                theme::DISABLED
            } else {
                ACCENT
            },
        )?;
    }
    panel_footer(canvas, layout, settings)
}

const fn update_action(
    confirming: Option<crate::settings::UpdateConfirmation>,
    state: &crate::updater::State,
) -> &'static str {
    use crate::{settings::UpdateConfirmation, updater::State};
    if crate::updater::handoff::enabled() && !state.busy() {
        return if confirming.is_some() {
            "Start setup"
        } else {
            "Set up Wayland"
        };
    }
    match confirming {
        Some(UpdateConfirmation::Install) => "Confirm Install",
        Some(UpdateConfirmation::Restore) => "Confirm Restore",
        None => match state {
            State::Available(_) => "Install Update",
            State::Checking
            | State::Downloading {
                received: _,
                total: _,
            }
            | State::Installing
            | State::Restoring => "Please wait...",
            State::Installed {
                version: _,
                durable: _,
                relaunch: _,
            }
            | State::Restored {
                version: _,
                durable: _,
                relaunch: _,
            } => "Relaunch Shell",
            State::Idle | State::Current | State::InstallerRequired(_) | State::Failed(_) => {
                "Check for Updates"
            }
        },
    }
}

fn update_progress(
    canvas: &mut Screen,
    layout: &Layout,
    geometry: &PanelLayout,
    received: u64,
    total: u64,
) -> Result<(), String> {
    let track = Rect {
        x: layout.title.x,
        y: geometry
            .controls
            .get(2)
            .ok_or("Missing settings footer geometry")?
            .y
            .saturating_sub(24_i32),
        w: layout.title.w,
        h: 12,
    };
    let width = u64::try_from(track.w)
        .map_err(|error| format!("update progress width: {error}"))?
        .saturating_mul(received.min(total))
        .checked_div(total)
        .unwrap_or(0);
    progress(
        canvas,
        track,
        i32::try_from(width).map_err(|error| format!("update progress width: {error}"))?,
        false,
    )
}

fn update_lines(message: &str, capacity: usize) -> Vec<String> {
    super::wrap_words(message, capacity)
}

pub(super) fn power_splash(
    canvas: &mut Screen,
    layout: &Layout,
    message: &str,
) -> Result<(), String> {
    canvas.set_draw_color(theme::BACKGROUND);
    canvas.clear();
    let center = i32::from(layout.height) / 2_i32;
    for (title, y, color) in [
        (
            "VITRALLIS",
            center.saturating_sub(36_i32.saturating_mul(layout.text_scale)),
            ACCENT,
        ),
        (
            message,
            center.saturating_sub(8_i32.saturating_mul(layout.text_scale)),
            INK,
        ),
        (
            "Please wait...",
            center.saturating_add(20_i32.saturating_mul(layout.text_scale)),
            MUTED,
        ),
    ] {
        text(
            canvas,
            title,
            Rect {
                x: layout.title.x,
                y,
                w: layout.title.w,
                h: 16_i32.saturating_mul(layout.text_scale),
            },
            layout.text_scale,
            color,
        )?;
    }
    Ok(())
}

#[cfg(test)]
pub(super) use storage::qa as storage_qa;

// Keep visual regression fixtures independent of release version bumps.
const fn display_version() -> &'static str {
    #[cfg(test)]
    {
        "0.1.0-beta4"
    }
    #[cfg(not(test))]
    {
        crate::updater::VERSION
    }
}
