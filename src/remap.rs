//! Remap and Layer State Machine.
//! Pure state machine: Physical event -> Remap Action -> Injected Output.
//! Zero dynamic allocations in the input hot path.
//! Handles 1:1 remaps, key combos, custom Fn key layer, and zero stuck-keys tracking.

use crate::socd::{KeyBinding, PhysicalEvent};

/// Maximum remap rules supported per layer.
pub const MAX_REMAP_RULES: usize = 32;
/// Maximum simultaneously held remapped keys.
pub const MAX_HELD_REMAPS: usize = 16;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RemapTarget {
    /// 1:1 Key Remap (e.g. CapsLock -> Left Ctrl).
    Key(KeyBinding),
    /// Key to Modifier + Key combination (e.g. F1 -> Ctrl + C).
    Combo {
        modifier: KeyBinding,
        key: KeyBinding,
    },
    /// Suppress/Disable the key completely (e.g. disable Windows key in games).
    Disabled,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RemapRule {
    pub from: KeyBinding,
    pub to: RemapTarget,
}

impl RemapRule {
    pub const fn new(from: KeyBinding, to: RemapTarget) -> Self {
        Self { from, to }
    }
}

/// DTO for Remap Target serialization/deserialization.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", content = "value")]
pub enum RemapTargetConfig {
    Key { scancode: u16, is_extended: bool, name: String },
    Combo {
        mod_scancode: u16,
        mod_is_extended: bool,
        mod_name: String,
        key_scancode: u16,
        key_is_extended: bool,
        key_name: String,
    },
    Disabled,
}

/// DTO for Remap Rule serialization/deserialization.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RemapRuleConfig {
    pub from_scancode: u16,
    pub from_is_extended: bool,
    pub from_name: String,
    pub to: RemapTargetConfig,
}

impl RemapRuleConfig {
    pub fn to_rule(&self) -> RemapRule {
        let from_static = Box::leak(self.from_name.clone().into_boxed_str());
        let from = KeyBinding::new(self.from_scancode, self.from_is_extended, from_static);
        let to = match &self.to {
            RemapTargetConfig::Key { scancode, is_extended, name } => {
                let name_static = Box::leak(name.clone().into_boxed_str());
                RemapTarget::Key(KeyBinding::new(*scancode, *is_extended, name_static))
            }
            RemapTargetConfig::Combo {
                mod_scancode, mod_is_extended, mod_name,
                key_scancode, key_is_extended, key_name,
            } => {
                let mod_static = Box::leak(mod_name.clone().into_boxed_str());
                let key_static = Box::leak(key_name.clone().into_boxed_str());
                RemapTarget::Combo {
                    modifier: KeyBinding::new(*mod_scancode, *mod_is_extended, mod_static),
                    key: KeyBinding::new(*key_scancode, *key_is_extended, key_static),
                }
            }
            RemapTargetConfig::Disabled => RemapTarget::Disabled,
        };
        RemapRule::new(from, to)
    }

    pub fn from_rule(rule: &RemapRule) -> Self {
        let to_cfg = match rule.to {
            RemapTarget::Key(k) => RemapTargetConfig::Key {
                scancode: k.scancode,
                is_extended: k.is_extended,
                name: k.name.to_string(),
            },
            RemapTarget::Combo { modifier, key } => RemapTargetConfig::Combo {
                mod_scancode: modifier.scancode,
                mod_is_extended: modifier.is_extended,
                mod_name: modifier.name.to_string(),
                key_scancode: key.scancode,
                key_is_extended: key.is_extended,
                key_name: key.name.to_string(),
            },
            RemapTarget::Disabled => RemapTargetConfig::Disabled,
        };
        Self {
            from_scancode: rule.from.scancode,
            from_is_extended: rule.from.is_extended,
            from_name: rule.from.name.to_string(),
            to: to_cfg,
        }
    }
}


/// Output events resulting from Remap & Layer processing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RemapOutput {
    Press(KeyBinding),
    Release(KeyBinding),
}

impl RemapOutput {
    pub const fn key(&self) -> KeyBinding {
        match *self {
            RemapOutput::Press(k) | RemapOutput::Release(k) => k,
        }
    }

    pub const fn is_release(&self) -> bool {
        matches!(self, RemapOutput::Release(_))
    }
}

/// Fixed-capacity list for remap outputs (up to 4 events, zero heap alloc).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RemapOutputList {
    events: [RemapOutput; 4],
    len: usize,
}

