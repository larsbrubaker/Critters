//! Telling the platform that a run ended, and with what score.
//!
//! Not part of the original, which only kept a best score in `localStorage`.
//! A page that hosts the game (a site with score boards) wants to hear each
//! run's result; the core knows nothing about who is listening. It works
//! like the sound effects: [`Game::game_over`] queues the run's final score,
//! [`GameWidget`](crate::GameWidget) drains the queue after every event and
//! frame and hands each score to the shell's [`RunListener`]. The browser
//! shell turns it into a DOM event; the native shell passes no listener, so
//! nothing happens there. Runs under the debug switches that play for the
//! player or hand them a tower (`autoplay`, `stress`) are not announced.
//!
//! The final score is `round_best`, the number the game-over card shows and
//! the one the best score is kept from: the live `score` drops as the tower
//! comes down, `round_best` is the highest it stood during the run.

use crate::game::{Game, State};

/// Hears the end of every run. The default does nothing.
pub trait RunListener {
    /// A run ended with this final score (0 when nothing ever settled).
    fn run_ended(&self, _score: u32) {}
}

/// Listens to nothing: native, tests, and any page that doesn't care.
#[derive(Default)]
pub struct NoRunListener;

impl RunListener for NoRunListener {}

impl Game {
    /// Queue this run's final score. Called by `game_over` before it changes
    /// the state, so a round that is already over is never announced twice.
    pub(crate) fn note_run_ended(&mut self) {
        if self.state != State::Over {
            self.ended_runs.push(self.round_best);
        }
    }

    /// Take the final scores of the runs that ended since the last call.
    pub fn take_ended_runs(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.ended_runs)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::sync::Arc;

    use super::*;
    use crate::audio::NullAudio;
    use crate::config::{STUMP_W, W};
    use crate::settings::InMemorySettingsStore;
    use crate::{Fonts, GameWidget};

    /// Keeps every score it is told, in order.
    #[derive(Default)]
    struct Heard(RefCell<Vec<u32>>);

    impl RunListener for Heard {
        fn run_ended(&self, score: u32) {
            self.0.borrow_mut().push(score);
        }
    }

    fn widget() -> (GameWidget, Rc<Heard>) {
        let heard = Rc::new(Heard::default());
        let w = GameWidget::new(
            Fonts::load().unwrap(),
            Rc::new(NullAudio),
            Arc::new(InMemorySettingsStore::default()),
        )
        .with_run_listener(Rc::clone(&heard) as Rc<dyn RunListener>);
        (w, heard)
    }

    /// Frames of 1000/60 ms, with the widget's side effects flushed after
    /// each one as its `paint` does.
    fn run(w: &mut GameWidget, frames: usize) {
        for _ in 0..frames {
            w.game_mut().step(1000.0 / 60.0);
            w.flush_side_effects();
        }
    }

    /// Drop the piece in slot 0 with its centre `dx` from the stump's centre.
    fn drop_at(w: &mut GameWidget, dx: f64) {
        let g = w.game_mut();
        g.select_slot(0);
        g.held_x = W / 2.0 + dx;
        g.step(1000.0 / 60.0);
        g.drop_piece();
        w.flush_side_effects();
    }

    /// One piece settles on the stump (a score above 0), then one is dropped
    /// past the stump's edge and hits the ground.
    fn play_a_scoring_run(w: &mut GameWidget) -> u32 {
        drop_at(w, 0.0);
        run(w, 240);
        assert_eq!(w.game().state, State::Play);
        let standing = w.game().round_best;
        assert!(standing > 0, "the first piece settled and scored");
        drop_at(w, STUMP_W / 2.0 + 25.0);
        run(w, 300);
        assert_eq!(w.game().state, State::Over);
        standing
    }

    #[test]
    fn a_run_in_progress_reports_nothing() {
        let (mut w, heard) = widget();
        run(&mut w, 30); // the intro card
        drop_at(&mut w, 0.0);
        run(&mut w, 240);
        assert_eq!(w.game().state, State::Play);
        assert!(w.game().score > 0);
        assert!(heard.0.borrow().is_empty());
    }

    #[test]
    fn a_run_that_ends_reports_its_final_score_exactly_once() {
        let (mut w, heard) = widget();
        let standing = play_a_scoring_run(&mut w);
        let shown = w.game().round_best;
        assert!(shown >= standing);
        assert!(
            w.game().overlay.text.contains(&format!("Score {shown} ")),
            "the reported score is the one on the card: {}",
            w.game().overlay.text
        );
        assert_eq!(*heard.0.borrow(), vec![shown]);
        // the game-over card stays up for as long as the player looks at it
        run(&mut w, 600);
        assert_eq!(*heard.0.borrow(), vec![shown]);
    }

    #[test]
    fn a_run_that_scores_nothing_still_reports_zero() {
        let (mut w, heard) = widget();
        drop_at(&mut w, STUMP_W / 2.0 + 25.0);
        run(&mut w, 300);
        assert_eq!(w.game().state, State::Over);
        assert_eq!(*heard.0.borrow(), vec![0]);
    }

    #[test]
    fn a_second_run_reports_again() {
        let (mut w, heard) = widget();
        let first = {
            play_a_scoring_run(&mut w);
            w.game().round_best
        };
        w.game_mut().init(true); // "Play again"
        run(&mut w, 30);
        assert_eq!(
            *heard.0.borrow(),
            vec![first],
            "nothing for the new run yet"
        );
        drop_at(&mut w, STUMP_W / 2.0 + 25.0);
        run(&mut w, 300);
        assert_eq!(w.game().state, State::Over);
        assert_eq!(*heard.0.borrow(), vec![first, 0]);
    }

    #[test]
    fn ending_a_round_that_is_already_over_reports_nothing_more() {
        let (mut w, heard) = widget();
        w.game_mut().begin_play();
        w.game_mut().game_over(None);
        w.game_mut().game_over(None);
        w.flush_side_effects();
        assert_eq!(*heard.0.borrow(), vec![0]);
    }

    #[test]
    fn debug_runs_are_not_announced() {
        use crate::DebugOptions;
        for options in [
            DebugOptions {
                autoplay: true,
                ..DebugOptions::default()
            },
            DebugOptions {
                stress: 5,
                ..DebugOptions::default()
            },
        ] {
            let (w, heard) = widget();
            let mut w = w.with_debug(options);
            w.game_mut().begin_play();
            w.game_mut().game_over(None);
            w.flush_side_effects();
            assert!(heard.0.borrow().is_empty(), "{options:?}");
            assert!(w.game().ended_runs.is_empty(), "{options:?}");
        }
        // stats and the like only watch; the run is still the player's
        let (w, heard) = widget();
        let mut w = w.with_debug(DebugOptions {
            stats: true,
            ..DebugOptions::default()
        });
        w.game_mut().begin_play();
        w.game_mut().game_over(None);
        w.flush_side_effects();
        assert_eq!(*heard.0.borrow(), vec![0]);
        crate::debug::enable_sections(false);
    }

    #[test]
    fn the_default_listener_and_app_builder_ignore_runs() {
        NoRunListener.run_ended(7);
        let mut w = GameWidget::new(
            Fonts::load().unwrap(),
            Rc::new(NullAudio),
            Arc::new(InMemorySettingsStore::default()),
        );
        w.game_mut().begin_play();
        w.game_mut().game_over(None);
        w.flush_side_effects();
        assert!(w.game().ended_runs.is_empty(), "the queue is drained");
    }
}
