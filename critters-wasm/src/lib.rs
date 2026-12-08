//! # WebAssembly Shell for Critter Stack
//!
//! Thinnest possible browser shim: canvas sizing, the wgpu/WebGL2 surface,
//! the rAF loop, DOM pointer / wheel / keyboard listeners and DPR tracking
//! all live in the published `agg-gui-web-shell`. This crate boots the shared app from
//! `critters-core` with a Web Audio sink, a `localStorage` settings store and
//! the `gfg:score` event a hosting page can listen for (`score.rs`).

#![cfg(target_arch = "wasm32")]

mod audio;
mod score;
mod settings;

use std::rc::Rc;
use std::sync::Arc;

use agg_gui_web_shell::{Backend, NoHost, WebShellConfig};
use critters_core::{build_app_reporting_runs, DebugOptions, Fonts};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn start() {
    let config = WebShellConfig::new("critters-canvas").with_backend(Backend::WebGl2);
    // Synchronous failures (no canvas, a second start) were already reported
    // on the page's console by the shell's fatal path.
    let _ = agg_gui_web_shell::start(config, |_init| {
        // The web shell applies agg-gui's 1.7× touch "UX scale" on phones
        // for widget-based UIs. This game lays itself out in CSS pixels
        // exactly like the original page, so keep 1:1.
        agg_gui::ux_scale::set_ux_scale(1.0);
        let fonts = Fonts::load().expect("bundled fonts parse");
        let audio = Rc::new(audio::WebAudio::new());
        let settings = Arc::new(settings::LocalStorageSettingsStore);
        // `?autoplay`, `?stats`, `?stress=N`, `?physics` mirror the native env
        // vars; the core reads them, whole keys only.
        let query = web_sys::window()
            .and_then(|w| w.location().search().ok())
            .unwrap_or_default();
        let options = DebugOptions::from_query(&query);
        critters_core::debug::set_report(
            critters_core::debug::query_value(&query, "report").is_some(),
        );
        let runs = Rc::new(score::ScoreEvent);
        let app = build_app_reporting_runs(fonts, audio, settings, options, runs);
        Ok((app, NoHost))
    });
}