impl RemapOutputList {
    pub const fn empty() -> Self {
        Self {
            events: [RemapOutput::Press(KeyBinding::new(0, false, "")); 4],
            len: 0,
        }
    }

    pub fn push(&mut self, event: RemapOutput) {
        if self.len < 4 {
            self.events[self.len] = event;
            self.len += 1;
        }
    }

    pub const fn len(&self) -> usize {
        self.len
    }

    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn as_slice(&self) -> &[RemapOutput] {
        &self.events[..self.len]
    }
}

impl<'a> IntoIterator for &'a RemapOutputList {
    type Item = &'a RemapOutput;
    type IntoIter = std::slice::Iter<'a, RemapOutput>;

    fn into_iter(self) -> Self::IntoIter {
        self.as_slice().iter()
    }
}

/// Result of evaluating a physical event through the Remap & Layer state machine.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RemapAction {
    /// Key is not remapped; pass directly to SOCD engine / Windows.
    PassThrough(PhysicalEvent),
    /// Key was remapped to output sequence.
    Emit(RemapOutputList),
    /// Key was absorbed/consumed (e.g. Fn pressed or Disabled key).
    Consumed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct ActiveRemap {
    physical: KeyBinding,
    target: RemapTarget,
}

/// Pure state machine for Remap & Layer processing.
#[derive(Clone, Debug)]
pub struct RemapEngine {
    pub enabled: bool,
    pub fn_key: Option<KeyBinding>,
    fn_held: bool,
    base_rules: [Option<RemapRule>; MAX_REMAP_RULES],
    base_rules_count: usize,
    fn_rules: [Option<RemapRule>; MAX_REMAP_RULES],
    fn_rules_count: usize,
    held_remaps: [Option<ActiveRemap>; MAX_HELD_REMAPS],
}

impl Default for RemapEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl RemapEngine {
    pub const fn new() -> Self {
        Self {
            enabled: true,
            fn_key: None,
            fn_held: false,
            base_rules: [None; MAX_REMAP_RULES],
            base_rules_count: 0,
            fn_rules: [None; MAX_REMAP_RULES],
            fn_rules_count: 0,
            held_remaps: [None; MAX_HELD_REMAPS],
        }
    }

    pub fn set_fn_key(&mut self, key: Option<KeyBinding>) {
        self.fn_key = key;
        self.fn_held = false;
    }

    pub fn is_fn_active(&self) -> bool {
        self.fn_held
    }

    pub fn clear_rules(&mut self) {
        self.base_rules = [None; MAX_REMAP_RULES];
        self.base_rules_count = 0;
        self.fn_rules = [None; MAX_REMAP_RULES];
        self.fn_rules_count = 0;
    }

    pub fn add_base_rule(&mut self, rule: RemapRule) -> bool {
        for slot in self.base_rules.iter_mut() {
            if let Some(r) = slot {
                if r.from == rule.from {
                    *r = rule;
                    return true;
                }
            } else {
                *slot = Some(rule);
                self.base_rules_count += 1;
                return true;
            }
        }
        false
    }

    pub fn add_fn_rule(&mut self, rule: RemapRule) -> bool {
        for slot in self.fn_rules.iter_mut() {
            if let Some(r) = slot {
                if r.from == rule.from {
                    *r = rule;
                    return true;
                }
            } else {
                *slot = Some(rule);
                self.fn_rules_count += 1;
                return true;
            }
        }
        false
    }

