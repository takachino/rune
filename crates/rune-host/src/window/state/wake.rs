//! What a drain of other threads' requests asks of the window: one decision, `WakeWork`, from
//! the window as the drain finds it and what its updates found.

/// What a drain asks of the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[doc(hidden)] pub enum WakeWork {
    /// Nothing: the drain neither polls nor draws.
    Nothing,
    /// A hidden launcher renders what changed into its cached frame, paced (`refresh_hidden`).
    HiddenFrame,
    /// A shown window that can't draw — covered, or minimised — runs its turn without a
    /// drawable (`covered_frame`).
    CoveredFrame,
    /// A shown window draws.
    Paint,
}

/// The window as a drain finds it, and what its updates found.
#[derive(Clone, Copy, Debug, Default)]
#[doc(hidden)] pub struct WakeFacts {
    /// The window exists to be asked.
    #[doc(hidden)] pub window: bool,
    /// A macOS launcher, which keeps a cached frame while hidden.
    #[doc(hidden)] pub launcher: bool,
    /// It shows now (`Life::shown`).
    #[doc(hidden)] pub visible: bool,
    /// It showed when the drain began, before this turn's requests.
    #[doc(hidden)] pub was_shown: bool,
    /// An update changed state the view reads.
    #[doc(hidden)] pub changed: bool,
    /// Only updates that changed nothing woke it.
    #[doc(hidden)] pub quiet: bool,
    /// The shown window is covered (`Life::covered`).
    #[doc(hidden)] pub covered: bool,
}

impl WakeWork {
    /// What this drain asks of the window, decided once. A hidden launcher renders a change into
    /// its cached frame however quiet the turn; any other window draws only for a turn that is
    /// not quiet. A window that can't draw — covered, or minimised — runs its turn without a
    /// drawable, and a launcher's cached frame is paced. `minimized` is asked only when the
    /// answer could be a frame, so a quiet turn reads nothing of the window.
    #[doc(hidden)] pub fn of(f: WakeFacts, minimized: impl FnOnce() -> bool) -> WakeWork {
        if !f.window { return WakeWork::Nothing; }
        if f.launcher && !f.visible {
            return if f.changed { WakeWork::HiddenFrame } else { WakeWork::Nothing };
        }
        if f.quiet { return WakeWork::Nothing; }
        // A shown launcher also draws as it shows; any other window draws because it shows.
        let asked = if f.launcher { f.changed || (f.was_shown && f.visible) } else { f.visible };
        if !asked { return WakeWork::Nothing; }
        if (!f.launcher && f.covered) || minimized() { WakeWork::CoveredFrame } else { WakeWork::Paint }
    }
}

/// Whether a turn asks for a frame to take up fonts that arrived or changed.
///
/// `RuntimeCore::follow_font_families` answers yes on every turn until a frame commits, and a
/// window that can't draw — hidden, covered or minimised — commits none. Asking on each of those
/// turns would turn the loop at once until it shows, so it asks once: Windows draws a covered
/// window later (`CoveredDraw`), and the first frame once it shows takes the fonts up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[doc(hidden)] pub struct FontAsk {
    /// It asked while it couldn't draw, for fonts it still lacks.
    asked_unseen: bool,
}

impl FontAsk {
    /// `behind`: it lacks fonts until a frame commits. `draws`: a frame asked for now would draw.
    #[doc(hidden)] pub fn turn(&mut self, behind: bool, draws: bool) -> bool {
        let asks = behind && (draws || !self.asked_unseen);
        self.asked_unseen = behind && !draws;
        asks
    }
}
