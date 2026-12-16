//! Settings -> Dock: card choosing which connected displays auto-hide the Dock.
//!
//! Styled after `status_card.rs` and `cc_card.rs` so the card shell, icon spacing, borders, switches, and liquid/light/dark theme tokens
//! match the rest of Settings.

use gpui_kit::assets::IconName as L;
use gpui_kit::component::{Icon, h_flex, v_flex};
use gpui_kit::*;
use rf_win::dock::monitors::{self, DisplayIdentity};

use crate::settings::{self, Settings};
use crate::settings_view::{card_body, shell, switch};
use crate::t;
use crate::theme::Palette;

fn desc() -> &'static str {
    t!("Dock'un hangi ekranlarda otomatik gizleneceğini seçin. Bir ekranı açmak otomatik gizlemeyi açar; tüm ekranları kapatmak kapatır.")
}

fn cached_identities() -> Vec<DisplayIdentity> {
    use std::sync::Mutex;
    use std::time::{Duration, Instant};
    static SEEN: Mutex<Option<(Instant, Vec<DisplayIdentity>)>> = Mutex::new(None);
    let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((when, list)) = seen.as_ref()
        && when.elapsed() < Duration::from_secs(2)
    {
        return list.clone();
    }
    let list = monitors::display_identities();
    *seen = Some((Instant::now(), list.clone()));
    list
}

fn cleaned_device_name(name: &str) -> String {
    let trimmed = name.trim().trim_start_matches(r"\\.\");
    if let Some(rest) = trimmed.strip_prefix("DISPLAY")
        && !rest.is_empty()
    {
        return format!("Display {rest}");
    }
    if trimmed.is_empty() { t!("Harici").to_string() } else { trimmed.to_string() }
}

fn display_title(d: &DisplayIdentity) -> String {
    let friendly = d.friendly_name.trim();
    if !friendly.is_empty() {
        friendly.to_string()
    } else if d.internal {
        t!("Dahili ekran").to_string()
    } else {
        cleaned_device_name(&d.name)
    }
}

fn display_subtitle(d: &DisplayIdentity) -> String {
    let mut parts = vec![format!("{}×{}", d.info.rect.width(), d.info.rect.height())];
    parts.push(if d.internal { t!("Dahili") } else { t!("Harici") }.to_string());
    if d.primary {
        parts.push(t!("Ana ekran").to_string());
    }
    parts.join(" · ")
}

/// Renders the per-monitor auto-hide selection card directly below `Kayarak gizlen` (`dock_autohide_slide`).
pub(crate) fn card(p: &Palette, s: &Settings, live: bool) -> Div {
    let list = cached_identities();
    let all_keys: Vec<String> = list.iter().map(|d| d.key.clone()).collect();
    let rows = list.into_iter().enumerate().map(|(ix, d)| {
        let enabled = monitors::autohide_enabled_on(s.dock_autohide, &s.dock_autohide_monitors, &d.key);
        let key = d.key.clone();
        let all_keys = all_keys.clone();
        let title = display_title(&d);
        let subtitle = display_subtitle(&d);
        h_flex()
            .id(SharedString::from(format!("dock-autohide-mon-{ix}")))
            .min_h(px(48.))
            .pl(px(50.))
            .pr_4()
            .py_2()
            .gap_3()
            .items_center()
            .border_t_1()
            .border_color(p.border)
            .child(Icon::new(L::Monitor).size(px(16.)).flex_shrink_0().text_color(if enabled { p.text } else { p.text_secondary }))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_0p5()
                    .child(div().text_sm().text_color(if enabled { p.text } else { p.text_secondary }).child(title))
                    .child(div().text_xs().text_color(p.text_secondary).child(subtitle)),
            )
            .child(switch(SharedString::from(format!("dock-autohide-mon-sw-{ix}")), p, enabled, move |_, cx| {
                if live {
                    let key = key.clone();
                    let all_keys = all_keys.clone();
                    settings::update(cx, move |s| {
                        let (on, next) = monitors::toggled_autohide_monitors(s.dock_autohide, &s.dock_autohide_monitors, &all_keys, &key, !enabled);
                        s.dock_autohide = on;
                        s.dock_autohide_monitors = next;
                    });
                }
            }))
    });
    let inner = v_flex().child(card_body(p, L::Monitor, t!("Otomatik gizlenecek ekranlar").into(), Some(desc().into()), None)).children(rows);
    shell(p).child(if live { inner } else { inner.opacity(0.55) })
}

#[cfg(test)]
mod tests {
    use rf_win::dock::MonitorInfo;
    use rf_win::dock::layout::Rect;
    use rf_win::dock::monitors::DisplayIdentity;

    use super::{cleaned_device_name, display_subtitle, display_title};

    fn sample(name: &str, friendly: &str, internal: bool, primary: bool) -> DisplayIdentity {
        DisplayIdentity {
            name: name.into(),
            key: format!("key-{name}"),
            friendly_name: friendly.into(),
            internal,
            info: MonitorInfo { handle: 1, rect: Rect::new(0, 0, 1920, 1080), work: Rect::new(0, 0, 1920, 1040), dpi: 96 },
            primary,
        }
    }

    #[test]
    fn title_and_subtitle_format_internal_and_external_displays() {
        crate::dock_page::while_turkish(|| {
            assert_eq!(cleaned_device_name(r"\\.\DISPLAY4"), "Display 4");
            let lap = sample(r"\\.\DISPLAY1", "", true, false);
            assert_eq!(display_title(&lap), "Dahili ekran");
            assert_eq!(display_subtitle(&lap), "1920×1080 · Dahili");

            let ext = sample(r"\\.\DISPLAY4", "LG UltraGear", false, true);
            assert_eq!(display_title(&ext), "LG UltraGear");
            assert_eq!(display_subtitle(&ext), "1920×1080 · Harici · Ana ekran");
        });
    }
}
