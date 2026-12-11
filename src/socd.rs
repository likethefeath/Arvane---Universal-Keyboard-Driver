//! SOCD (Simultaneous Opposing Cardinal Directions) cleaning engine.
//! Pure state machine: physical event sequence in -> output event sequence out.
//! Zero I/O in the core engine, fully unit-testable.

use std::fmt;

/// The 4 standard SOCD cleaning modes.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum SocdMode {
    /// Last Input Priority (LIP):
    /// The most recently pressed key wins. When the winner is released while the
    /// opposite key is still physically held, output transfers back to the held key.
    LastInputPriority,

    /// First Input Priority:
    /// The first pressed key retains priority until released. Any opposing input
    /// pressed while the first is held is ignored until the first key is released.
    FirstInputPriority,

    /// Neutral:
    /// When both opposing keys are pressed simultaneously, they cancel each other out
    /// (neither is pressed). When one is released, the remaining held key activates.
    Neutral,

    /// Absolute Priority:
    /// One specific side (Neg or Pos) always takes precedence regardless of press order.
    AbsolutePriority(Side),
}

impl fmt::Display for SocdMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SocdMode::LastInputPriority => write!(f, "Last Input Priority (LIP)"),
            SocdMode::FirstInputPriority => write!(f, "First Input Priority"),
            SocdMode::Neutral => write!(f, "Neutral (Cancel)"),
            SocdMode::AbsolutePriority(side) => write!(f, "Absolute Priority ({side:?})"),
        }
    }
}

/// Identifies opposing sides within a pair (e.g. Left/Right or Up/Down).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Side {
    Neg, // Negative axis (e.g. A, W, Left, Up)
    Pos, // Positive axis (e.g. D, S, Right, Down)
}

impl Side {
    pub const fn other(self) -> Self {
        match self {
            Side::Neg => Side::Pos,
            Side::Pos => Side::Neg,
        }
    }
}

/// Identifies a key by hardware scancode and extended flag.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct KeyBinding {
    pub scancode: u16,
    pub is_extended: bool,
    pub name: &'static str,
}

impl PartialEq for KeyBinding {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.scancode == other.scancode && self.is_extended == other.is_extended
    }
}

impl Eq for KeyBinding {}

impl std::hash::Hash for KeyBinding {
    #[inline]
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.scancode.hash(state);
        self.is_extended.hash(state);
    }
}

impl KeyBinding {
    pub const fn new(scancode: u16, is_extended: bool, name: &'static str) -> Self {
        Self {
            scancode,
            is_extended,
            name,
        }
    }
}

impl fmt::Display for KeyBinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name)
    }
}

// Common default keys
pub const KEY_W: KeyBinding = KeyBinding::new(0x11, false, "W");
pub const KEY_A: KeyBinding = KeyBinding::new(0x1E, false, "A");
pub const KEY_S: KeyBinding = KeyBinding::new(0x1F, false, "S");
pub const KEY_D: KeyBinding = KeyBinding::new(0x20, false, "D");

pub const KEY_UP: KeyBinding = KeyBinding::new(0x48, true, "Up");
pub const KEY_LEFT: KeyBinding = KeyBinding::new(0x4B, true, "Left");
pub const KEY_DOWN: KeyBinding = KeyBinding::new(0x50, true, "Down");
pub const KEY_RIGHT: KeyBinding = KeyBinding::new(0x4D, true, "Right");

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PhysicalEvent {
    pub key: KeyBinding,
    pub down: bool,
}

impl PhysicalEvent {
    pub const fn down(key: KeyBinding) -> Self {
        Self { key, down: true }
    }