    /// Primary input processing step: zero memory allocations.
    pub fn process(&mut self, event: PhysicalEvent) -> RemapAction {
        if !self.enabled {
            return RemapAction::PassThrough(event);
        }

        // 1. Check if event is the Fn toggle key
        if let Some(fn_k) = self.fn_key {
            if event.key == fn_k {
                self.fn_held = event.down;
                return RemapAction::Consumed;
            }
        }

        // 2. On key release: check if this physical key is currently tracked in held_remaps
        if !event.down {
            for slot in self.held_remaps.iter_mut() {
                if let Some(active) = slot {
                    if active.physical == event.key {
                        let target = active.target;
                        *slot = None;
                        return match target {
                            RemapTarget::Key(k) => {
                                let mut list = RemapOutputList::empty();
                                list.push(RemapOutput::Release(k));
                                RemapAction::Emit(list)
                            }
                            RemapTarget::Combo { modifier, key } => {
                                let mut list = RemapOutputList::empty();
                                list.push(RemapOutput::Release(key));
                                list.push(RemapOutput::Release(modifier));
                                RemapAction::Emit(list)
                            }
                            RemapTarget::Disabled => RemapAction::Consumed,
                        };
                    }
                }
            }
        }

        // 3. Find rule: first check Fn layer (if Fn is held), then Base layer
        let mut matching_rule = None;

        if self.fn_held {
            for rule in self.fn_rules[..self.fn_rules_count].iter().flatten() {
                if rule.from == event.key {
                    matching_rule = Some(rule.to);
                    break;
                }
            }
        }

        if matching_rule.is_none() {
            for rule in self.base_rules[..self.base_rules_count].iter().flatten() {
                if rule.from == event.key {
                    matching_rule = Some(rule.to);
                    break;
                }
            }
        }

        // 4. Apply matched rule
        if let Some(target) = matching_rule {
            if event.down {
                // Record into held_remaps to guarantee clean release even if Fn is released
                for slot in self.held_remaps.iter_mut() {
                    if slot.is_none() {
                        *slot = Some(ActiveRemap {
                            physical: event.key,
                            target,
                        });
                        break;
                    }
                }

                match target {
                    RemapTarget::Key(k) => {
                        let mut list = RemapOutputList::empty();
                        list.push(RemapOutput::Press(k));
                        RemapAction::Emit(list)
                    }
                    RemapTarget::Combo { modifier, key } => {
                        let mut list = RemapOutputList::empty();
                        list.push(RemapOutput::Press(modifier));
                        list.push(RemapOutput::Press(key));
                        RemapAction::Emit(list)
                    }
                    RemapTarget::Disabled => RemapAction::Consumed,
                }
            } else {
                RemapAction::Consumed
            }
        } else {
            RemapAction::PassThrough(event)
        }
    }

