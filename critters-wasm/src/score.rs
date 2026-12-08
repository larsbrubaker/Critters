//! Tells the page that a run ended, as one DOM event on `window`:
//!
//! ```js
//! new CustomEvent('gfg:score', { detail: { board: 'score', score: 1234 } })
//! ```
//!
//! A page that hosts the game and keeps score boards listens for it. Where
//! nothing listens (GitHub Pages, `vite dev`) the event goes unheard and the
//! game is exactly as it was: there is no address, no request and no account
//! in here, only the event.

use critters_core::RunListener;
use wasm_bindgen::JsValue;

/// The event's name and the board the score belongs to.
const EVENT: &str = "gfg:score";
const BOARD: &str = "score";

pub struct ScoreEvent;

impl ScoreEvent {
    fn dispatch(score: u32) -> Result<(), JsValue> {
        let Some(window) = web_sys::window() else {
            return Ok(());
        };
        let detail = js_sys::Object::new();
        js_sys::Reflect::set(&detail, &"board".into(), &BOARD.into())?;
        js_sys::Reflect::set(&detail, &"score".into(), &JsValue::from(score))?;
        let init = web_sys::CustomEventInit::new();
        init.set_detail(&detail);
        let event = web_sys::CustomEvent::new_with_event_init_dict(EVENT, &init)?;
        window.dispatch_event(&event)?;
        Ok(())
    }
}

impl RunListener for ScoreEvent {
    fn run_ended(&self, score: u32) {
        // If the event cannot be built or dispatched, warn and carry on. (A
        // listener that throws does not come back here: the DOM reports that
        // to `window.onerror`.)
        if let Err(err) = Self::dispatch(score) {
            web_sys::console::warn_2(&"critters: gfg:score was not delivered".into(), &err);
        }
    }
}