    pub const fn up(key: KeyBinding) -> Self {
        Self { key, down: false }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OutputEvent {
    Press(KeyBinding),
    Release(KeyBinding),
}

impl OutputEvent {
    pub fn key(&self) -> KeyBinding {
        match *self {
            OutputEvent::Press(k) | OutputEvent::Release(k) => k,
        }
    }

    pub fn is_up(&self) -> bool {
        matches!(self, OutputEvent::Release(_))
    }

    pub fn format_log(&self) -> String {
        match self {
            OutputEvent::Press(k) => format!("{} click", k.name),
            OutputEvent::Release(k) => format!("{} release", k.name),
        }
    }
}

/// At most 4 output events per physical input sequence.
pub const MAX_OUTPUT_EVENTS: usize = 4;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OutputList {
    events: [OutputEvent; MAX_OUTPUT_EVENTS],
    len: usize,
}

impl OutputList {
    pub const fn empty() -> Self {
        Self {
            events: [OutputEvent::Press(KEY_A); MAX_OUTPUT_EVENTS],
            len: 0,
        }
    }

    pub fn push(&mut self, event: OutputEvent) {
        if self.len < MAX_OUTPUT_EVENTS {
            self.events[self.len] = event;
            self.len += 1;
        }
    }

    pub fn as_slice(&self) -> &[OutputEvent] {
        &self.events[..self.len]
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn format_log(&self) -> String {
        if self.is_empty() {
            return String::new();
        }
        let mut out = String::new();
        for (i, event) in self.as_slice().iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            out.push_str(&event.format_log());
        }
        out
    }
}

impl<'a> IntoIterator for &'a OutputList {
    type Item = OutputEvent;
    type IntoIter = std::iter::Copied<std::slice::Iter<'a, OutputEvent>>;

    fn into_iter(self) -> Self::IntoIter {
        self.as_slice().iter().copied()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ApplyKind {
    Applied,
    RepeatIgnored,
    NoChange,
    Bypassed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ApplyOutcome {
    pub kind: ApplyKind,
    pub events: OutputList,
}

impl ApplyOutcome {
    fn applied(events: OutputList) -> Self {
        let kind = if events.is_empty() {
            ApplyKind::NoChange
        } else {
            ApplyKind::Applied
        };
        Self { kind, events }
    }

    fn repeat_ignored() -> Self {
        Self {
            kind: ApplyKind::RepeatIgnored,
            events: OutputList::empty(),
        }
    }

    fn bypassed() -> Self {
        Self {
            kind: ApplyKind::Bypassed,
            events: OutputList::empty(),
        }
    }
}

/// Represents one pair of opposing cardinal directions.
#[derive(Clone, Debug)]
pub struct SocdPair {
    pub name: String,
    pub neg: KeyBinding,
    pub pos: KeyBinding,
    pub mode: SocdMode,
    neg_held: bool,
    pos_held: bool,
    active: Option<Side>,
}

impl SocdPair {
    pub fn new(
        name: impl Into<String>,
        neg: KeyBinding,
        pos: KeyBinding,
        mode: SocdMode,
    ) -> Self {
        Self {
            name: name.into(),
            neg,
            pos,
            mode,
            neg_held: false,
            pos_held: false,
            active: None,
        }
    }

    pub fn key_for(&self, side: Side) -> KeyBinding {
        match side {
            Side::Neg => self.neg,
            Side::Pos => self.pos,
        }
    }

    pub fn matches(&self, scancode: u16, is_extended: bool) -> Option<Side> {
        if self.neg.scancode == scancode && self.neg.is_extended == is_extended {
            Some(Side::Neg)
        } else if self.pos.scancode == scancode && self.pos.is_extended == is_extended {
            Some(Side::Pos)
        } else {
            None
        }
    }

    pub fn is_held(&self, side: Side) -> bool {
        match side {
            Side::Neg => self.neg_held,
            Side::Pos => self.pos_held,
        }
    }

    fn set_held(&mut self, side: Side, held: bool) {
        match side {
            Side::Neg => self.neg_held = held,
            Side::Pos => self.pos_held = held,
        }
    }

    pub fn active_output(&self) -> Option<Side> {
        self.active
    }

    pub fn apply(&mut self, side: Side, down: bool) -> ApplyOutcome {
        let other = side.other();
        let neg_key = self.neg;
        let pos_key = self.pos;
        let key = move |s: Side| match s {
            Side::Neg => neg_key,
            Side::Pos => pos_key,
        };

        if down {
            // Ignore OS key auto-repeat
            if self.is_held(side) {
                return ApplyOutcome::repeat_ignored();
            }
            self.set_held(side, true);

            let mut events = OutputList::empty();

            match self.mode {
                SocdMode::LastInputPriority => {
                    if let Some(prev) = self.active {
                        if prev != side {
                            events.push(OutputEvent::Release(key(prev)));
                            events.push(OutputEvent::Press(key(side)));
                        }
                    } else {
                        events.push(OutputEvent::Press(key(side)));
                    }
                    self.active = Some(side);
                }

                SocdMode::FirstInputPriority => {
                    if self.active.is_none() {
                        events.push(OutputEvent::Press(key(side)));
                        self.active = Some(side);
                    }
                    // If an active key already exists, ignore second input's output
                }

                SocdMode::Neutral => {
                    if self.is_held(other) {
                        // Both held -> cancel out (release previous active key)
                        if let Some(prev) = self.active {
                            events.push(OutputEvent::Release(key(prev)));
                            self.active = None;
                        }
                    } else {
                        events.push(OutputEvent::Press(key(side)));
                        self.active = Some(side);
                    }
                }

                SocdMode::AbsolutePriority(favored) => {
                    if side == favored {
                        if let Some(prev) = self.active {
                            if prev != favored {
                                events.push(OutputEvent::Release(key(prev)));
                            }
                        }
                        if self.active != Some(favored) {
                            events.push(OutputEvent::Press(key(favored)));
                            self.active = Some(favored);
                        }
                    } else {
                        // Unfavored key pressed
                        if !self.is_held(favored) {
                            events.push(OutputEvent::Press(key(side)));
                            self.active = Some(side);
                        }
                        // If favored is held, unfavored is suppressed
                    }
                }
            }

            ApplyOutcome::applied(events)
        } else {
            // Key release
            if !self.is_held(side) {
                return ApplyOutcome::applied(OutputList::empty());
            }
            self.set_held(side, false);

            let mut events = OutputList::empty();

            match self.mode {
                SocdMode::LastInputPriority => {
                    if self.active == Some(side) {
                        events.push(OutputEvent::Release(key(side)));
                        if self.is_held(other) {
                            events.push(OutputEvent::Press(key(other)));
                            self.active = Some(other);
                        } else {
                            self.active = None;
                        }
                    }
                }

                SocdMode::FirstInputPriority => {
                    if self.active == Some(side) {
                        events.push(OutputEvent::Release(key(side)));
                        if self.is_held(other) {
                            events.push(OutputEvent::Press(key(other)));
                            self.active = Some(other);
                        } else {
                            self.active = None;
                        }
                    }
                }

                SocdMode::Neutral => {
                    if self.active == Some(side) {
                        events.push(OutputEvent::Release(key(side)));
                        self.active = None;
                    } else if self.active.is_none() && self.is_held(other) {
                        // Opposing key was neutralized; now that `side` is released, `other` reactivates
                        events.push(OutputEvent::Press(key(other)));
                        self.active = Some(other);
                    }
                }

                SocdMode::AbsolutePriority(favored) => {
                    if side == favored {
                        if self.active == Some(favored) {
                            events.push(OutputEvent::Release(key(favored)));
                            if self.is_held(other) {
                                events.push(OutputEvent::Press(key(other)));
                                self.active = Some(other);
                            } else {
                                self.active = None;
                            }
                        }
                    } else if self.active == Some(side) {
                        events.push(OutputEvent::Release(key(side)));
                        self.active = None;
                    }
                }
            }

            ApplyOutcome::applied(events)
        }
    }

    /// Releases currently active injected output (if any) and clears held state.
    pub fn release_active(&mut self) -> OutputList {
        let mut events = OutputList::empty();
        if let Some(side) = self.active.take() {
            events.push(OutputEvent::Release(self.key_for(side)));
        }
        self.neg_held = false;
        self.pos_held = false;
        events
    }
}

/// Circular buffer latency statistics in microseconds. Zero dynamic allocations.
#[derive(Clone, Copy, Debug)]
pub struct LatencyStats {
    count: u64,
    total_micros: u64,
    min_micros: u32,
    max_micros: u32,
    recent: [u32; 128],
    recent_len: usize,
    recent_idx: usize,
}

impl Default for LatencyStats {
    fn default() -> Self {
        Self {
            count: 0,
            total_micros: 0,
            min_micros: u32::MAX,
            max_micros: 0,
            recent: [0; 128],
            recent_len: 0,
            recent_idx: 0,
        }
    }
}

impl LatencyStats {
    pub fn record(&mut self, micros: u32) {
        self.count += 1;
        self.total_micros += micros as u64;
        if micros < self.min_micros {
            self.min_micros = micros;
        }
        if micros > self.max_micros {
            self.max_micros = micros;
        }

        self.recent[self.recent_idx] = micros;
        self.recent_idx = (self.recent_idx + 1) % self.recent.len();
        if self.recent_len < self.recent.len() {
            self.recent_len += 1;
        }
    }

    pub fn avg_micros(&self) -> f64 {
        if self.count == 0 {
            0.0
        } else {
            self.total_micros as f64 / self.count as f64
        }
    }

    pub fn p99_micros(&self) -> u32 {
        if self.recent_len == 0 {
            return 0;
        }
        let mut buf = [0u32; 128];
        buf[..self.recent_len].copy_from_slice(&self.recent[..self.recent_len]);
        let slice = &mut buf[..self.recent_len];
        slice.sort_unstable();
        let idx = ((self.recent_len as f64 * 0.99).ceil() as usize).saturating_sub(1);
        slice[idx.min(self.recent_len - 1)]
    }

    pub fn min_micros(&self) -> u32 {
        if self.count == 0 {
            0
        } else {
            self.min_micros
        }
    }

    pub fn max_micros(&self) -> u32 {
        self.max_micros
    }

    pub fn count(&self) -> u64 {
        self.count
    }
}

/// Serializable DTO for UI pair configuration.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SocdPairDto {
    pub name: String,
    pub neg_name: String,
    pub pos_name: String,
    pub mode: SocdMode,
}

/// Serializable DTO for latency metrics.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct LatencyStatsDto {
    pub count: u64,
    pub min_micros: u32,
    pub max_micros: u32,
    pub avg_micros: f64,
    pub p99_micros: u32,
}

/// Arvane SOCD Engine managing multiple pairs and global toggle.
pub struct SocdEngine {
    pairs: Vec<SocdPair>,
    enabled: bool,
    stats: LatencyStats,
}

impl Default for SocdEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl SocdEngine {
    /// Creates an engine with default WASD and Arrow key pairs in Last Input Priority mode.
    pub fn new() -> Self {
        Self {
            pairs: vec![
                SocdPair::new("A/D", KEY_A, KEY_D, SocdMode::LastInputPriority),
                SocdPair::new("W/S", KEY_W, KEY_S, SocdMode::LastInputPriority),
                SocdPair::new("Left/Right", KEY_LEFT, KEY_RIGHT, SocdMode::LastInputPriority),
                SocdPair::new("Up/Down", KEY_UP, KEY_DOWN, SocdMode::LastInputPriority),
            ],
            enabled: true,
            stats: LatencyStats::default(),
        }
    }

    pub fn with_pairs(pairs: Vec<SocdPair>) -> Self {
        Self {
            pairs,
            enabled: true,
            stats: LatencyStats::default(),
        }
    }

    pub fn pairs(&self) -> &[SocdPair] {
        &self.pairs
    }

    pub fn pairs_mut(&mut self) -> &mut [SocdPair] {
        &mut self.pairs
    }

    pub fn to_dto(&self) -> Vec<SocdPairDto> {
        self.pairs
            .iter()
            .map(|p| SocdPairDto {
                name: p.name.clone(),
                neg_name: p.neg.name.to_string(),
                pos_name: p.pos.name.to_string(),
                mode: p.mode,
            })
            .collect()
    }

    pub fn set_pairs(&mut self, pairs: Vec<SocdPair>) -> OutputList {
        let flush = self.release_all();
        self.pairs = pairs;
        flush
    }

    pub fn set_pair_mode(&mut self, pair_name: &str, mode: SocdMode) -> OutputList {
        if let Some(pair) = self.pairs.iter_mut().find(|p| p.name == pair_name) {
            let flush = pair.release_active();
            pair.mode = mode;
            flush
        } else {
            OutputList::empty()
        }
    }

    pub fn stats_dto(&self) -> LatencyStatsDto {
        LatencyStatsDto {
            count: self.stats.count(),
            min_micros: self.stats.min_micros(),
            max_micros: self.stats.max_micros(),
            avg_micros: self.stats.avg_micros(),
            p99_micros: self.stats.p99_micros(),
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Sets global enabled state. When disabling, returns release events for all active outputs.
    pub fn set_enabled(&mut self, enabled: bool) -> OutputList {
        if self.enabled == enabled {
            return OutputList::empty();
        }
        self.enabled = enabled;
        if !enabled {
            self.release_all()
        } else {
            OutputList::empty()
        }
    }

    /// Toggles enabled state on/off. Returns any cleanup events needed when turning off.
    pub fn toggle_enabled(&mut self) -> (bool, OutputList) {
        let new_state = !self.enabled;
        let events = self.set_enabled(new_state);
        (new_state, events)
    }

    /// Finds matching pair for a physical key.
    pub fn find_pair(&self, scancode: u16, is_extended: bool) -> Option<(usize, Side)> {
        for (idx, pair) in self.pairs.iter().enumerate() {
            if let Some(side) = pair.matches(scancode, is_extended) {
                return Some((idx, side));
            }
        }
        None
    }

    /// Applies a physical key event to the matching SOCD pair.
    pub fn apply(&mut self, event: PhysicalEvent) -> ApplyOutcome {
        if !self.enabled {
            return ApplyOutcome::bypassed();
        }

        if let Some((idx, side)) = self.find_pair(event.key.scancode, event.key.is_extended) {
            self.pairs[idx].apply(side, event.down)
        } else {
            ApplyOutcome::bypassed()
        }
    }

    /// Releases all currently injected outputs and clears held states across all pairs.
    pub fn release_all(&mut self) -> OutputList {
        let mut all_events = OutputList::empty();
        for pair in &mut self.pairs {
            for event in pair.release_active().as_slice() {
                all_events.push(*event);
            }
        }
        all_events
    }

    pub fn record_latency(&mut self, micros: u32) {
        self.stats.record(micros);
    }

    pub fn stats(&self) -> &LatencyStats {
        &self.stats
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn collect_pair(pair: &mut SocdPair, events: &[(Side, bool)]) -> Vec<OutputEvent> {
        let mut out = Vec::new();
        for &(side, down) in events {
            let res = pair.apply(side, down);
            out.extend(res.events.as_slice());
        }
        out
    }

    // --- Mode 1: Last Input Priority Tests ---

    #[test]
    fn lip_press_a_press_d_release_d_reactivates_a() {
        let mut pair = SocdPair::new("A/D", KEY_A, KEY_D, SocdMode::LastInputPriority);
        let out = collect_pair(
            &mut pair,
            &[
                (Side::Neg, true),  // Press A
                (Side::Pos, true),  // Press D
                (Side::Pos, false), // Release D
            ],
        );
        assert_eq!(
            out,
            [
                OutputEvent::Press(KEY_A),
                OutputEvent::Release(KEY_A),
                OutputEvent::Press(KEY_D),
                OutputEvent::Release(KEY_D),
                OutputEvent::Press(KEY_A),
            ]
        );
    }

    #[test]
    fn lip_release_non_winner_does_not_change_output() {
        let mut pair = SocdPair::new("A/D", KEY_A, KEY_D, SocdMode::LastInputPriority);
        collect_pair(&mut pair, &[(Side::Neg, true), (Side::Pos, true)]);
        let res = pair.apply(Side::Neg, false); // Release A while D is winner
        assert_eq!(res.kind, ApplyKind::NoChange);
        assert!(res.events.is_empty());
        assert_eq!(pair.active_output(), Some(Side::Pos));
    }

    #[test]
    fn lip_os_repeat_is_ignored() {
        let mut pair = SocdPair::new("A/D", KEY_A, KEY_D, SocdMode::LastInputPriority);
        let first = pair.apply(Side::Neg, true);
        assert_eq!(first.kind, ApplyKind::Applied);

        let repeat = pair.apply(Side::Neg, true);
        assert_eq!(repeat.kind, ApplyKind::RepeatIgnored);
        assert!(repeat.events.is_empty());
    }

    // --- Mode 2: First Input Priority Tests ---

    #[test]
    fn fip_first_press_wins_until_released() {
        let mut pair = SocdPair::new("A/D", KEY_A, KEY_D, SocdMode::FirstInputPriority);

        // Press A -> A down
        let r1 = pair.apply(Side::Neg, true);
        assert_eq!(r1.events.as_slice(), &[OutputEvent::Press(KEY_A)]);

        // Press D while A is held -> ignored
        let r2 = pair.apply(Side::Pos, true);
        assert_eq!(r2.kind, ApplyKind::NoChange);
        assert!(r2.events.is_empty());

        // Release A while D is held -> A up, D down
        let r3 = pair.apply(Side::Neg, false);
        assert_eq!(
            r3.events.as_slice(),
            &[OutputEvent::Release(KEY_A), OutputEvent::Press(KEY_D)]
        );

        // Release D -> D up
        let r4 = pair.apply(Side::Pos, false);
        assert_eq!(r4.events.as_slice(), &[OutputEvent::Release(KEY_D)]);
    }

    #[test]
    fn fip_releasing_second_input_first_causes_no_change() {
        let mut pair = SocdPair::new("A/D", KEY_A, KEY_D, SocdMode::FirstInputPriority);
        pair.apply(Side::Neg, true); // Press A
        pair.apply(Side::Pos, true); // Press D (ignored)

        // Release D while A still held -> no change
        let res = pair.apply(Side::Pos, false);
        assert_eq!(res.kind, ApplyKind::NoChange);
        assert_eq!(pair.active_output(), Some(Side::Neg));
    }

    // --- Mode 3: Neutral Tests ---

    #[test]
    fn neutral_cancels_when_both_pressed() {
        let mut pair = SocdPair::new("A/D", KEY_A, KEY_D, SocdMode::Neutral);

        // Press A -> A down
        let r1 = pair.apply(Side::Neg, true);
        assert_eq!(r1.events.as_slice(), &[OutputEvent::Press(KEY_A)]);

        // Press D -> A up (neutralized)
        let r2 = pair.apply(Side::Pos, true);
        assert_eq!(r2.events.as_slice(), &[OutputEvent::Release(KEY_A)]);
        assert_eq!(pair.active_output(), None);

        // Release D while A is held -> A down (reactivates)
        let r3 = pair.apply(Side::Pos, false);
        assert_eq!(r3.events.as_slice(), &[OutputEvent::Press(KEY_A)]);
        assert_eq!(pair.active_output(), Some(Side::Neg));

        // Release A -> A up
        let r4 = pair.apply(Side::Neg, false);
        assert_eq!(r4.events.as_slice(), &[OutputEvent::Release(KEY_A)]);
        assert_eq!(pair.active_output(), None);
    }

    #[test]
    fn neutral_release_first_pressed_activates_second() {
        let mut pair = SocdPair::new("A/D", KEY_A, KEY_D, SocdMode::Neutral);
        pair.apply(Side::Neg, true); // Press A
        pair.apply(Side::Pos, true); // Press D (neutral)

        // Release A while D held -> D down
        let res = pair.apply(Side::Neg, false);
        assert_eq!(res.events.as_slice(), &[OutputEvent::Press(KEY_D)]);
        assert_eq!(pair.active_output(), Some(Side::Pos));
    }

    // --- Mode 4: Absolute Priority Tests ---

    #[test]
    fn absolute_priority_pos_wins_regardless_of_order() {
        let mut pair =
            SocdPair::new("A/D", KEY_A, KEY_D, SocdMode::AbsolutePriority(Side::Pos));

        // Press Neg (A) -> A down
        let r1 = pair.apply(Side::Neg, true);
        assert_eq!(r1.events.as_slice(), &[OutputEvent::Press(KEY_A)]);

        // Press Pos (D) -> A up, D down
        let r2 = pair.apply(Side::Pos, true);
        assert_eq!(
            r2.events.as_slice(),
            &[OutputEvent::Release(KEY_A), OutputEvent::Press(KEY_D)]
        );

        // Release Pos (D) while A held -> D up, A down
        let r3 = pair.apply(Side::Pos, false);
        assert_eq!(
            r3.events.as_slice(),
            &[OutputEvent::Release(KEY_D), OutputEvent::Press(KEY_A)]
        );
    }

    #[test]
    fn absolute_priority_favored_pressed_first_suppresses_opposite() {
        let mut pair =
            SocdPair::new("A/D", KEY_A, KEY_D, SocdMode::AbsolutePriority(Side::Pos));

        // Press Pos (D) -> D down
        pair.apply(Side::Pos, true);

        // Press Neg (A) -> ignored because Pos has absolute priority
        let res = pair.apply(Side::Neg, true);
        assert_eq!(res.kind, ApplyKind::NoChange);
        assert_eq!(pair.active_output(), Some(Side::Pos));

        // Release Neg (A) -> ignored
        let res2 = pair.apply(Side::Neg, false);
        assert_eq!(res2.kind, ApplyKind::NoChange);
        assert_eq!(pair.active_output(), Some(Side::Pos));
    }

    // --- Engine & Multi-Pair Integration Tests ---

    #[test]
    fn engine_handles_independent_pairs_and_arrow_keys() {
        let mut engine = SocdEngine::new();

        let r1 = engine.apply(PhysicalEvent::down(KEY_A));
        let r2 = engine.apply(PhysicalEvent::down(KEY_LEFT));
        let r3 = engine.apply(PhysicalEvent::down(KEY_D));

        assert_eq!(r1.events.as_slice(), &[OutputEvent::Press(KEY_A)]);
        assert_eq!(r2.events.as_slice(), &[OutputEvent::Press(KEY_LEFT)]);
        assert_eq!(
            r3.events.as_slice(),
            &[OutputEvent::Release(KEY_A), OutputEvent::Press(KEY_D)]
        );
    }

    #[test]
    fn engine_toggle_releases_active_keys() {
        let mut engine = SocdEngine::new();
        engine.apply(PhysicalEvent::down(KEY_A));
        engine.apply(PhysicalEvent::down(KEY_UP));

        let (new_state, cleanup) = engine.toggle_enabled();
        assert!(!new_state);
        assert_eq!(
            cleanup.as_slice(),
            &[OutputEvent::Release(KEY_A), OutputEvent::Release(KEY_UP)]
        );

        // While disabled, inputs are bypassed
        let bypassed = engine.apply(PhysicalEvent::down(KEY_A));
        assert_eq!(bypassed.kind, ApplyKind::Bypassed);
    }

    #[test]
    fn latency_stats_tracks_measurements() {
        let mut stats = LatencyStats::default();
        stats.record(10);
        stats.record(20);
        stats.record(30);

        assert_eq!(stats.count(), 3);
        assert_eq!(stats.min_micros(), 10);
        assert_eq!(stats.max_micros(), 30);
        assert_eq!(stats.avg_micros(), 20.0);
        assert!(stats.p99_micros() >= 20);
    }

    #[test]
    fn key_binding_equality_ignores_name_difference() {
        let key_k_rule = KeyBinding::new(0x25, false, "K");
        let key_k_hook = KeyBinding::new(0x25, false, "Custom");
        assert_eq!(key_k_rule, key_k_hook);
    }

    #[test]
    fn custom_pairs_such_as_qe_and_nm_work_correctly() {
        let key_q = KeyBinding::new(0x10, false, "Q");
        let key_e = KeyBinding::new(0x12, false, "E");
        let key_n = KeyBinding::new(0x31, false, "N");
        let key_m = KeyBinding::new(0x32, false, "M");

        let mut engine = SocdEngine::with_pairs(vec![
            SocdPair::new("Q/E", key_q, key_e, SocdMode::LastInputPriority),
            SocdPair::new("N/M", key_n, key_m, SocdMode::Neutral),
        ]);

        // Press Q then E in LIP
        let r1 = engine.apply(PhysicalEvent::down(key_q));
        assert_eq!(r1.events.as_slice(), &[OutputEvent::Press(key_q)]);
        let r2 = engine.apply(PhysicalEvent::down(key_e));
        assert_eq!(
            r2.events.as_slice(),
            &[OutputEvent::Release(key_q), OutputEvent::Press(key_e)]
        );

        // Press N then M in Neutral (cancels out)
        let r3 = engine.apply(PhysicalEvent::down(key_n));
        assert_eq!(r3.events.as_slice(), &[OutputEvent::Press(key_n)]);
        let r4 = engine.apply(PhysicalEvent::down(key_m));
        assert_eq!(r4.events.as_slice(), &[OutputEvent::Release(key_n)]);
    }
}
