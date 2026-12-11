//! # Native Shell for Critter Stack
//!
//! Thinnest possible desktop shim: the winit window, event loop, wgpu
//! surface, input forwarding and frame painting are all `agg-gui-shell`'s.
//! This crate only names the window, opens the audio device, picks the
//! settings file and hands over the shared app built by `critters-core`.

mod audio;
mod settings;

use std::rc::Rc;

use agg_gui_shell::{NoHost, RedrawPolicy, ShellConfig, ShellError};
use critters_core::{build_app_with_overlays, DebugOptions, Fonts};

fn main() -> Result<(), ShellError> {
    // First, so a panic anywhere after this is saved for the next start. Reports
    // go beside the settings; release builds carry the ingest key
    // (CRASH_REPORTER_KEY, the release workflow's secret), other builds keep
    // reports but never send them. Screenshot runs keep no reports.
    let reporter = settings::data_dir()
        .filter(|_| std::env::var_os("CRITTERS_SCREENSHOT").is_none())
        .map(|dir| {
            crash_report::install(crash_report::Config::new(
                env!("CARGO_PKG_VERSION"),
                option_env!("CRASH_REPORTER_KEY"),
                dir,
            ))
        });
    let fonts = Fonts::load().expect("bundled fonts parse");
    let audio = Rc::new(audio::CpalAudio::new());
    let settings = settings::FileSettingsStore::into_shared();

    // The original's app column is 560 CSS px wide; a phone-like portrait
    // window shows it best. The game re-lays out at any size.
    // `CRITTERS_WINDOW=WxH` overrides the initial logical window size (debug).
    let (win_w, win_h) = std::env::var("CRITTERS_WINDOW")
        .ok()
        .and_then(|v| {
            let (w, h) = v.split_once('x')?;
            Some((w.parse().ok()?, h.parse().ok()?))
        })
        .unwrap_or((560.0, 900.0));
    let mut config = ShellConfig::new("Critter Stack")
        .with_logical_size(win_w, win_h)
        .with_min_logical_size(320.0, 480.0)
        // The scene animates every frame (idle critters, camera easing).
        .with_redraw_policy(RedrawPolicy::Continuous)
        .with_device_label("critters-native");
    // `CRITTERS_SCREENSHOT=path.png` captures a frame after the scene has
    // settled and exits — used for the README hero image and for eyeballing
    // the port against the original without a person at the keyboard.
    if let Ok(path) = std::env::var("CRITTERS_SCREENSHOT") {
        let frames = std::env::var("CRITTERS_SCREENSHOT_FRAMES")
            .ok()
            .and_then(|f| f.parse().ok())
            .unwrap_or(30);
        config = config.with_screenshot(path, frames);
    }

    // `CRITTERS_MOBILE=1` previews the touch layout (full-screen button).
    if std::env::var("CRITTERS_MOBILE").is_ok() {
        agg_gui::input_profile::set_input_profile(
            agg_gui::input_profile::InputProfile::MobileAndroid,
        );
    }
    let env = |k: &str| std::env::var(k).is_ok();
    let options = DebugOptions {
        autoplay: env("CRITTERS_AUTOPLAY"),
        gallery: env("CRITTERS_GALLERY"),
        stress: std::env::var("CRITTERS_STRESS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0),
        stress_x: std::env::var("CRITTERS_STRESS_X")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0),
        stress_physics: env("CRITTERS_STRESS_PHYSICS"),
        stats: env("CRITTERS_STATS"),
    };
    agg_gui_shell::run(config, move |_init| {
        // Reports a previous run left: send them, or ask once (the answer is remembered).
        let mut overlays = Vec::new();
        if let Some(reporter) = &reporter {
            match reporter.next_step() {
                crash_report::NextStep::Send => reporter.send_pending(),
                crash_report::NextStep::Ask(count) => overlays.push(crash_report::prompt::sheet(
                    reporter,
                    "Critter Stack",
                    count,
                    std::sync::Arc::clone(&fonts.regular),
                )),
                crash_report::NextStep::Nothing => {}
            }
        }
        Ok((
            build_app_with_overlays(fonts, audio, settings, options, overlays),
            NoHost,
        ))
    })
}