    /// Flushes all active held remapped keys (e.g. on focus loss or emergency stop).
    pub fn flush_releases(&mut self) -> RemapOutputList {
        let mut list = RemapOutputList::empty();
        for slot in self.held_remaps.iter_mut() {
            if let Some(active) = slot.take() {
                match active.target {
                    RemapTarget::Key(k) => list.push(RemapOutput::Release(k)),
                    RemapTarget::Combo { modifier, key } => {
                        list.push(RemapOutput::Release(key));
                        list.push(RemapOutput::Release(modifier));
                    }
                    RemapTarget::Disabled => {}
                }
            }
        }
        self.fn_held = false;
        list
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY_CAPS: KeyBinding = KeyBinding::new(0x3A, false, "CapsLock");
    const KEY_LCTRL: KeyBinding = KeyBinding::new(0x1D, false, "LCtrl");
    const KEY_W: KeyBinding = KeyBinding::new(0x11, false, "W");
    const KEY_UP: KeyBinding = KeyBinding::new(0x48, true, "Up");
    const KEY_C: KeyBinding = KeyBinding::new(0x2E, false, "C");

    #[test]
    fn one_to_one_remap_replaces_key() {
        let mut engine = RemapEngine::new();
        engine.add_base_rule(RemapRule::new(KEY_CAPS, RemapTarget::Key(KEY_LCTRL)));

        // Press CapsLock -> Emits LCtrl Down
        let res = engine.process(PhysicalEvent::down(KEY_CAPS));
        let mut expected = RemapOutputList::empty();
        expected.push(RemapOutput::Press(KEY_LCTRL));
        assert_eq!(res, RemapAction::Emit(expected));

        // Release CapsLock -> Emits LCtrl Up
        let res = engine.process(PhysicalEvent::up(KEY_CAPS));
        let mut expected_up = RemapOutputList::empty();
        expected_up.push(RemapOutput::Release(KEY_LCTRL));
        assert_eq!(res, RemapAction::Emit(expected_up));
    }

    #[test]
    fn disabled_key_is_consumed() {
        let mut engine = RemapEngine::new();
        engine.add_base_rule(RemapRule::new(KEY_CAPS, RemapTarget::Disabled));

        assert_eq!(engine.process(PhysicalEvent::down(KEY_CAPS)), RemapAction::Consumed);
        assert_eq!(engine.process(PhysicalEvent::up(KEY_CAPS)), RemapAction::Consumed);
    }

    #[test]
    fn fn_layer_transforms_keys_while_fn_held() {
        let mut engine = RemapEngine::new();
        engine.set_fn_key(Some(KEY_CAPS));
        engine.add_fn_rule(RemapRule::new(KEY_W, RemapTarget::Key(KEY_UP)));

        // Without Fn: W is passed through
        assert_eq!(
            engine.process(PhysicalEvent::down(KEY_W)),
            RemapAction::PassThrough(PhysicalEvent::down(KEY_W))
        );
        assert_eq!(
            engine.process(PhysicalEvent::up(KEY_W)),
            RemapAction::PassThrough(PhysicalEvent::up(KEY_W))
        );

        // Press Fn (CapsLock) -> consumed
        assert_eq!(engine.process(PhysicalEvent::down(KEY_CAPS)), RemapAction::Consumed);
        assert!(engine.is_fn_active());

        // With Fn held: W emits Up Down
        let mut up_list = RemapOutputList::empty();
        up_list.push(RemapOutput::Press(KEY_UP));
        assert_eq!(engine.process(PhysicalEvent::down(KEY_W)), RemapAction::Emit(up_list));

        // Release W -> emits Up Up
        let mut up_release = RemapOutputList::empty();
        up_release.push(RemapOutput::Release(KEY_UP));
        assert_eq!(engine.process(PhysicalEvent::up(KEY_W)), RemapAction::Emit(up_release));

        // Release Fn -> consumed
        assert_eq!(engine.process(PhysicalEvent::up(KEY_CAPS)), RemapAction::Consumed);
        assert!(!engine.is_fn_active());
    }

    #[test]
    fn releasing_fn_while_remapped_key_held_releases_cleanly() {
        let mut engine = RemapEngine::new();
        engine.set_fn_key(Some(KEY_CAPS));
        engine.add_fn_rule(RemapRule::new(KEY_W, RemapTarget::Key(KEY_UP)));

        // 1. Press Fn
        engine.process(PhysicalEvent::down(KEY_CAPS));
        // 2. Press W -> Emits Up down
        engine.process(PhysicalEvent::down(KEY_W));
        // 3. Release Fn while W is STILL physically held
        engine.process(PhysicalEvent::up(KEY_CAPS));

        // 4. User releases W -> Must emit Up UP (not W up!), avoiding stuck keys!
        let mut expected = RemapOutputList::empty();
        expected.push(RemapOutput::Release(KEY_UP));
        let res = engine.process(PhysicalEvent::up(KEY_W));
        assert_eq!(res, RemapAction::Emit(expected));
    }

    #[test]
    fn combo_remap_presses_and_releases_both_keys() {
        let mut engine = RemapEngine::new();
        engine.add_base_rule(RemapRule::new(
            KEY_CAPS,
            RemapTarget::Combo {
                modifier: KEY_LCTRL,
                key: KEY_C,
            },
        ));

        // Press -> emits LCtrl press, C press
        let mut press_expected = RemapOutputList::empty();
        press_expected.push(RemapOutput::Press(KEY_LCTRL));
        press_expected.push(RemapOutput::Press(KEY_C));
        assert_eq!(engine.process(PhysicalEvent::down(KEY_CAPS)), RemapAction::Emit(press_expected));

        // Release -> emits C release, LCtrl release
        let mut release_expected = RemapOutputList::empty();
        release_expected.push(RemapOutput::Release(KEY_C));
        release_expected.push(RemapOutput::Release(KEY_LCTRL));
        assert_eq!(engine.process(PhysicalEvent::up(KEY_CAPS)), RemapAction::Emit(release_expected));
    }

    #[test]
    fn remap_matches_by_scancode_regardless_of_name() {
        let mut engine = RemapEngine::new();
        let key_k_from_cfg = KeyBinding::new(0x25, false, "K");
        let key_l = KeyBinding::new(0x26, false, "L");
        engine.add_base_rule(RemapRule::new(key_k_from_cfg, RemapTarget::Key(key_l)));

        // Event from hook where name might be "Custom"
        let key_k_from_hook = KeyBinding::new(0x25, false, "Custom");
        let action = engine.process(PhysicalEvent::down(key_k_from_hook));

        let mut expected = RemapOutputList::empty();
        expected.push(RemapOutput::Press(key_l));
        assert_eq!(action, RemapAction::Emit(expected));
    }
}
