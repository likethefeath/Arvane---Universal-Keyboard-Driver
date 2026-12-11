/**
 * Arvane Configurator & Visual Keyboard Controller
 * Universal Keyboard Software Driver
 */

(function () {
  const invoke = async (cmd, args = {}) => {
    try {
      if (window.__TAURI__?.core?.invoke) {
        return await window.__TAURI__.core.invoke(cmd, args);
      }
      if (window.__TAURI__?.invoke) {
        return await window.__TAURI__.invoke(cmd, args);
      }
      if (window.__TAURI_INTERNALS__?.invoke) {
        return await window.__TAURI_INTERNALS__.invoke(cmd, args);
      }
    } catch (e) {
      console.warn(`Tauri invoke error on '${cmd}':`, e);
      throw e;
    }
    return mockInvoke(cmd, args);
  };

  const listen = (evt, cb) => {
    if (window.__TAURI__?.event?.listen) {
      return window.__TAURI__.event.listen(evt, cb);
    }
    return Promise.resolve(() => {});
  };

  // Color Palette for Pairs (Luxury Monochrome: White, Silver, Slate Grays)
  const PAIR_COLORS = ['#ffffff', '#e2e8f0', '#cbd5e1', '#94a3b8', '#f8fafc', '#d1d5db', '#e5e7eb', '#cbd5e1'];
  const PAIR_FG = ['#ffffff', '#f8fafc', '#f1f5f9', '#e2e8f0', '#ffffff', '#f8fafc', '#f1f5f9', '#e2e8f0'];

  // SOCD Modes
  const SOCD_MODES = [
    { id: 'LastInputPriority', name: 'Last Input', desc: 'Last pressed key takes priority (Snap Tap)' },
    { id: 'FirstInputPriority', name: 'First Input', desc: 'First pressed key wins until released' },
    { id: 'Neutral', name: 'Neutral', desc: 'Both keys cancel out (Neutral 0)' },
    { id: 'AbsolutePriority', name: 'Absolute', desc: 'First key always takes absolute priority' }
  ];

  // 104-Key Visual Keyboard Key Definitions
  const kk = (id, label, u, name, tall, scancode, ext) => ({
    id,
    label: label || id,
    u: u || 1,
    name: name || label || id,
    tall: !!tall,
    scancode: scancode || 0,
    ext: !!ext
  });
  const sp = (u) => ({ id: null, label: '', u, spacer: true });

  const KEYBOARD_LAYOUT = [
    // Row 0: F-Keys
    [
      kk('Esc', 'Esc', 1, 'Escape', false, 0x01, false),
      sp(1),
      kk('F1', 'F1', 1, 'F1', false, 0x3B, false),
      kk('F2', 'F2', 1, 'F2', false, 0x3C, false),
      kk('F3', 'F3', 1, 'F3', false, 0x3D, false),
      kk('F4', 'F4', 1, 'F4', false, 0x3E, false),
      sp(0.5),
      kk('F5', 'F5', 1, 'F5', false, 0x3F, false),
      kk('F6', 'F6', 1, 'F6', false, 0x40, false),
      kk('F7', 'F7', 1, 'F7', false, 0x41, false),
      kk('F8', 'F8', 1, 'F8', false, 0x42, false),
      sp(0.5),
      kk('F9', 'F9', 1, 'F9', false, 0x43, false),
      kk('F10', 'F10', 1, 'F10', false, 0x44, false),
      kk('F11', 'F11', 1, 'F11', false, 0x57, false),
      kk('F12', 'F12', 1, 'F12', false, 0x58, false),
      sp(0.25),
      kk('PrtSc', 'Prt', 1, 'PrintScreen', false, 0x37, true),
      kk('ScrLk', 'Scr', 1, 'ScrollLock', false, 0x46, false),
      kk('Pause', 'Pse', 1, 'Pause', false, 0x45, false)
    ],
    // Row 1: Numbers & Nav Top & Numpad Top
    [
      kk('`', '`', 1, '`', false, 0x29, false),
      kk('1', '1', 1, '1', false, 0x02, false),
      kk('2', '2', 1, '2', false, 0x03, false),
      kk('3', '3', 1, '3', false, 0x04, false),
      kk('4', '4', 1, '4', false, 0x05, false),
      kk('5', '5', 1, '5', false, 0x06, false),
      kk('6', '6', 1, '6', false, 0x07, false),
      kk('7', '7', 1, '7', false, 0x08, false),
      kk('8', '8', 1, '8', false, 0x09, false),
      kk('9', '9', 1, '9', false, 0x0A, false),
      kk('0', '0', 1, '0', false, 0x0B, false),
      kk('-', '-', 1, '-', false, 0x0C, false),
      kk('=', '=', 1, '=', false, 0x0D, false),
      kk('Bksp', 'Bksp', 2, 'Backspace', false, 0x0E, false),
      sp(0.25),
      kk('Ins', 'Ins', 1, 'Insert', false, 0x52, true),
      kk('Home', 'Home', 1, 'Home', false, 0x47, true),
      kk('PgUp', 'PgUp', 1, 'PageUp', false, 0x49, true),
      sp(0.25),
      kk('NLk', 'Num', 1, 'NumLock', false, 0x45, false),
      kk('N/', '/', 1, 'Num /', false, 0x35, true),
      kk('N*', '*', 1, 'Num *', false, 0x37, false),
      kk('N-', '-', 1, 'Num -', false, 0x4A, false)
    ],
    // Row 2: QWERTY
    [
      kk('Tab', 'Tab', 1.5, 'Tab', false, 0x0F, false),
      kk('Q', 'Q', 1, 'Q', false, 0x10, false),
      kk('W', 'W', 1, 'W', false, 0x11, false),
      kk('E', 'E', 1, 'E', false, 0x12, false),
      kk('R', 'R', 1, 'R', false, 0x13, false),
      kk('T', 'T', 1, 'T', false, 0x14, false),
      kk('Y', 'Y', 1, 'Y', false, 0x15, false),
      kk('U', 'U', 1, 'U', false, 0x16, false),
      kk('I', 'I', 1, 'I', false, 0x17, false),
      kk('O', 'O', 1, 'O', false, 0x18, false),
      kk('P', 'P', 1, 'P', false, 0x19, false),
      kk('[', '[', 1, '[', false, 0x1A, false),
      kk(']', ']', 1, ']', false, 0x1B, false),
      kk('\\', '\\', 1.5, '\\', false, 0x2B, false),
      sp(0.25),
      kk('Del', 'Del', 1, 'Delete', false, 0x53, true),
      kk('End', 'End', 1, 'End', false, 0x4F, true),
      kk('PgDn', 'PgDn', 1, 'PageDown', false, 0x51, true),
      sp(0.25),
      kk('N7', '7', 1, 'Num 7', false, 0x47, false),
      kk('N8', '8', 1, 'Num 8', false, 0x48, false),
      kk('N9', '9', 1, 'Num 9', false, 0x49, false),
      kk('N+', '+', 1, 'Num +', true, 0x4E, false)
    ],
    // Row 3: ASDF
    [
      kk('Caps', 'Caps', 1.75, 'CapsLock', false, 0x3A, false),
      kk('A', 'A', 1, 'A', false, 0x1E, false),
      kk('S', 'S', 1, 'S', false, 0x1F, false),
      kk('D', 'D', 1, 'D', false, 0x20, false),
      kk('F', 'F', 1, 'F', false, 0x21, false),
      kk('G', 'G', 1, 'G', false, 0x22, false),
      kk('H', 'H', 1, 'H', false, 0x23, false),
      kk('J', 'J', 1, 'J', false, 0x24, false),
      kk('K', 'K', 1, 'K', false, 0x25, false),
      kk('L', 'L', 1, 'L', false, 0x26, false),
      kk(';', ';', 1, ';', false, 0x27, false),
      kk("'", "'", 1, "'", false, 0x28, false),
      kk('Enter', 'Enter', 2.25, 'Enter', false, 0x1C, false),
      sp(0.25),
      sp(3.25),
      kk('N4', '4', 1, 'Num 4', false, 0x4B, false),
      kk('N5', '5', 1, 'Num 5', false, 0x4C, false),
      kk('N6', '6', 1, 'Num 6', false, 0x4D, false)
    ],
    // Row 4: ZXCV & Arrows & Numpad Enter
    [
      kk('LShift', 'Shift', 2.25, 'L Shift', false, 0x2A, false),
      kk('Z', 'Z', 1, 'Z', false, 0x2C, false),
      kk('X', 'X', 1, 'X', false, 0x2D, false),
      kk('C', 'C', 1, 'C', false, 0x2E, false),
      kk('V', 'V', 1, 'V', false, 0x2F, false),
      kk('B', 'B', 1, 'B', false, 0x30, false),
      kk('N', 'N', 1, 'N', false, 0x31, false),
      kk('M', 'M', 1, 'M', false, 0x32, false),
      kk(',', ',', 1, ',', false, 0x33, false),
      kk('.', '.', 1, '.', false, 0x34, false),
      kk('/', '/', 1, '/', false, 0x35, false),
      kk('RShift', 'Shift', 2.75, 'R Shift', false, 0x36, false),
      sp(0.25),
      sp(1),
      kk('Up', '↑', 1, 'Up Arrow', false, 0x48, true),
      sp(1),
      sp(0.25),
      kk('N1', '1', 1, 'Num 1', false, 0x4F, false),
      kk('N2', '2', 1, 'Num 2', false, 0x50, false),
      kk('N3', '3', 1, 'Num 3', false, 0x51, false),
      kk('NEnter', 'Ent', 1, 'Num Enter', true, 0x1C, true)
    ],
    // Row 5: Modifiers, Space, Arrows, Numpad 0
    [
      kk('LCtrl', 'Ctrl', 1.25, 'L Ctrl', false, 0x1D, false),
      kk('Win', 'Win', 1.25, 'Windows', false, 0x5B, true),
      kk('LAlt', 'Alt', 1.25, 'L Alt', false, 0x38, false),
      kk('Space', 'Space', 6.25, 'Space', false, 0x39, false),
      kk('RAlt', 'Alt', 1.25, 'R Alt', false, 0x38, true),
      kk('Fn', 'Fn', 1.25, 'Fn Key', false, 0x3A, false),
      kk('Menu', 'Menu', 1.25, 'Menu', false, 0x5D, true),
      kk('RCtrl', 'Ctrl', 1.25, 'R Ctrl', false, 0x1D, true),
      sp(0.25),
      kk('Left', '←', 1, 'Left Arrow', false, 0x4B, true),
      kk('Down', '↓', 1, 'Down Arrow', false, 0x50, true),
      kk('Right', '→', 1, 'Right Arrow', false, 0x4D, true),
      sp(0.25),
      kk('N0', '0', 2, 'Num 0', false, 0x52, false),
      kk('N.', '.', 1, 'Num .', false, 0x53, false),
      sp(1)
    ]
  ];

  // Quick lookup from ID to Key object
  const KEY_DICT = {};
  KEYBOARD_LAYOUT.forEach(r => r.forEach(k => {
    if (k.id) KEY_DICT[k.id] = k;
  }));

  // Register Mouse Buttons for Macros (Mouse 4, Mouse 5, Middle Click, Right Click, Left Click)
  const MOUSE_BUTTONS = [
    { id: 'Mouse 4', label: 'M4', name: 'Mouse 4', scancode: 0xF001, ext: false },
    { id: 'Mouse 5', label: 'M5', name: 'Mouse 5', scancode: 0xF002, ext: false },
    { id: 'Middle Click', label: 'M3', name: 'Middle Click', scancode: 0xF003, ext: false },
    { id: 'Right Click', label: 'M2', name: 'Right Click', scancode: 0xF004, ext: false },
    { id: 'Left Click', label: 'M1', name: 'Left Click', scancode: 0xF005, ext: false },
  ];
  MOUSE_BUTTONS.forEach(mb => {
    KEY_DICT[mb.id] = mb;
    KEY_DICT[mb.id.toUpperCase()] = mb;
    KEY_DICT[mb.id.toLowerCase()] = mb;
  });
  KEY_DICT['Mouse4'] = KEY_DICT['Mouse 4'];
  KEY_DICT['M4'] = KEY_DICT['Mouse 4'];
  KEY_DICT['XButton1'] = KEY_DICT['Mouse 4'];
  KEY_DICT['Mouse5'] = KEY_DICT['Mouse 5'];
  KEY_DICT['M5'] = KEY_DICT['Mouse 5'];
  KEY_DICT['XButton2'] = KEY_DICT['Mouse 5'];
  KEY_DICT['M3'] = KEY_DICT['Middle Click'];
  KEY_DICT['MButton'] = KEY_DICT['Middle Click'];
  KEY_DICT['Middle'] = KEY_DICT['Middle Click'];
  KEY_DICT['M2'] = KEY_DICT['Right Click'];
  KEY_DICT['RButton'] = KEY_DICT['Right Click'];
  KEY_DICT['M1'] = KEY_DICT['Left Click'];
  KEY_DICT['LButton'] = KEY_DICT['Left Click'];

  // Register Numpad Aliases
  const NUMPAD_ALIASES = [
    { ids: ['N0', 'Num 0', 'Num0', 'Numpad 0', 'Numpad0'], target: 'N0' },
    { ids: ['N1', 'Num 1', 'Num1', 'Numpad 1', 'Numpad1'], target: 'N1' },
    { ids: ['N2', 'Num 2', 'Num2', 'Numpad 2', 'Numpad2'], target: 'N2' },
    { ids: ['N3', 'Num 3', 'Num3', 'Numpad 3', 'Numpad3'], target: 'N3' },
    { ids: ['N4', 'Num 4', 'Num4', 'Numpad 4', 'Numpad4'], target: 'N4' },
    { ids: ['N5', 'Num 5', 'Num5', 'Numpad 5', 'Numpad5'], target: 'N5' },
    { ids: ['N6', 'Num 6', 'Num6', 'Numpad 6', 'Numpad6'], target: 'N6' },
    { ids: ['N7', 'Num 7', 'Num7', 'Numpad 7', 'Numpad7'], target: 'N7' },
    { ids: ['N8', 'Num 8', 'Num8', 'Numpad 8', 'Numpad8'], target: 'N8' },
    { ids: ['N9', 'Num 9', 'Num9', 'Numpad 9', 'Numpad9'], target: 'N9' },
    { ids: ['N/', 'Num /', 'Num/', 'Numpad /', 'Numpad/', 'NumpadDivide'], target: 'N/' },
    { ids: ['N*', 'Num *', 'Num*', 'Numpad *', 'Numpad*', 'NumpadMultiply'], target: 'N*' },
    { ids: ['N-', 'Num -', 'Num-', 'Numpad -', 'Numpad-', 'NumpadSubtract'], target: 'N-' },
    { ids: ['N+', 'Num +', 'Num+', 'Numpad +', 'Numpad+', 'NumpadAdd'], target: 'N+' },
    { ids: ['N.', 'Num .', 'Num.', 'Numpad .', 'Numpad.', 'NumpadDecimal'], target: 'N.' },
    { ids: ['NEnter', 'Num Enter', 'NumEnter', 'Numpad Enter', 'NumpadEnter'], target: 'NEnter' },
    { ids: ['NLk', 'NumLock', 'Num Lock', 'NLOCK'], target: 'NLk' },
  ];
  NUMPAD_ALIASES.forEach(group => {
    const targetObj = KEY_DICT[group.target];
    if (targetObj) {
      group.ids.forEach(alias => {
        KEY_DICT[alias] = targetObj;
        KEY_DICT[alias.toUpperCase()] = targetObj;
        KEY_DICT[alias.toLowerCase()] = targetObj;
      });
    }
  });

  function resolveKeyByName(rawName) {
    if (!rawName) return null;
    const trimmed = String(rawName).trim();
    if (!trimmed) return null;

    if (KEY_DICT[trimmed]) return KEY_DICT[trimmed];
    if (KEY_DICT[trimmed.toUpperCase()]) return KEY_DICT[trimmed.toUpperCase()];

    const lower = trimmed.toLowerCase();
    for (const k in KEY_DICT) {
      if (k.toLowerCase() === lower || (KEY_DICT[k].name && KEY_DICT[k].name.toLowerCase() === lower)) {
        return KEY_DICT[k];
      }
    }

    if (trimmed.length === 1) {
      const ch = trimmed.toUpperCase();
      if (KEY_DICT[ch]) return KEY_DICT[ch];
      const code = ch.charCodeAt(0);
      return { id: ch, label: ch, name: ch, scancode: code, ext: false };
    }

    return { id: trimmed, label: trimmed, name: trimmed, scancode: 0x3F, ext: false };
  }

  // Application State
  let appState = {
    currentTab: 'socd', // 'socd', 'remap', 'profiles', 'macros'
    engineEnabled: true,
    pairs: [],
    selectedPairIdx: 0,
    selectedSlot: 0, // 0 for Tombol 1, 1 for Tombol 2

    // Remap state
    remapLayer: 'base', // 'base' or 'fn'
    remaps: [],
    selectedRemapIdx: 0,
    selectedRemapSlot: 0, // 0 for Dari, 1 for Jadi

    // Profiles state
    profiles: [],
    activeProfileId: 'default',
    selectedProfileIdx: 0,
    autoGameSwitch: true,

    // Macros state
    macros: [],
    selectedMacroIdx: 0,

    devices: [],
    activeDeviceTitle: 'Built-in Keyboard'
  };

  // DOM Elements
  const navTabBtns = document.querySelectorAll('.nav-tab-btn');
  const tabViews = document.querySelectorAll('.tab-view');
  const pairsListContainer = document.getElementById('pairs-list-container');
  const btnAddPair = document.getElementById('btn-add-pair');
  const btnDeletePair = document.getElementById('btn-delete-pair');
  const slotBtn0 = document.getElementById('slot-btn-0');
  const slotBtn1 = document.getElementById('slot-btn-1');
  const socdHintText = document.getElementById('socd-hint-text');
  const modeCards = document.querySelectorAll('.mode-card[data-mode]');
  const btnSocdToggle = document.getElementById('btn-socd-toggle');
  const socdToggleText = document.getElementById('socd-toggle-text');
  const visualKeyboardFrame = document.getElementById('visual-keyboard-frame');
  const deviceSelect = document.getElementById('device-select');
  const btnDetectDevice = document.getElementById('btn-detect-device');
  const socdProfileSelect = document.getElementById('socd-profile-select');
  const btnSocdQuickAct = document.getElementById('btn-socd-quick-act');

  // Remap Elements
  const remapListContainer = document.getElementById('remap-list-container');
  const btnAddRemap = document.getElementById('btn-add-remap');
  const btnDeleteRemap = document.getElementById('btn-delete-remap');
  const slotRemapFrom = document.getElementById('slot-remap-from');
  const slotRemapTo = document.getElementById('slot-remap-to');
  const remapHintText = document.getElementById('remap-hint-text');
  const remapKeyboardFrame = document.getElementById('remap-keyboard-frame');
  const remapProfileSelect = document.getElementById('remap-profile-select');
  const btnRemapQuickAct = document.getElementById('btn-remap-quick-act');
  const btnLayerBase = document.getElementById('btn-layer-base');
  const btnLayerFn = document.getElementById('btn-layer-fn');
  const selectFnKey = document.getElementById('select-fn-key');
  const remapModeCards = document.querySelectorAll('.mode-card[data-remap-type]');

  // Profile Elements
  const profilesSidebarList = document.getElementById('profiles-sidebar-list');
  const btnAddProfile = document.getElementById('btn-add-profile');
  const profDisplayName = document.getElementById('prof-display-name');
  const profInputProc = document.getElementById('prof-input-proc');
  const btnAddExeManual = document.getElementById('btn-add-exe-manual');
  const btnBrowseExe = document.getElementById('btn-browse-exe');
  const btnDetectProc = document.getElementById('btn-detect-proc');
  const profExeChips = document.getElementById('prof-exe-chips');
  const profFilePathRow = document.getElementById('prof-file-path-row');
  const profFullPathText = document.getElementById('prof-full-path-text');
  const profStatusFeedback = document.getElementById('prof-status-feedback');
  const profFeedbackText = document.getElementById('prof-feedback-text');
  const btnProfAutoToggle = document.getElementById('btn-prof-auto-toggle');
  const profSummaryText = document.getElementById('prof-summary-text');
  const btnActivateProfile = document.getElementById('btn-activate-profile');
  const btnDeleteCurrentProf = document.getElementById('btn-delete-current-prof');
  const btnToggleAutoDetect = document.getElementById('btn-toggle-auto-detect');

  // Manual Save Buttons
  const btnSaveSocdManual = document.getElementById('btn-save-socd-manual');
  const btnSaveRemapManual = document.getElementById('btn-save-remap-manual');
  const btnSaveProfManual = document.getElementById('btn-save-prof-manual');
  const btnSaveMacroManual = document.getElementById('btn-save-macro-manual');

  // Macro Elements
  const macroSidebarList = document.getElementById('macro-sidebar-list');
  const btnAddMacro = document.getElementById('btn-add-macro');
  const macroTitleInput = document.getElementById('macro-title-input');
  const btnDetectMacroTrigger = document.getElementById('btn-detect-macro-trigger');
  const macroTriggerDisplayText = document.getElementById('macro-trigger-display-text');
  const macroTriggerStatusHint = document.getElementById('macro-trigger-status-hint');
  const macroTriggerCustomInput = document.getElementById('macro-trigger-custom-input');
  const macroRepeatPicker = document.getElementById('macro-repeat-picker');
  const btnDeleteCurrentMacro = document.getElementById('btn-delete-current-macro');
  const macroStepsContainer = document.getElementById('macro-steps-container');
  const macroStepsCount = document.getElementById('macro-steps-count');
  const macroStepKeyInput = document.getElementById('macro-step-key-input');
  const btnDetectStepKey = document.getElementById('btn-detect-step-key');
  const btnMacroAddKeyDown = document.getElementById('btn-macro-add-keydown');
  const btnMacroAddKeyUp = document.getElementById('btn-macro-add-keyup');
  const macroStepDelayInput = document.getElementById('macro-step-delay-input');
  const btnMacroAddDelay = document.getElementById('btn-macro-add-delay');
  const btnMacroDelLast = document.getElementById('btn-macro-del-last');
  const btnMacroRunTest = document.getElementById('btn-macro-run-test');
  const btnMacroAbort = document.getElementById('btn-macro-abort');

  // Header Driver & Modals
  const headerDriverBtn = document.getElementById('header-driver-btn');
  const headerDriverLabel = document.getElementById('header-driver-label');
  const headerDriverDot = document.getElementById('header-driver-dot');
  const btnSidebarDriver = document.getElementById('btn-sidebar-driver');
  const btnSidebarDisclaimer = document.getElementById('btn-sidebar-disclaimer');
  const driverModal = document.getElementById('driver-modal');
  const btnCloseDriver = document.getElementById('btn-close-driver');
  const btnSaveDriverMode = document.getElementById('btn-save-driver-mode');
  const endcoderTutorialModal = document.getElementById('endcoder-tutorial-modal');
  const btnCloseEndcoderTutorial = document.getElementById('btn-close-endcoder-tutorial');
  const btnEndcoderBTutorial = document.getElementById('btn-endcoder-b-tutorial');
  const btnEndcoderBTutorialPill = document.getElementById('btn-endcoder-b-tutorial-pill');
  const disclaimerModal = document.getElementById('disclaimer-modal');
  const btnAcceptDisclaimer = document.getElementById('btn-accept-disclaimer');
  const detectModal = document.getElementById('detect-modal');
  const btnCancelDetect = document.getElementById('btn-cancel-detect');
  const addProfileModal = document.getElementById('add-profile-modal');
  const inputNewProfileName = document.getElementById('input-new-profile-name');
  const btnCancelAddProfile = document.getElementById('btn-cancel-add-profile');
  const btnConfirmAddProfile = document.getElementById('btn-confirm-add-profile');

  // Add Macro Modal
  const addMacroModal = document.getElementById('add-macro-modal');
  const inputNewMacroName = document.getElementById('input-new-macro-name');
  const btnCancelAddMacro = document.getElementById('btn-cancel-add-macro');
  const btnConfirmAddMacro = document.getElementById('btn-confirm-add-macro');

  // Add Remap Modal
  const addRemapModal = document.getElementById('add-remap-modal');
  const inputNewRemapName = document.getElementById('input-new-remap-name');
  const btnCancelAddRemap = document.getElementById('btn-cancel-add-remap');
  const btnConfirmAddRemap = document.getElementById('btn-confirm-add-remap');

  // Rename Modal
  const renameModal = document.getElementById('rename-modal');
  const renameModalTitle = document.getElementById('rename-modal-title');
  const renameModalSubtitle = document.getElementById('rename-modal-subtitle');
  const inputRenameVal = document.getElementById('input-rename-val');
  const btnCancelRename = document.getElementById('btn-cancel-rename');
  const btnConfirmRename = document.getElementById('btn-confirm-rename');

  // Test Elements
  const testKeyboardFrame = document.getElementById('test-keyboard-frame');
  const testMonProfile = document.getElementById('test-mon-profile');
  const testMonEngine = document.getElementById('test-mon-engine');
  const testMonPhys = document.getElementById('test-mon-phys');
  const testMonOut = document.getElementById('test-mon-out');
  const testMonLatency = document.getElementById('test-mon-latency');
  const testMonHeld = document.getElementById('test-mon-held');
  const testStreamTbody = document.getElementById('test-stream-tbody');
  const testStreamHint = document.getElementById('test-stream-hint');
  const btnClearTestLog = document.getElementById('btn-clear-test-log');

  // Initialize
  async function init() {
    renderKeyboard(visualKeyboardFrame, handleKeyClickSocd);
    renderKeyboard(remapKeyboardFrame, handleKeyClickRemap);
    renderKeyboard(testKeyboardFrame, () => {});
    setupEventListeners();

    await loadInitialConfig();
    await loadProfiles();
    await loadDriverStatus();
    await loadDevices();
    await loadMacros();

    syncStateFromCurrentProfile();
    setupLiveKeyListeners();

    renderAll();
    renderRemapAll();
    renderProfilesAll();
    renderMacrosAll();
  }

  // Synchronize pairs & remaps state from current selected profile
  function syncStateFromCurrentProfile() {
    const curProf = appState.profiles[appState.selectedProfileIdx];
    if (!curProf) return;

    // 1. Sync Pairs
    if (!Array.isArray(curProf.pairs)) {
      curProf.pairs = [];
    }
    appState.pairs = curProf.pairs.map(p => {
      const parts = (p.name || '').split('/');
      return {
        a: parts[0] || '?',
        b: parts[1] || '?',
        mode: p.mode || 'LastInputPriority'
      };
    });
    if (appState.selectedPairIdx >= appState.pairs.length) {
      appState.selectedPairIdx = 0;
    }

    // 2. Sync Remaps
    const list = appState.remapLayer === 'fn' ? (curProf.fn_rules || []) : (curProf.remaps || []);
    appState.remaps = list.map(r => {
      let toName = '?';
      let isSuppressed = false;
      if (r.to) {
        if (r.to.type === 'Key' && r.to.value) toName = r.to.value.name;
        else if (r.to.type === 'Disabled') isSuppressed = true;
      }
      return {
        name: r.name || '',
        from: r.from_name || '?',
        to: isSuppressed ? 'Disabled' : toName,
        isSuppressed,
        raw: r
      };
    });
    if (appState.selectedRemapIdx >= appState.remaps.length) {
      appState.selectedRemapIdx = 0;
    }

    // 3. Fn key selector
    if (selectFnKey && curProf.fn_key) {
      selectFnKey.value = curProf.fn_key.name || 'Caps';
    }
  }

  function updateProfileSelectorsUI() {
    if (!appState.profiles || appState.profiles.length === 0) return;
    const curProf = appState.profiles[appState.selectedProfileIdx] || appState.profiles[0];
    const isCurActive = curProf && curProf.id === appState.activeProfileId;

    [socdProfileSelect, remapProfileSelect].forEach(sel => {
      if (!sel) return;
      sel.innerHTML = '';
      appState.profiles.forEach(p => {
        const opt = document.createElement('option');
        opt.value = p.id;
        opt.textContent = p.name;
        if (p.id === curProf.id) opt.selected = true;
        sel.appendChild(opt);
      });
    });

    [btnSocdQuickAct, btnRemapQuickAct].forEach(btn => {
      if (!btn) return;
      if (isCurActive) {
        btn.textContent = 'Deactivate';
        btn.classList.add('is-active');
        btn.style.borderColor = 'rgba(255, 122, 144, 0.6)';
        btn.style.color = 'var(--accent-pink)';
        btn.title = 'This profile is currently active. Click to deactivate (fallback to Global).';
      } else {
        btn.textContent = 'Activate';
        btn.classList.remove('is-active');
        btn.style.borderColor = 'rgba(255, 255, 255, 0.25)';
        btn.style.color = '#ffffff';
        btn.title = 'Click to activate this profile in the background engine';
      }
    });
  }

  // Render Full Keyboard Layout
  function renderKeyboard(container, clickHandler) {
    if (!container) return;
    container.innerHTML = '';

    KEYBOARD_LAYOUT.forEach((row, rIdx) => {
      const rowEl = document.createElement('div');
      rowEl.className = `kb-row ${rIdx === 0 ? 'row-fkeys' : ''}`;

      row.forEach(k => {
        const btn = document.createElement('button');
        btn.className = `kb-key ${k.spacer ? 'spacer' : ''} ${k.tall ? 'tall' : ''}`;
        btn.dataset.key = k.id || '';
        btn.textContent = k.label;

        // Key width in units: u * (keyWidth + gap) - gap (exact alignment, no horizontal overflow)
        const widthPx = Math.max(16, Math.round(k.u * 29 - 3));
        btn.style.width = `${widthPx}px`;

        if (!k.spacer) {
          btn.addEventListener('click', () => clickHandler(k));
        }

        rowEl.appendChild(btn);
      });

      container.appendChild(rowEl);
    });
  }

  const testPhysicalHeldKeys = new Set();
  const testPhysicalHeldTimes = new Map();
  const testActiveOutputKeys = new Set();
  const testCancelledKeys = new Set();

  // Helper: Delete Pair at specific index
  async function deletePairAtIndex(idx) {
    const curProf = appState.profiles[appState.selectedProfileIdx];
    if (!curProf || !Array.isArray(curProf.pairs) || idx < 0 || idx >= curProf.pairs.length) return;

    curProf.pairs.splice(idx, 1);
    appState.pairs = curProf.pairs.map(p => {
      const parts = (p.name || '').split('/');
      return {
        a: parts[0] || '?',
        b: parts[1] || '?',
        mode: p.mode || 'LastInputPriority'
      };
    });

    appState.selectedPairIdx = Math.max(0, Math.min(appState.selectedPairIdx, curProf.pairs.length - 1));
    appState.selectedSlot = 0;

    try {
      await invoke('save_profile', { profile: curProf });
      showSocdHint('Pair deleted successfully.', false);
    } catch (e) {
      console.error('Delete pair error:', e);
      showSocdHint('Failed to delete pair: ' + e, true);
    }
    renderAll();
  }

  // Helper: Delete Remap at specific index
  async function deleteRemapAtIndex(idx) {
    const curProf = appState.profiles[appState.selectedProfileIdx];
    if (!curProf) return;
    const list = appState.remapLayer === 'fn' ? (curProf.fn_rules = curProf.fn_rules || []) : (curProf.remaps = curProf.remaps || []);
    if (!list || idx < 0 || idx >= list.length) return;

    list.splice(idx, 1);
    syncStateFromCurrentProfile();
    appState.selectedRemapIdx = Math.max(0, Math.min(appState.selectedRemapIdx, list.length - 1));
    appState.selectedRemapSlot = 0;

    try {
      await invoke('save_profile', { profile: curProf });
      showRemapHint('Remap deleted successfully.', false);
    } catch (err) {
      console.error('Delete remap error:', err);
      showRemapHint('Failed to delete remap: ' + err, true);
    }
    renderRemapAll();
  }

  // Helper: Delete Profile at specific index
  async function deleteProfileAtIndex(idx) {
    const curProf = appState.profiles[idx];
    if (!curProf) return;
    if (curProf.id === 'default') {
      showProfileFeedback('Default (Global) profile cannot be deleted.', true);
      return;
    }
    try {
      await invoke('delete_profile', { profileId: curProf.id, profile_id: curProf.id });
      await loadProfiles();
      appState.selectedProfileIdx = Math.max(0, Math.min(appState.selectedProfileIdx, appState.profiles.length - 1));
      syncStateFromCurrentProfile();
      renderProfilesAll();
      renderAll();
      renderRemapAll();
      showProfileFeedback(`Profile "${curProf.name}" deleted successfully.`, false);
    } catch (err) {
      console.error('Failed to delete profile:', err);
      showProfileFeedback(`Failed to delete profile: ${err}`, true);
    }
  }

  // Helper: Delete Macro at specific index
  async function deleteMacroAtIndex(idx) {
    if (!appState.macros || idx < 0 || idx >= appState.macros.length) return;
    if (autoSaveDebounce) clearTimeout(autoSaveDebounce);

    const [deletedMacro] = appState.macros.splice(idx, 1);
    appState.selectedMacroIdx = Math.max(0, Math.min(appState.selectedMacroIdx, appState.macros.length - 1));
    renderMacrosAll();

    if (deletedMacro && deletedMacro.id) {
      try {
        await invoke('delete_macro', { macroId: deletedMacro.id, macro_id: deletedMacro.id });
      } catch (err) {
        console.error('Failed to delete macro:', err);
      }
    }
  }

  function showProfileFeedback(msg, isWarn = false) {
    if (!profStatusFeedback || !profFeedbackText) return;
    profFeedbackText.textContent = msg;
    profStatusFeedback.style.borderColor = isWarn ? 'rgba(255, 122, 144, 0.4)' : 'rgba(255, 255, 255, 0.25)';
    profStatusFeedback.style.background = isWarn ? 'rgba(255, 122, 144, 0.08)' : 'rgba(255, 255, 255, 0.05)';
    profFeedbackText.style.color = isWarn ? 'var(--accent-pink)' : '#ffffff';
  }

  async function createNewRemapWithName(name) {
    const curProf = appState.profiles[appState.selectedProfileIdx];
    if (!curProf) return;
    const list = appState.remapLayer === 'fn' ? (curProf.fn_rules = curProf.fn_rules || []) : (curProf.remaps = curProf.remaps || []);
    if (list.length >= 16) {
      showRemapHint('Maximum 16 remaps allowed.', true);
      return;
    }

    const finalName = (name || '').trim() || `Remap ${list.length + 1}`;
    const newRule = {
      name: finalName,
      from_scancode: 0x3A, // CapsLock
      from_is_extended: false,
      from_name: 'Caps',
      to: {
        type: 'Key',
        value: {
          scancode: 0x01, // Esc
          is_extended: false,
          name: 'Esc'
        }
      }
    };
    list.push(newRule);

    syncStateFromCurrentProfile();
    appState.selectedRemapIdx = list.length - 1;
    appState.selectedRemapSlot = 0;

    try {
      await invoke('save_profile', { profile: curProf });
    } catch (err) {
      console.error(err);
    }

    showRemapHint('Click a slot, then click a key on the visual keyboard.', false);
    renderRemapAll();
  }

  const confirmAddProfile = async () => {
    const name = inputNewProfileName.value.trim();
    if (!name) return;

    addProfileModal.classList.add('hidden');
    try {
      const created = await invoke('create_profile', { name, processNames: [], process_names: [] });
      await loadProfiles();
      const foundIdx = appState.profiles.findIndex(p => p.name.toLowerCase() === name.toLowerCase() || p.id === created?.id);
      appState.selectedProfileIdx = foundIdx !== -1 ? foundIdx : appState.profiles.length - 1;
      syncStateFromCurrentProfile();
      renderProfilesAll();
      showProfileFeedback(`Profile "${name}" created successfully.`, false);
    } catch (err) {
      console.error('Failed to create profile:', err);
      showProfileFeedback(`Failed to create profile: ${err}`, true);
    }
  };

  async function createNewMacroWithName(name) {
    const finalName = (name || '').trim() || `Macro ${appState.macros.length + 1}`;
    const id = `macro_${Date.now()}`;
    const newM = {
      id,
      name: finalName,
      trigger: { scancode: 0x3F, is_extended: false, name: 'F5' },
      repeat_count: 1,
      steps: [
        { action: { type: 'KeyDown', value: { scancode: 0x13, is_extended: false, name: 'R' } } },
        { action: { type: 'Delay', value: { ms: 50 } } },
        { action: { type: 'KeyUp', value: { scancode: 0x13, is_extended: false, name: 'R' } } }
      ],
      enabled: true
    };
    appState.macros.push(newM);
    appState.selectedMacroIdx = appState.macros.length - 1;

    await saveMacroItem(newM);
    renderMacrosAll();
  }

  // Macro Key Recording State
  let macroRecordingMode = null; // null | 'trigger' | 'step_key'

  function startMacroRecording(mode) {
    stopMacroRecording();
    macroRecordingMode = mode;
    if (mode === 'trigger') {
      btnDetectMacroTrigger.classList.add('recording');
      macroTriggerStatusHint.textContent = 'Recording... Press any keyboard or mouse button';
    } else if (mode === 'step_key') {
      btnDetectStepKey.classList.add('recording');
      btnDetectStepKey.textContent = 'Recording...';
    }
  }

  function stopMacroRecording() {
    if (macroRecordingMode === 'trigger') {
      btnDetectMacroTrigger.classList.remove('recording');
      macroTriggerStatusHint.textContent = 'Click to record';
    } else if (macroRecordingMode === 'step_key') {
      btnDetectStepKey.classList.remove('recording');
      btnDetectStepKey.textContent = 'Record';
    }
    macroRecordingMode = null;
  }

  async function applyRecordedKey(keyName) {
    if (!macroRecordingMode) return;
    const targetMode = macroRecordingMode;
    stopMacroRecording();

    const resolved = resolveKeyByName(keyName) || { name: keyName, scancode: 0x3F, ext: false };
    if (targetMode === 'trigger') {
      const curM = appState.macros[appState.selectedMacroIdx];
      if (curM) {
        curM.trigger = {
          name: resolved.name,
          scancode: resolved.scancode,
          is_extended: !!resolved.ext
        };
        await saveMacroItem(curM);
        renderMacrosAll();
      }
    } else if (targetMode === 'step_key') {
      macroStepKeyInput.value = resolved.name;
    }
  }

  // Event Listeners Setup
  function setupEventListeners() {
    // 1. Sidebar Tab Switching
    navTabBtns.forEach(btn => {
      btn.addEventListener('click', () => {
        const tab = btn.dataset.tab;
        appState.currentTab = tab;
        navTabBtns.forEach(b => b.classList.remove('active'));
        btn.classList.add('active');

        tabViews.forEach(v => {
          if (v.id === `view-${tab}`) v.classList.add('active');
          else v.classList.remove('active');
        });

        if (tab === 'socd') renderAll();
        else if (tab === 'remap') renderRemapAll();
        else if (tab === 'profiles') renderProfilesAll();
        else if (tab === 'macros') renderMacrosAll();
        else if (tab === 'test') renderTestView();
      });

      btn.addEventListener('dblclick', (e) => {
        const tab = btn.dataset.tab;
        if (tab === 'macros') {
          const item = macroSidebarList.children[appState.selectedMacroIdx];
          if (item) startRenameMacro(appState.selectedMacroIdx, item);
        } else if (tab === 'remap') {
          const item = remapListContainer.children[appState.selectedRemapIdx];
          if (item) startRenameRemap(appState.selectedRemapIdx, item);
        }
      });
    });

    if (btnClearTestLog) {
      btnClearTestLog.addEventListener('click', clearTestLog);
    }

    // 2. Engine Toggle (SOCD ON/OFF)
    btnSocdToggle.addEventListener('click', async () => {
      try {
        const newState = await invoke('toggle_engine');
        appState.engineEnabled = newState;
        updateEngineToggleUI();
      } catch (err) {
        console.error(err);
      }
    });

    // 3. Slot Selection (Tombol 1 vs Tombol 2)
    slotBtn0.addEventListener('click', () => {
      appState.selectedSlot = 0;
      updateSlotHighlight();
    });
    slotBtn1.addEventListener('click', () => {
      appState.selectedSlot = 1;
      updateSlotHighlight();
    });

    // 4. Mode Selection (2x2 grid)
    modeCards.forEach(card => {
      card.addEventListener('click', async () => {
        const curProf = appState.profiles[appState.selectedProfileIdx];
        if (!curProf) return;
        const curPair = curProf.pairs[appState.selectedPairIdx];
        if (!curPair) return;

        const mode = card.dataset.mode;
        curPair.mode = mode;

        modeCards.forEach(c => c.classList.remove('active'));
        card.classList.add('active');

        // Sync with backend engine
        try {
          await invoke('update_pair_mode', { pairName: curPair.name, mode });
          triggerAutoSave();
        } catch (e) {
          console.error(e);
        }

        syncStateFromCurrentProfile();
        renderAll();
      });
    });

    // 4b. Subpanel Profile Switcher (SOCD & Remap views)
    const handleProfileSelectChange = (e) => {
      const targetId = e.target.value;
      const foundIdx = appState.profiles.findIndex(p => p.id === targetId);
      if (foundIdx !== -1) {
        appState.selectedProfileIdx = foundIdx;
        syncStateFromCurrentProfile();
        renderAll();
        renderRemapAll();
        renderProfilesAll();
      }
    };

    if (socdProfileSelect) socdProfileSelect.addEventListener('change', handleProfileSelectChange);
    if (remapProfileSelect) remapProfileSelect.addEventListener('change', handleProfileSelectChange);

    const handleQuickActivate = async () => {
      const curProf = appState.profiles[appState.selectedProfileIdx];
      if (!curProf) return;
      const isAct = curProf.id === appState.activeProfileId;
      const targetId = isAct ? 'default' : curProf.id;
      try {
        await invoke('switch_profile', { profileId: targetId, profile_id: targetId });
        appState.activeProfileId = targetId;
        renderAll();
        renderRemapAll();
        renderProfilesAll();
        const msg = isAct
          ? `Profile "${curProf.name}" deactivated (fallback to Global).`
          : `Profile "${curProf.name}" active in engine!`;
        showSocdHint(msg, false);
        showRemapHint(msg, false);
      } catch (err) {
        console.error(err);
      }
    };

    if (btnSocdQuickAct) btnSocdQuickAct.addEventListener('click', handleQuickActivate);
    if (btnRemapQuickAct) btnRemapQuickAct.addEventListener('click', handleQuickActivate);

    // 5. Add / Delete Pair (SOCD)
    btnAddPair.addEventListener('click', async () => {
      const curProf = appState.profiles[appState.selectedProfileIdx];
      if (!curProf) return;
      if (!curProf.pairs) curProf.pairs = [];
      if (curProf.pairs.length >= 8) {
        showSocdHint('Maximum 8 SOCD pairs allowed.', true);
        return;
      }

      const defaults = ['A/D', 'W/S', 'Q/E', 'Left/Right', 'Up/Down', 'Z/C', '1/2', 'F/G'];
      let candidate = 'Q/E';
      for (const d of defaults) {
        if (!curProf.pairs.some(p => p.name === d)) {
          candidate = d;
          break;
        }
      }

      const parts = candidate.split('/');
      const keyA = KEY_DICT[parts[0]];
      const keyB = KEY_DICT[parts[1]];

      curProf.pairs.push({
        name: candidate,
        mode: 'LastInputPriority',
        neg: keyA ? { scancode: keyA.scancode, is_extended: !!keyA.ext, name: keyA.name } : null,
        pos: keyB ? { scancode: keyB.scancode, is_extended: !!keyB.ext, name: keyB.name } : null
      });

      syncStateFromCurrentProfile();
      appState.selectedPairIdx = appState.pairs.length - 1;
      appState.selectedSlot = 0;

      triggerAutoSave();
      showSocdHint('Click Key 1 on the keyboard, then Key 2.', false);
      renderAll();
    });

    btnDeletePair.addEventListener('click', async () => {
      await deletePairAtIndex(appState.selectedPairIdx);
    });

    // 6. Auto-Save Setup
    // Manual save button has been replaced with automatic real-time saving across all controls

    // 7. Remap Slots & Controls
    slotRemapFrom.addEventListener('click', () => {
      appState.selectedRemapSlot = 0;
      updateRemapSlotHighlight();
    });
    slotRemapTo.addEventListener('click', () => {
      appState.selectedRemapSlot = 1;
      updateRemapSlotHighlight();
    });

    // Layer switching in Remap
    btnLayerBase.addEventListener('click', () => {
      appState.remapLayer = 'base';
      btnLayerBase.classList.add('active');
      btnLayerFn.classList.remove('active');
      syncStateFromCurrentProfile();
      renderRemapAll();
    });

    btnLayerFn.addEventListener('click', () => {
      appState.remapLayer = 'fn';
      btnLayerFn.classList.add('active');
      btnLayerBase.classList.remove('active');
      syncStateFromCurrentProfile();
      renderRemapAll();
    });

    selectFnKey.addEventListener('change', async (e) => {
      const curProf = appState.profiles[appState.selectedProfileIdx];
      if (!curProf) return;
      const fnName = e.target.value;
      const keyObj = KEY_DICT[fnName] || { scancode: 0x3A, ext: false, name: fnName };
      curProf.fn_key = {
        scancode: keyObj.scancode,
        is_extended: !!keyObj.ext,
        name: fnName
      };
      try {
        await invoke('set_fn_key', { profileId: curProf.id, fnKey: curProf.fn_key });
        triggerAutoSave();
      } catch (err) {
        console.error(err);
      }
    });

    remapModeCards.forEach(card => {
      card.addEventListener('click', async () => {
        const curProf = appState.profiles[appState.selectedProfileIdx];
        if (!curProf) return;
        const list = appState.remapLayer === 'fn' ? curProf.fn_rules : curProf.remaps;
        if (!list || !list[appState.selectedRemapIdx]) return;

        const curRule = list[appState.selectedRemapIdx];
        const remapType = card.dataset.remapType;

        remapModeCards.forEach(c => c.classList.remove('active'));
        card.classList.add('active');

        if (remapType === 'Disabled') {
          curRule.to = { type: 'Disabled' };
        } else {
          curRule.to = {
            type: 'Key',
            value: {
              scancode: 0x01,
              is_extended: false,
              name: 'Esc'
            }
          };
        }

        syncStateFromCurrentProfile();
        try {
          triggerAutoSave();
        } catch (e) {
          console.error(e);
        }
        renderRemapAll();
      });
    });

    btnAddRemap.addEventListener('click', () => {
      const curProf = appState.profiles[appState.selectedProfileIdx];
      if (!curProf) return;
      const list = appState.remapLayer === 'fn' ? (curProf.fn_rules = curProf.fn_rules || []) : (curProf.remaps = curProf.remaps || []);
      if (list.length >= 16) {
        showRemapHint('Maximum 16 remaps allowed.', true);
        return;
      }

      if (addRemapModal) {
        addRemapModal.classList.remove('hidden');
        if (inputNewRemapName) {
          inputNewRemapName.value = `Remap ${list.length + 1}`;
          inputNewRemapName.focus();
          inputNewRemapName.select();
        }
      } else {
        const name = prompt('New remap name / label:', `Remap ${list.length + 1}`);
        if (name !== null) createNewRemapWithName(name);
      }
    });

    if (btnCancelAddRemap) {
      btnCancelAddRemap.addEventListener('click', () => {
        addRemapModal.classList.add('hidden');
      });
    }

    if (btnConfirmAddRemap) {
      btnConfirmAddRemap.addEventListener('click', async () => {
        const name = inputNewRemapName ? inputNewRemapName.value : '';
        addRemapModal.classList.add('hidden');
        await createNewRemapWithName(name);
      });
    }

    if (inputNewRemapName) {
      inputNewRemapName.addEventListener('keydown', async (e) => {
        if (e.key === 'Enter') {
          const name = inputNewRemapName.value;
          addRemapModal.classList.add('hidden');
          await createNewRemapWithName(name);
        } else if (e.key === 'Escape') {
          addRemapModal.classList.add('hidden');
        }
      });
    }

    btnDeleteRemap.addEventListener('click', async () => {
      await deleteRemapAtIndex(appState.selectedRemapIdx);
    });

    // 8. Profiles Controls
    btnAddProfile.addEventListener('click', () => {
      addProfileModal.classList.remove('hidden');
      inputNewProfileName.value = '';
      inputNewProfileName.focus();
    });

    btnCancelAddProfile.addEventListener('click', () => {
      addProfileModal.classList.add('hidden');
    });

    btnConfirmAddProfile.addEventListener('click', confirmAddProfile);
    inputNewProfileName.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') {
        e.preventDefault();
        confirmAddProfile();
      }
    });

    btnActivateProfile.addEventListener('click', async () => {
      const prof = appState.profiles[appState.selectedProfileIdx];
      if (!prof) return;
      const isAct = prof.id === appState.activeProfileId;
      const targetId = isAct ? 'default' : prof.id;
      try {
        await invoke('switch_profile', { profileId: targetId, profile_id: targetId });
        appState.activeProfileId = targetId;
        renderProfilesAll();
        renderAll();
        renderRemapAll();
        if (isAct) {
          showProfileFeedback(`Profile "${prof.name}" deactivated. Reverted to Default (Global).`, false);
        } else {
          showProfileFeedback(`Profile "${prof.name}" activated in engine!`, false);
        }
      } catch (e) {
        console.error(e);
        showProfileFeedback(`Failed to switch profile: ${e}`, true);
      }
    });

    btnDeleteCurrentProf.addEventListener('click', async () => {
      await deleteProfileAtIndex(appState.selectedProfileIdx);
    });

    // Browse .exe via File Explorer (rfd)
    btnBrowseExe.addEventListener('click', async () => {
      const curProf = appState.profiles[appState.selectedProfileIdx];
      if (!curProf) return;
      if (curProf.id === 'default') {
        showProfileFeedback('Default profile applies globally to all applications.', true);
        return;
      }

      try {
        const selected = await invoke('pick_executable_file');
        if (selected && selected.file_name) {
          if (!curProf.process_names) curProf.process_names = [];
          const lower = selected.file_name.toLowerCase();
          if (!curProf.process_names.some(p => p.toLowerCase() === lower)) {
            curProf.process_names.push(selected.file_name);
          }
          curProf.exe_path = selected.file_path;
          await invoke('save_profile', { profile: curProf });
          renderProfilesAll();
          showProfileFeedback(`Selected ${selected.file_name} successfully`, false);
        }
      } catch (err) {
        console.error('Failed to pick file:', err);
        showProfileFeedback(`Failed to select file: ${err}`, true);
      }
    });

    const btnClearExePath = document.getElementById('btn-clear-exe-path');
    if (btnClearExePath) {
      btnClearExePath.addEventListener('click', async () => {
        const curProf = appState.profiles[appState.selectedProfileIdx];
        if (curProf) {
          curProf.exe_path = null;
          profFilePathRow.style.display = 'none';
          profFilePathRow.classList.add('hidden');
          profFullPathText.textContent = '';
          try {
            await invoke('save_profile', { profile: curProf });
            triggerAutoSave();
          } catch (e) {
            console.error(e);
          }
          renderProfilesAll();
          showProfileFeedback('File location removed.', false);
        }
      });
    }

    // Detect currently running active foreground window
    btnDetectProc.addEventListener('click', async () => {
      const curProf = appState.profiles[appState.selectedProfileIdx];
      if (!curProf) return;
      if (curProf.id === 'default') {
        showProfileFeedback('Default profile applies globally.', true);
        return;
      }

      try {
        const proc = await invoke('get_active_process');
        if (proc) {
          if (!curProf.process_names) curProf.process_names = [];
          const lower = proc.toLowerCase();
          if (!curProf.process_names.some(p => p.toLowerCase() === lower)) {
            curProf.process_names.push(proc);
          }
          await invoke('save_profile', { profile: curProf });
          triggerAutoSave();
          renderProfilesAll();
          showProfileFeedback(`Detected active game: ${proc}`, false);
        } else {
          showProfileFeedback('No active game/application window detected.', true);
        }
      } catch (err) {
        console.error(err);
        showProfileFeedback(`Detection failed: ${err}`, true);
      }
    });

    // Manual input add
    const addManualExe = async () => {
      const curProf = appState.profiles[appState.selectedProfileIdx];
      if (!curProf) return;
      if (curProf.id === 'default') {
        showProfileFeedback('Default profile applies globally to all applications.', true);
        return;
      }

      const val = profInputProc.value.trim();
      if (!val) return;

      if (!curProf.process_names) curProf.process_names = [];
      const lower = val.toLowerCase();
      if (!curProf.process_names.some(p => p.toLowerCase() === lower)) {
        curProf.process_names.push(val);
      }
      profInputProc.value = '';
      try {
        await invoke('save_profile', { profile: curProf });
        triggerAutoSave();
      } catch (err) {
        console.error(err);
      }
      renderProfilesAll();
    };

    btnAddExeManual.addEventListener('click', addManualExe);
    profInputProc.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') {
        e.preventDefault();
        addManualExe();
      }
    });

    btnProfAutoToggle.addEventListener('click', async () => {
      const curProf = appState.profiles[appState.selectedProfileIdx];
      if (!curProf) return;
      curProf.enabled = curProf.enabled === false ? true : false;
      btnProfAutoToggle.textContent = curProf.enabled ? 'Active' : 'Disabled';
      btnProfAutoToggle.style.background = curProf.enabled ? '#ffffff' : '#232b3a';
      btnProfAutoToggle.style.color = curProf.enabled ? '#0a0c10' : 'var(--text-muted)';
      try {
        await invoke('save_profile', { profile: curProf });
        triggerAutoSave();
      } catch (err) {
        console.error(err);
      }
    });

    btnToggleAutoDetect.addEventListener('click', async () => {
      const newState = !appState.autoGameSwitch;
      appState.autoGameSwitch = newState;
      btnToggleAutoDetect.classList.toggle('active', newState);
      try {
        await invoke('set_auto_profile_switch', { enabled: newState });
      } catch (err) {
        console.error(err);
      }
    });

    btnAddMacro.addEventListener('click', () => {
      if (addMacroModal) {
        addMacroModal.classList.remove('hidden');
        if (inputNewMacroName) {
          inputNewMacroName.value = `Macro ${appState.macros.length + 1}`;
          inputNewMacroName.focus();
          inputNewMacroName.select();
        }
      } else {
        const name = prompt('New macro name:', `Macro ${appState.macros.length + 1}`);
        if (name !== null) createNewMacroWithName(name);
      }
    });

    if (btnCancelAddMacro) {
      btnCancelAddMacro.addEventListener('click', () => {
        addMacroModal.classList.add('hidden');
      });
    }

    if (btnConfirmAddMacro) {
      btnConfirmAddMacro.addEventListener('click', async () => {
        const name = inputNewMacroName ? inputNewMacroName.value : '';
        addMacroModal.classList.add('hidden');
        await createNewMacroWithName(name);
      });
    }

    if (inputNewMacroName) {
      inputNewMacroName.addEventListener('keydown', async (e) => {
        if (e.key === 'Enter') {
          const name = inputNewMacroName.value;
          addMacroModal.classList.add('hidden');
          await createNewMacroWithName(name);
        } else if (e.key === 'Escape') {
          addMacroModal.classList.add('hidden');
        }
      });
    }

    btnDeleteCurrentMacro.addEventListener('click', async () => {
      await deleteMacroAtIndex(appState.selectedMacroIdx);
    });

    // Capture mouse click when recording trigger or step key
    window.addEventListener('mousedown', (e) => {
      if (!macroRecordingMode) return;
      if (e.target.closest('#btn-detect-macro-trigger') || e.target.closest('#btn-detect-step-key')) {
        return;
      }
      let mouseKey = null;
      if (e.button === 0) mouseKey = 'Left Click';
      else if (e.button === 1) mouseKey = 'Middle Click';
      else if (e.button === 2) mouseKey = 'Right Click';
      else if (e.button === 3) mouseKey = 'Mouse 4';
      else if (e.button === 4) mouseKey = 'Mouse 5';

      if (mouseKey) {
        e.preventDefault();
        e.stopPropagation();
        applyRecordedKey(mouseKey);
      }
    }, true);

    // Capture keyboard when recording
    window.addEventListener('keydown', (e) => {
      if (!macroRecordingMode) return;
      e.preventDefault();
      e.stopPropagation();
      let kName = codeToKeyId(e.code) || e.key;
      if (e.code === 'Space') kName = 'Space';
      applyRecordedKey(kName);
    }, true);

    btnDetectMacroTrigger.addEventListener('click', (e) => {
      e.stopPropagation();
      if (macroRecordingMode === 'trigger') {
        stopMacroRecording();
      } else {
        startMacroRecording('trigger');
      }
    });

    btnDetectStepKey.addEventListener('click', (e) => {
      e.stopPropagation();
      if (macroRecordingMode === 'step_key') {
        stopMacroRecording();
      } else {
        startMacroRecording('step_key');
      }
    });

    macroTriggerCustomInput.addEventListener('change', async (e) => {
      const curM = appState.macros[appState.selectedMacroIdx];
      if (!curM) return;
      const keyName = e.target.value.trim();
      if (!keyName) return;
      const keyObj = resolveKeyByName(keyName);
      if (keyObj) {
        curM.trigger = {
          name: keyObj.name,
          scancode: keyObj.scancode,
          is_extended: !!keyObj.ext
        };
        await saveMacroItem(curM);
        renderMacrosAll();
      }
    });

    btnMacroAddKeyDown.addEventListener('click', async () => {
      const curM = appState.macros[appState.selectedMacroIdx];
      if (!curM) return;
      if (curM.steps.length >= 64) return;
      const keyName = macroStepKeyInput.value.trim() || 'R';
      const keyObj = resolveKeyByName(keyName) || { scancode: 0x13, ext: false, name: keyName };
      curM.steps.push({
        action: {
          type: 'KeyDown',
          value: {
            scancode: keyObj.scancode,
            is_extended: !!keyObj.ext,
            name: keyObj.name
          }
        }
      });
      await saveMacroItem(curM);
      renderMacrosAll();
    });

    btnMacroAddKeyUp.addEventListener('click', async () => {
      const curM = appState.macros[appState.selectedMacroIdx];
      if (!curM) return;
      if (curM.steps.length >= 64) return;
      const keyName = macroStepKeyInput.value.trim() || 'R';
      const keyObj = resolveKeyByName(keyName) || { scancode: 0x13, ext: false, name: keyName };
      curM.steps.push({
        action: {
          type: 'KeyUp',
          value: {
            scancode: keyObj.scancode,
            is_extended: !!keyObj.ext,
            name: keyObj.name
          }
        }
      });
      await saveMacroItem(curM);
      renderMacrosAll();
    });

    btnMacroAddDelay.addEventListener('click', async () => {
      const curM = appState.macros[appState.selectedMacroIdx];
      if (!curM) return;
      if (curM.steps.length >= 64) return;
      let ms = parseInt(macroStepDelayInput.value, 10);
      if (isNaN(ms) || ms < 1) ms = 50;
      macroStepDelayInput.value = ms;
      curM.steps.push({
        action: {
          type: 'Delay',
          value: { ms }
        }
      });
      await saveMacroItem(curM);
      renderMacrosAll();
    });

    document.querySelectorAll('.btn-add-delay').forEach(btn => {
      btn.addEventListener('click', async () => {
        const curM = appState.macros[appState.selectedMacroIdx];
        if (!curM) return;
        if (curM.steps.length >= 64) return;
        const ms = parseInt(btn.dataset.delay, 10) || 50;
        macroStepDelayInput.value = ms;
        curM.steps.push({
          action: {
            type: 'Delay',
            value: { ms }
          }
        });
        await saveMacroItem(curM);
        renderMacrosAll();
      });
    });

    btnMacroDelLast.addEventListener('click', async () => {
      const curM = appState.macros[appState.selectedMacroIdx];
      if (!curM || !curM.steps || curM.steps.length === 0) return;
      curM.steps.pop();
      await saveMacroItem(curM);
      renderMacrosAll();
    });

    macroRepeatPicker.addEventListener('change', async (e) => {
      const curM = appState.macros[appState.selectedMacroIdx];
      if (!curM) return;
      curM.repeat_count = parseInt(e.target.value, 10) || 1;
      await saveMacroItem(curM);
    });

    macroTitleInput.addEventListener('input', () => {
      const curM = appState.macros[appState.selectedMacroIdx];
      if (!curM) return;
      curM.name = macroTitleInput.value;
      const activeItem = macroSidebarList.children[appState.selectedMacroIdx];
      if (activeItem) {
        const span = activeItem.querySelector('.pair-keys');
        if (span) span.textContent = curM.name;
      }
    });

    macroTitleInput.addEventListener('change', async (e) => {
      const curM = appState.macros[appState.selectedMacroIdx];
      if (!curM) return;
      curM.name = e.target.value.trim() || 'Macro';
      await saveMacroItem(curM);
      renderMacrosAll();
    });

    btnMacroRunTest.addEventListener('click', async () => {
      const m = appState.macros[appState.selectedMacroIdx];
      if (m) {
        try {
          await invoke('execute_macro', { macroId: m.id });
        } catch (e) {
          console.error('Macro test run error:', e);
        }
      }
    });

    btnMacroAbort.addEventListener('click', async () => {
      try {
        await invoke('abort_running_macro');
      } catch (e) {
        console.error(e);
      }
    });

    // 10. EndCoder Modal
    const openDriverModal = async () => {
      try {
        const status = await invoke('get_driver_status');
        const curMode = status.mode || (status.active_backend?.includes('B') || status.active_backend?.includes('Driver') ? 'DriverLevel' : 'UserMode');
        const rad = document.querySelector(`input[name="backend_mode"][value="${curMode}"]`);
        if (rad) rad.checked = true;

        const dllBadge = document.getElementById('diag-dll-badge');
        const srvBadge = document.getElementById('diag-srv-badge');
        const actBadge = document.getElementById('diag-active-badge');
        if (dllBadge) {
          dllBadge.textContent = status.driver_installed ? 'Detected & Active' : 'Not Found';
          dllBadge.className = `badge ${status.driver_installed ? 'badge-accent' : 'badge-warn'}`;
        }
        if (srvBadge) {
          srvBadge.textContent = status.driver_installed ? 'Running' : 'Not Installed';
          srvBadge.className = `badge ${status.driver_installed ? 'badge-accent' : 'badge-warn'}`;
        }
        if (actBadge) {
          const isB = status.mode === 'DriverLevel' || status.active_backend?.includes('B') || status.active_backend?.includes('Driver');
          actBadge.textContent = isB ? 'EndCoder B (Driver)' : 'EndCoder A (UserMode)';
        }
      } catch (e) {
        console.error(e);
      }
      driverModal.classList.remove('hidden');
    };
    const closeDriverModal = () => driverModal.classList.add('hidden');
    btnSidebarDriver.addEventListener('click', openDriverModal);
    headerDriverBtn.addEventListener('click', openDriverModal);
    btnCloseDriver.addEventListener('click', closeDriverModal);

    btnSaveDriverMode.addEventListener('click', async () => {
      const selected = document.querySelector('input[name="backend_mode"]:checked');
      if (selected) {
        try {
          const res = await invoke('set_backend_mode', { mode: selected.value });
          const isB = selected.value === 'DriverLevel' || res?.mode === 'DriverLevel' || res?.active_backend?.includes('B') || res?.active_backend?.includes('Driver');
          headerDriverLabel.textContent = isB ? 'EndCoder B (Driver)' : 'EndCoder A (UserMode)';
          await loadDriverStatus();
        } catch (e) {
          console.error(e);
        }
        closeDriverModal();
      }
    });

    // EndCoder B Tutorial Modal listeners
    const openEndcoderTutorial = () => {
      endcoderTutorialModal?.classList.remove('hidden');
    };
    const closeEndcoderTutorial = () => {
      endcoderTutorialModal?.classList.add('hidden');
    };

    btnEndcoderBTutorial?.addEventListener('click', openEndcoderTutorial);
    btnEndcoderBTutorialPill?.addEventListener('click', (e) => {
      e.stopPropagation();
      openEndcoderTutorial();
    });
    btnCloseEndcoderTutorial?.addEventListener('click', closeEndcoderTutorial);

    // Copy code button handler
    document.querySelectorAll('.btn-copy-code').forEach(btn => {
      btn.addEventListener('click', (e) => {
        e.stopPropagation();
        const textToCopy = btn.getAttribute('data-copy');
        if (textToCopy) {
          if (navigator.clipboard && navigator.clipboard.writeText) {
            navigator.clipboard.writeText(textToCopy);
          } else {
            const ta = document.createElement('textarea');
            ta.value = textToCopy;
            document.body.appendChild(ta);
            ta.select();
            document.execCommand('copy');
            document.body.removeChild(ta);
          }
          const orig = btn.textContent;
          btn.textContent = 'Copied!';
          setTimeout(() => { btn.textContent = orig; }, 1500);
        }
      });
    });

    // 11. Disclaimer & Device Detection
    if (btnSidebarDisclaimer) {
      btnSidebarDisclaimer.addEventListener('click', () => {
        disclaimerModal.classList.remove('hidden');
      });
    }

    btnAcceptDisclaimer.addEventListener('click', async () => {
      try {
        await invoke('accept_disclaimer');
        disclaimerModal.classList.add('hidden');
      } catch (e) {
        console.error(e);
      }
    });

    if (deviceSelect) {
      deviceSelect.addEventListener('change', onDeviceSelectChange);
    }

    btnDetectDevice.addEventListener('click', async () => {
      detectModal.classList.remove('hidden');
      try {
        const detected = await invoke('detect_device');
        detectModal.classList.add('hidden');
        if (detected) {
          await loadDevices();

          let filterObj;
          let selectVal;
          if (detected.path) {
            filterObj = { ByPath: detected.path };
            selectVal = `path:${detected.path}`;
          } else if (detected.vid !== null && detected.pid !== null) {
            filterObj = { ByVidPid: [detected.vid, detected.pid] };
            selectVal = `vidpid:${detected.vid}:${detected.pid}`;
          } else {
            filterObj = { ByHandle: detected.handle };
            selectVal = `handle:${detected.handle}`;
          }

          await invoke('update_filter', { filter: filterObj });
          if (!appState.config) appState.config = {};
          appState.config.filter = filterObj;

          if (deviceSelect) {
            deviceSelect.value = selectVal;
            if (deviceSelect.selectedIndex < 0) {
              populateDeviceDropdown();
              deviceSelect.value = selectVal;
            }
          }

          const devName = detected.friendly_name || 'Target Keyboard';
          showToast(`Detected & Selected: ${devName}`);
        }
      } catch (err) {
        detectModal.classList.add('hidden');
        console.error('Device detection failed:', err);
      }
    });

    btnCancelDetect.addEventListener('click', async () => {
      detectModal.classList.add('hidden');
      try {
        await invoke('cancel_detect');
      } catch (_) {}
    });

    // Manual Save Button Listeners
    [btnSaveSocdManual, btnSaveRemapManual, btnSaveProfManual, btnSaveMacroManual].forEach(btn => {
      if (btn) {
        btn.addEventListener('click', executeManualSave);
      }
    });

    // 12. Physical Keyboard Listener (Direct capture for SOCD and Remap slots)
    window.addEventListener('keydown', (e) => {
      if (e.target.tagName === 'INPUT' || e.target.tagName === 'TEXTAREA' || e.target.tagName === 'SELECT') return;

      const codeMap = {
        KeyA: 'A', KeyB: 'B', KeyC: 'C', KeyD: 'D', KeyE: 'E', KeyF: 'F', KeyG: 'G', KeyH: 'H',
        KeyI: 'I', KeyJ: 'J', KeyK: 'K', KeyL: 'L', KeyM: 'M', KeyN: 'N', KeyO: 'O', KeyP: 'P',
        KeyQ: 'Q', KeyR: 'R', KeyS: 'S', KeyT: 'T', KeyU: 'U', KeyV: 'V', KeyW: 'W', KeyX: 'X',
        KeyY: 'Y', KeyZ: 'Z',
        Digit1: '1', Digit2: '2', Digit3: '3', Digit4: '4', Digit5: '5', Digit6: '6', Digit7: '7',
        Digit8: '8', Digit9: '9', Digit0: '0',
        Space: 'Space', Tab: 'Tab', CapsLock: 'Caps', Enter: 'Enter', Escape: 'Esc', Backspace: 'Bksp',
        ShiftLeft: 'LShift', ShiftRight: 'RShift', ControlLeft: 'LCtrl', ControlRight: 'RCtrl',
        AltLeft: 'LAlt', AltRight: 'RAlt', ArrowUp: 'Up', ArrowDown: 'Down', ArrowLeft: 'Left', ArrowRight: 'Right',
        F1: 'F1', F2: 'F2', F3: 'F3', F4: 'F4', F5: 'F5', F6: 'F6', F7: 'F7', F8: 'F8', F9: 'F9', F10: 'F10', F11: 'F11', F12: 'F12',
        Numpad0: 'N0', Numpad1: 'N1', Numpad2: 'N2', Numpad3: 'N3', Numpad4: 'N4',
        Numpad5: 'N5', Numpad6: 'N6', Numpad7: 'N7', Numpad8: 'N8', Numpad9: 'N9',
        NumpadDivide: 'N/', NumpadMultiply: 'N*', NumpadSubtract: 'N-', NumpadAdd: 'N+',
        NumpadDecimal: 'N.', NumpadEnter: 'NEnter', NumLock: 'NLk'
      };

      const keyId = codeToKeyId(e.code) || codeMap[e.code] || e.key.toUpperCase();
      const keyObj = resolveKeyByName(keyId);
      if (!keyObj) return;

      // Visual press animation on keyboard
      const chassis = appState.currentTab === 'remap' ? remapKeyboardFrame : visualKeyboardFrame;
      const keyBtn = chassis?.querySelector(`.kb-key[data-key="${keyObj.id}"]`);
      if (keyBtn) {
        keyBtn.classList.add('phys-pressed');
        setTimeout(() => keyBtn.classList.remove('phys-pressed'), 140);
      }

      if (appState.currentTab === 'socd') {
        e.preventDefault();
        handleKeyClickSocd(keyObj);
      } else if (appState.currentTab === 'remap') {
        e.preventDefault();
        handleKeyClickRemap(keyObj);
      }
    });
  }

  async function saveMacroItem(m) {
    try {
      await invoke('save_macro', { macroCfg: m });
    } catch (e) {
      await invoke('save_macro', { macro_cfg: m }).catch(() => {});
    }
    triggerAutoSave();
  }

  // Handle Clicking Keys on Visual Keyboard in SOCD Mode
  function handleKeyClickSocd(key) {
    if (!key || key.spacer) return;
    const curProf = appState.profiles[appState.selectedProfileIdx];
    if (!curProf || !curProf.pairs) return;
    let curPair = curProf.pairs[appState.selectedPairIdx];
    if (!curPair) return;

    let [a, b] = (curPair.name || '').split('/');

    // Check if key is already used by another pair in current profile
    const existingIdx = curProf.pairs.findIndex((p, idx) => {
      if (idx === appState.selectedPairIdx) return false;
      const [pa, pb] = (p.name || '').split('/');
      return pa === key.id || pb === key.id;
    });
    if (existingIdx !== -1) {
      showSocdHint(`Key ${key.name} is already used in another pair.`, true);
      return;
    }

    const otherKeyId = appState.selectedSlot === 0 ? b : a;
    if (otherKeyId === key.id) {
      showSocdHint('Please select two different keys.', true);
      return;
    }

    if (appState.selectedSlot === 0) {
      a = key.id;
    } else {
      b = key.id;
    }

    curPair.name = `${a || '?'}/${b || '?'}`;
    const keyA = KEY_DICT[a];
    const keyB = KEY_DICT[b];
    if (keyA) {
      curPair.neg = { scancode: keyA.scancode, is_extended: !!keyA.ext, name: keyA.name };
    }
    if (keyB) {
      curPair.pos = { scancode: keyB.scancode, is_extended: !!keyB.ext, name: keyB.name };
    }

    appState.selectedSlot = 1 - appState.selectedSlot;
    showSocdHint('Click a slot, then click a key on the keyboard.', false);

    syncStateFromCurrentProfile();
    triggerAutoSave();

    renderAll();
  }

  // Handle Clicking Keys on Visual Keyboard in Remap Mode
  function handleKeyClickRemap(key) {
    if (!key || key.spacer) return;
    const curProf = appState.profiles[appState.selectedProfileIdx];
    if (!curProf) return;
    const list = appState.remapLayer === 'fn' ? (curProf.fn_rules = curProf.fn_rules || []) : (curProf.remaps = curProf.remaps || []);
    let curRule = list[appState.selectedRemapIdx];
    if (!curRule) {
      curRule = {
        from_scancode: key.scancode,
        from_is_extended: !!key.ext,
        from_name: key.name,
        to: { type: 'Key', value: { scancode: 0x01, is_extended: false, name: 'Esc' } }
      };
      list.push(curRule);
      appState.selectedRemapIdx = list.length - 1;
    }

    if (appState.selectedRemapSlot === 0) {
      curRule.from_scancode = key.scancode;
      curRule.from_is_extended = !!key.ext;
      curRule.from_name = key.name;
    } else {
      curRule.to = {
        type: 'Key',
        value: {
          scancode: key.scancode,
          is_extended: !!key.ext,
          name: key.name
        }
      };
    }

    appState.selectedRemapSlot = 1 - appState.selectedRemapSlot;
    showRemapHint('Click a slot, then click a key on the keyboard.', false);

    syncStateFromCurrentProfile();
    triggerAutoSave();
    renderRemapAll();
  }

  function showSocdHint(msg, isError) {
    socdHintText.textContent = msg;
    socdHintText.style.color = isError ? 'var(--accent-yellow)' : 'var(--text-muted)';
  }

  function showRemapHint(msg, isError) {
    remapHintText.textContent = msg;
    remapHintText.style.color = isError ? 'var(--accent-yellow)' : 'var(--text-muted)';
  }

  // Render Everything in SOCD Tab
  function renderAll() {
    updateProfileSelectorsUI();
    renderPairsList();
    renderSelectedPairBox();
    paintVisualKeyboard(visualKeyboardFrame);
    updateEngineToggleUI();
  }

  // Render Pairs List on Left Subpanel
  function renderPairsList() {
    pairsListContainer.innerHTML = '';

    if (appState.pairs.length === 0) {
      const empty = document.createElement('div');
      empty.className = 'pairs-empty-state';
      empty.style.color = 'var(--text-muted)';
      empty.style.padding = '14px 10px';
      empty.style.fontSize = '11px';
      empty.style.fontStyle = 'italic';
      empty.textContent = 'No SOCD pairs. Click "+ Add Pair" below.';
      pairsListContainer.appendChild(empty);
      return;
    }

    appState.pairs.forEach((p, idx) => {
      const item = document.createElement('div');
      const isSelected = idx === appState.selectedPairIdx;
      item.className = 'pair-item-row';
      item.setAttribute('role', 'button');
      item.tabIndex = 0;

      const color = PAIR_COLORS[idx % PAIR_COLORS.length];
      if (isSelected) {
        item.style.background = `${color}24`;
        item.style.border = `1px solid ${color}66`;
      }

      const keyText = `${p.a || '?'} / ${p.b || '?'}`;
      const modeObj = SOCD_MODES.find(m => m.id === p.mode) || SOCD_MODES[0];

      item.innerHTML = `
        <span class="pair-dot" style="background: ${color}; box-shadow: 0 0 6px ${color}88;"></span>
        <span class="pair-keys">${keyText}</span>
        <span class="pair-mode-badge">${modeObj.name}</span>
        <button type="button" class="pair-del-btn" title="Delete pair ${keyText}">✕</button>
      `;

      item.addEventListener('click', (e) => {
        if (e.target.closest('.pair-del-btn')) return;
        appState.selectedPairIdx = idx;
        appState.selectedSlot = 0;
        showSocdHint('Click a slot, then click a key on the keyboard.', false);
        renderAll();
      });

      const delBtn = item.querySelector('.pair-del-btn');
      delBtn.addEventListener('click', async (e) => {
        e.stopPropagation();
        e.preventDefault();
        await deletePairAtIndex(idx);
      });

      pairsListContainer.appendChild(item);
    });
  }

  // Render Selected Pair Slots & Mode
  function renderSelectedPairBox() {
    const curPair = appState.pairs[appState.selectedPairIdx];
    if (!curPair) {
      slotBtn0.textContent = '-';
      slotBtn1.textContent = '-';
      slotBtn0.style.border = '1px dashed var(--border-subtle)';
      slotBtn0.style.background = 'var(--bg-app)';
      slotBtn0.style.color = 'var(--text-muted)';
      slotBtn0.style.boxShadow = 'none';
      slotBtn1.style.border = '1px dashed var(--border-subtle)';
      slotBtn1.style.background = 'var(--bg-app)';
      slotBtn1.style.color = 'var(--text-muted)';
      slotBtn1.style.boxShadow = 'none';
      modeCards.forEach(c => c.classList.remove('active'));
      return;
    }

    const color = PAIR_COLORS[appState.selectedPairIdx % PAIR_COLORS.length];
    const fgColor = PAIR_FG[appState.selectedPairIdx % PAIR_FG.length];

    // Key 1
    slotBtn0.textContent = curPair.a || '?';
    updateSlotStyle(slotBtn0, appState.selectedSlot === 0, curPair.a, color, fgColor);

    // Key 2
    slotBtn1.textContent = curPair.b || '?';
    updateSlotStyle(slotBtn1, appState.selectedSlot === 1, curPair.b, color, fgColor);

    // Update Mode radio cards
    modeCards.forEach(c => {
      const m = c.dataset.mode;
      const isCardActive = m === curPair.mode;
      c.classList.toggle('active', isCardActive);
    });
  }

  function updateSlotStyle(btn, isSelected, val, activeColor, activeFg) {
    if (!btn) return;
    if (isSelected) {
      btn.style.border = `2px solid ${activeColor}`;
      btn.style.background = `${activeColor}22`;
      btn.style.color = activeFg;
      btn.style.boxShadow = `0 0 14px ${activeColor}44`;
    } else {
      btn.style.border = '1px dashed var(--text-dim)';
      btn.style.background = 'var(--bg-workspace)';
      btn.style.color = val ? 'var(--text-main)' : 'var(--text-muted)';
      btn.style.boxShadow = 'none';
    }
  }

  // Paint 104-Key Visual Keyboard Keys with Pair Colors
  function paintVisualKeyboard(container) {
    if (!container) return;
    const allKeys = container.querySelectorAll('.kb-key');

    // Build map: KeyID -> Pair Index
    const keyOwner = {};
    appState.pairs.forEach((p, idx) => {
      if (p.a && p.a !== '?') keyOwner[p.a] = idx;
      if (p.b && p.b !== '?') keyOwner[p.b] = idx;
    });

    allKeys.forEach(btn => {
      const keyId = btn.dataset.key;
      if (!keyId) return;

      const pairIdx = keyOwner[keyId];
      if (pairIdx !== undefined) {
        const isCurrentPair = pairIdx === appState.selectedPairIdx;
        const color = PAIR_COLORS[pairIdx % PAIR_COLORS.length];
        const fg = PAIR_FG[pairIdx % PAIR_FG.length];

        btn.style.background = `${color}${isCurrentPair ? '38' : '1f'}`;
        btn.style.border = `${isCurrentPair ? '2px' : '1px'} solid ${color}${isCurrentPair ? '' : '99'}`;
        btn.style.color = fg;
        btn.style.fontWeight = isCurrentPair ? '600' : '500';
        btn.style.boxShadow = isCurrentPair ? `0 0 10px ${color}55` : 'none';
      } else {
        // Reset default key paint
        btn.style.background = 'var(--bg-key)';
        btn.style.border = '1px solid var(--bg-key-border)';
        btn.style.color = 'var(--text-key)';
        btn.style.fontWeight = '400';
        btn.style.boxShadow = 'none';
      }
    });
  }

  // Remap Tab Rendering
  function renderRemapAll() {
    updateProfileSelectorsUI();
    renderRemapList();
    renderRemapSlots();
    paintRemapKeyboard();
  }

  function startRenameRemap(idx, item) {
    const curProf = appState.profiles[appState.selectedProfileIdx];
    if (!curProf) return;
    const list = appState.remapLayer === 'fn' ? (curProf.fn_rules = curProf.fn_rules || []) : (curProf.remaps = curProf.remaps || []);
    const rule = list[idx];
    if (!rule) return;

    const keysSpan = item.querySelector('.pair-keys');
    if (!keysSpan) return;

    const currentName = rule.name || `${rule.from_name || '?'} → ${rule.to ? (rule.to.type === 'Disabled' ? 'Disabled' : (rule.to.value ? rule.to.value.name : '?')) : '?'}`;
    const input = document.createElement('input');
    input.type = 'text';
    input.className = 'inline-rename-input';
    input.value = currentName;

    const finish = (commit) => {
      if (input.dataset.done) return;
      input.dataset.done = '1';
      const newName = input.value.trim();
      if (commit && newName) {
        rule.name = newName;
        syncStateFromCurrentProfile();
        try {
          triggerAutoSave();
        } catch (e) {
          console.error(e);
        }
      }
      renderRemapAll();
    };

    input.addEventListener('click', (e) => e.stopPropagation());
    input.addEventListener('dblclick', (e) => e.stopPropagation());
    input.addEventListener('keydown', (e) => {
      e.stopPropagation();
      if (e.key === 'Enter') {
        finish(true);
      } else if (e.key === 'Escape') {
        finish(false);
      }
    });
    input.addEventListener('blur', () => finish(true));

    keysSpan.replaceWith(input);
    input.focus();
    input.select();
  }

  function renderRemapList() {
    remapListContainer.innerHTML = '';

    if (appState.remaps.length === 0) {
      const empty = document.createElement('div');
      empty.className = 'remaps-empty-state';
      empty.style.color = 'var(--text-muted)';
      empty.style.padding = '14px 10px';
      empty.style.fontSize = '11px';
      empty.style.fontStyle = 'italic';
      empty.textContent = 'No remap rules. Click "+ Add Remap" below.';
      remapListContainer.appendChild(empty);
      return;
    }

    appState.remaps.forEach((r, idx) => {
      const item = document.createElement('div');
      const isSelected = idx === appState.selectedRemapIdx;
      item.className = 'pair-item-row';
      item.setAttribute('role', 'button');
      item.tabIndex = 0;
      if (isSelected) {
        item.style.background = 'rgba(255, 255, 255, 0.08)';
        item.style.borderColor = 'rgba(255, 255, 255, 0.25)';
      }

      const displayName = r.name || `${r.from || '?'} → ${r.to || '?'}`;
      const subBadge = r.name ? `<span class="pair-mode-badge">${r.from || '?'} → ${r.to || '?'}</span>` : '';

      item.innerHTML = `
        <span class="pair-keys" title="Double-click to rename">${displayName}</span>
        ${subBadge}
        <button type="button" class="pair-del-btn" title="Delete this remap">✕</button>
      `;

      item.addEventListener('click', (e) => {
        if (e.target.closest('.pair-del-btn') || e.target.closest('.inline-rename-input')) return;
        appState.selectedRemapIdx = idx;
        appState.selectedRemapSlot = 0;
        showRemapHint('Click a slot, then click a key on the keyboard.', false);
        renderRemapAll();
      });

      item.addEventListener('dblclick', (e) => {
        if (e.target.closest('.pair-del-btn')) return;
        e.preventDefault();
        e.stopPropagation();
        startRenameRemap(idx, item);
      });

      const delBtn = item.querySelector('.pair-del-btn');
      delBtn.addEventListener('click', async (e) => {
        e.stopPropagation();
        e.preventDefault();
        await deleteRemapAtIndex(idx);
      });

      remapListContainer.appendChild(item);
    });
  }

  function renderRemapSlots() {
    const curRemap = appState.remaps[appState.selectedRemapIdx];
    if (!curRemap) {
      slotRemapFrom.textContent = '-';
      slotRemapTo.textContent = '-';
      slotRemapFrom.classList.remove('active');
      slotRemapTo.classList.remove('active');
      slotRemapFrom.style.border = '1px dashed var(--border-subtle)';
      slotRemapFrom.style.background = 'var(--bg-app)';
      slotRemapFrom.style.color = 'var(--text-muted)';
      slotRemapFrom.style.boxShadow = 'none';
      slotRemapTo.style.border = '1px dashed var(--border-subtle)';
      slotRemapTo.style.background = 'var(--bg-app)';
      slotRemapTo.style.color = 'var(--text-muted)';
      slotRemapTo.style.boxShadow = 'none';
      remapModeCards.forEach(c => c.classList.remove('active'));
      return;
    }

    slotRemapFrom.textContent = curRemap.from || '?';
    slotRemapTo.textContent = curRemap.to || '?';
    updateRemapSlotHighlight();

    remapModeCards.forEach(c => {
      const t = c.dataset.remapType;
      c.classList.toggle('active', curRemap.isSuppressed ? t === 'Disabled' : t === 'Key');
    });
  }

  function updateRemapSlotHighlight() {
    const curRemap = appState.remaps[appState.selectedRemapIdx];
    if (!curRemap) return;

    updateSlotStyle(slotRemapFrom, appState.selectedRemapSlot === 0, curRemap.from, '#ffffff', '#ffffff');
    updateSlotStyle(slotRemapTo, appState.selectedRemapSlot === 1, curRemap.to, '#cbd5e1', '#e2e8f0');
  }

  function paintRemapKeyboard() {
    if (!remapKeyboardFrame) return;
    const allKeys = remapKeyboardFrame.querySelectorAll('.kb-key');
    const curRemap = appState.remaps[appState.selectedRemapIdx];

    allKeys.forEach(btn => {
      const keyId = btn.dataset.key;
      if (!keyId) return;

      const keyName = KEY_DICT[keyId]?.name;
      const isFrom = curRemap && (keyId === curRemap.from || keyName === curRemap.from);
      const isTo = curRemap && (keyId === curRemap.to || keyName === curRemap.to) && !curRemap.isSuppressed;

      if (isFrom) {
        btn.style.background = 'rgba(255, 255, 255, 0.15)';
        btn.style.border = '2px solid #ffffff';
        btn.style.color = '#ffffff';
        btn.style.boxShadow = '0 0 10px rgba(255, 255, 255, 0.35)';
      } else if (isTo) {
        btn.style.background = 'rgba(203, 213, 225, 0.12)';
        btn.style.border = '2px solid #cbd5e1';
        btn.style.color = '#e2e8f0';
        btn.style.boxShadow = '0 0 10px rgba(203, 213, 225, 0.25)';
      } else {
        btn.style.background = 'var(--bg-key)';
        btn.style.border = '1px solid var(--bg-key-border)';
        btn.style.color = 'var(--text-key)';
        btn.style.boxShadow = 'none';
      }
    });
  }

  // Profile Rendering
  function renderProfilesAll() {
    profilesSidebarList.innerHTML = '';
    appState.profiles.forEach((p, idx) => {
      const item = document.createElement('div');
      const isSelected = idx === appState.selectedProfileIdx;
      const isActive = p.id === appState.activeProfileId;
      item.className = 'pair-item-row';
      item.setAttribute('role', 'button');
      item.tabIndex = 0;
      if (isSelected) {
        item.style.background = 'rgba(255, 255, 255, 0.08)';
      }

      item.innerHTML = `
        <span class="pair-dot" style="background: ${isActive ? '#ffffff' : '#5b6372'}; box-shadow: ${isActive ? '0 0 6px rgba(255, 255, 255, 0.7)' : 'none'};"></span>
        <span class="pair-keys">${p.name}</span>
        ${p.id !== 'default' ? `<button type="button" class="pair-del-btn" title="Delete profile ${p.name}">✕</button>` : ''}
      `;

      item.addEventListener('click', (e) => {
        if (e.target.closest('.pair-del-btn')) return;
        appState.selectedProfileIdx = idx;
        syncStateFromCurrentProfile();
        renderProfilesAll();
        renderAll();
        renderRemapAll();
      });

      const delBtn = item.querySelector('.pair-del-btn');
      if (delBtn) {
        delBtn.addEventListener('click', async (e) => {
          e.stopPropagation();
          e.preventDefault();
          await deleteProfileAtIndex(idx);
        });
      }

      profilesSidebarList.appendChild(item);
    });

    const curProf = appState.profiles[appState.selectedProfileIdx];
    if (curProf) {
      profDisplayName.textContent = curProf.name;
      const pairCount = (curProf.pairs || []).length;
      const remapCount = (curProf.remaps || []).length;
      profSummaryText.textContent = `${pairCount} SOCD pair(s) · ${remapCount} remap(s)`;

      const isAct = curProf.id === appState.activeProfileId;
      if (curProf.id === 'default') {
        if (isAct) {
          btnActivateProfile.textContent = 'Active profile (Global)';
          btnActivateProfile.style.borderColor = 'rgba(255, 255, 255, 0.35)';
          btnActivateProfile.style.background = 'rgba(255, 255, 255, 0.1)';
          btnActivateProfile.style.color = '#ffffff';
          btnActivateProfile.title = 'Default (Global) profile is currently active';
        } else {
          btnActivateProfile.textContent = 'Activate profile (Global)';
          btnActivateProfile.style.borderColor = '#343944';
          btnActivateProfile.style.background = 'transparent';
          btnActivateProfile.style.color = 'var(--text-main)';
          btnActivateProfile.title = 'Click to switch back to Default (Global) profile';
        }
      } else {
        if (isAct) {
          btnActivateProfile.textContent = 'Deactivate profile';
          btnActivateProfile.style.borderColor = 'rgba(255, 122, 144, 0.6)';
          btnActivateProfile.style.background = 'rgba(255, 122, 144, 0.12)';
          btnActivateProfile.style.color = 'var(--accent-pink)';
          btnActivateProfile.title = 'Click to deactivate this profile (returns to Global)';
        } else {
          btnActivateProfile.textContent = 'Activate profile';
          btnActivateProfile.style.borderColor = 'rgba(255, 255, 255, 0.3)';
          btnActivateProfile.style.background = '#ffffff';
          btnActivateProfile.style.color = '#0a0c10';
          btnActivateProfile.title = 'Click to activate this profile in the engine';
        }
      }

      // Auto switch toggle button for this profile
      const isProfEnabled = curProf.enabled !== false;
      btnProfAutoToggle.textContent = isProfEnabled ? 'Active' : 'Disabled';
      btnProfAutoToggle.style.background = isProfEnabled ? '#ffffff' : '#232b3a';
      btnProfAutoToggle.style.color = isProfEnabled ? '#0a0c10' : 'var(--text-muted)';

      // Executable chips list
      profExeChips.innerHTML = '';
      if (curProf.id === 'default') {
        const chip = document.createElement('div');
        chip.className = 'exe-chip';
        chip.style.borderColor = 'rgba(255, 255, 255, 0.15)';
        chip.innerHTML = `
          <span class="exe-chip-name" style="color:var(--text-main);">Global Fallback (All Applications)</span>
        `;
        profExeChips.appendChild(chip);
        profFilePathRow.style.display = 'none';
        profFilePathRow.classList.add('hidden');
        profFullPathText.textContent = '';
        profFeedbackText.textContent = 'Default profile activates automatically when no registered game is running.';
        profInputProc.disabled = true;
        btnAddExeManual.disabled = true;
        btnBrowseExe.disabled = true;
        btnDetectProc.disabled = true;
      } else {
        profInputProc.disabled = false;
        btnAddExeManual.disabled = false;
        btnBrowseExe.disabled = false;
        btnDetectProc.disabled = false;

        const procs = curProf.process_names || [];
        if (procs.length === 0) {
          const empty = document.createElement('span');
          empty.className = 'exe-chips-empty';
          empty.textContent = 'No .exe files registered yet. Click "Browse .exe File" or "Detect Active Game" above.';
          profExeChips.appendChild(empty);
          profFeedbackText.textContent = 'Auto-switching ready: register game .exe files to activate profile automatically.';
        } else {
          procs.forEach((procName, pIdx) => {
            const chip = document.createElement('div');
            chip.className = 'exe-chip';
            chip.innerHTML = `
              <span class="exe-chip-name">${procName}</span>
              <button class="exe-chip-btn-remove" title="Remove ${procName}">✕</button>
            `;

            const removeBtn = chip.querySelector('.exe-chip-btn-remove');
            removeBtn.addEventListener('click', async (e) => {
              e.stopPropagation();
              curProf.process_names.splice(pIdx, 1);
              if (curProf.process_names.length === 0) {
                curProf.exe_path = null;
              }
              try {
                await invoke('save_profile', { profile: curProf });
                triggerAutoSave();
              } catch (err) {
                console.error(err);
              }
              renderProfilesAll();
            });

            profExeChips.appendChild(chip);
          });

          profFeedbackText.textContent = `Auto-switching active: automatically switches to "${curProf.name}" (<50µs) when ${procs.join(', ')} is focused.`;
        }

        // Full path display: only show if this specific profile has a non-empty exe_path
        if (curProf.exe_path && curProf.exe_path.trim().length > 0) {
          profFilePathRow.style.display = 'flex';
          profFilePathRow.classList.remove('hidden');
          profFullPathText.textContent = curProf.exe_path;
        } else {
          profFilePathRow.style.display = 'none';
          profFilePathRow.classList.add('hidden');
          profFullPathText.textContent = '';
        }
      }
    }
  }

  function startRenameMacro(idx, item) {
    const curM = appState.macros[idx];
    if (!curM) return;
    const keysSpan = item.querySelector('.pair-keys');
    if (!keysSpan) return;

    const input = document.createElement('input');
    input.type = 'text';
    input.className = 'inline-rename-input';
    input.value = curM.name;

    const finish = async (commit) => {
      if (input.dataset.done) return;
      input.dataset.done = '1';
      const newName = input.value.trim();
      if (commit && newName && newName !== curM.name) {
        curM.name = newName;
        if (macroTitleInput && idx === appState.selectedMacroIdx) {
          macroTitleInput.value = newName;
        }
        await saveMacroItem(curM);
        try {
          triggerAutoSave();
        } catch (e) {
          console.error(e);
        }
      }
      renderMacrosAll();
    };

    input.addEventListener('click', (e) => e.stopPropagation());
    input.addEventListener('dblclick', (e) => e.stopPropagation());
    input.addEventListener('keydown', (e) => {
      e.stopPropagation();
      if (e.key === 'Enter') {
        finish(true);
      } else if (e.key === 'Escape') {
        finish(false);
      }
    });
    input.addEventListener('blur', () => finish(true));

    keysSpan.replaceWith(input);
    input.focus();
    input.select();
  }

  // Macro Rendering
  function renderMacrosAll() {
    macroSidebarList.innerHTML = '';

    if (appState.macros.length === 0) {
      const empty = document.createElement('div');
      empty.className = 'macros-empty-state';
      empty.style.color = 'var(--text-muted)';
      empty.style.padding = '14px 10px';
      empty.style.fontSize = '11px';
      empty.style.fontStyle = 'italic';
      empty.textContent = 'No macros configured. Click "+ Add Macro" below.';
      macroSidebarList.appendChild(empty);
    }

    appState.macros.forEach((m, idx) => {
      const item = document.createElement('div');
      const isSelected = idx === appState.selectedMacroIdx;
      item.className = 'pair-item-row';
      item.setAttribute('role', 'button');
      item.tabIndex = 0;
      if (isSelected) {
        item.style.background = 'rgba(255, 255, 255, 0.08)';
        item.style.borderColor = 'rgba(255, 255, 255, 0.25)';
      }

      item.innerHTML = `
        <span class="pair-keys" title="Double-click to rename">${m.name}</span>
        <span class="pair-mode-badge">${m.trigger ? m.trigger.name : 'None'}</span>
        <button type="button" class="pair-del-btn" title="Delete macro ${m.name}">✕</button>
      `;

      item.addEventListener('click', (e) => {
        if (e.target.closest('.pair-del-btn') || e.target.closest('.inline-rename-input')) return;
        appState.selectedMacroIdx = idx;
        renderMacrosAll();
      });

      item.addEventListener('dblclick', (e) => {
        if (e.target.closest('.pair-del-btn')) return;
        e.preventDefault();
        e.stopPropagation();
        startRenameMacro(idx, item);
      });

      const delBtn = item.querySelector('.pair-del-btn');
      if (delBtn) {
        delBtn.addEventListener('click', async (e) => {
          e.stopPropagation();
          e.preventDefault();
          await deleteMacroAtIndex(idx);
        });
      }

      macroSidebarList.appendChild(item);
    });

    const curM = appState.macros[appState.selectedMacroIdx];
    if (curM) {
      macroTitleInput.value = curM.name;
      const trigName = curM.trigger ? curM.trigger.name : 'None';
      macroTriggerDisplayText.textContent = trigName;
      macroTriggerCustomInput.value = trigName === 'None' ? '' : trigName;
      macroRepeatPicker.value = String(curM.repeat_count || 1);
      macroStepsContainer.innerHTML = '';

      const steps = curM.steps || [];
      macroStepsCount.textContent = `${steps.length} step(s)`;

      if (steps.length > 0) {
        steps.forEach((st, sIdx) => {
          const row = document.createElement('div');
          row.className = 'macro-step-row';
          let contentHtml = '';
          if (st.action.type === 'KeyDown') {
            contentHtml = `
              <span class="step-tag-action click">Click</span>
              <span class="step-key-name">${st.action.value.name}</span>
            `;
          } else if (st.action.type === 'KeyUp') {
            contentHtml = `
              <span class="step-tag-action release">Release</span>
              <span class="step-key-name">${st.action.value.name}</span>
            `;
          } else if (st.action.type === 'Delay') {
            contentHtml = `
              <span class="step-tag-action delay">Delay</span>
              <span class="step-delay-val">${st.action.value.ms} ms</span>
            `;
          }

          row.innerHTML = `
            <span class="step-num">${sIdx + 1}</span>
            <div class="step-content">${contentHtml}</div>
            <button class="btn-step-delete" title="Delete this step">✕</button>
          `;

          const delBtn = row.querySelector('.btn-step-delete');
          delBtn.addEventListener('click', async () => {
            curM.steps.splice(sIdx, 1);
            await saveMacroItem(curM);
            renderMacrosAll();
          });

          macroStepsContainer.appendChild(row);
        });
      } else {
        macroStepsContainer.innerHTML = '<div style="color:var(--text-muted); padding:10px;">No sequence steps yet. Add Click/Release keys or delay below.</div>';
      }
    } else {
      macroTitleInput.value = '';
      macroTriggerDisplayText.textContent = 'None';
      macroTriggerCustomInput.value = '';
      macroRepeatPicker.value = '1';
      macroStepsContainer.innerHTML = '<div style="color:var(--text-muted); padding:10px;">No macro selected. Click "+ Add Macro" on the left to create one.</div>';
      macroStepsCount.textContent = '0 steps';
    }
  }

  function updateEngineToggleUI() {
    if (appState.engineEnabled) {
      btnSocdToggle.classList.remove('disabled');
      socdToggleText.textContent = 'SOCD ON';
      visualKeyboardFrame.classList.remove('disabled');
    } else {
      btnSocdToggle.classList.add('disabled');
      socdToggleText.textContent = 'SOCD OFF';
      visualKeyboardFrame.classList.add('disabled');
    }
  }

  // Test View Rendering
  function renderTestView() {
    updateProfileSelectorsUI();
    paintTestKeyboard();
    updateTestMonitorStats();
  }

  function resolveTestKeyStates() {
    testActiveOutputKeys.clear();
    testCancelledKeys.clear();

    const curProf = appState.profiles[appState.selectedProfileIdx];
    const isEngineActive = appState.engineEnabled;

    if (!curProf || !isEngineActive) {
      testPhysicalHeldKeys.forEach(k => testActiveOutputKeys.add(k));
      return;
    }

    const processed = new Set();
    const pairs = curProf.pairs || [];

    pairs.forEach(p => {
      const parts = (p.name || '').split('/');
      const negKey = parts[0]?.trim();
      const posKey = parts[1]?.trim();
      if (!negKey || !posKey) return;

      const isNegHeld = testPhysicalHeldKeys.has(negKey);
      const isPosHeld = testPhysicalHeldKeys.has(posKey);

      if (isNegHeld && isPosHeld) {
        processed.add(negKey);
        processed.add(posKey);

        const mode = p.mode || 'LastInput';
        const tNeg = testPhysicalHeldTimes.get(negKey) || 0;
        const tPos = testPhysicalHeldTimes.get(posKey) || 0;

        if (mode === 'Neutral') {
          testCancelledKeys.add(negKey);
          testCancelledKeys.add(posKey);
        } else if (mode === 'FirstInputPriority' || mode === 'FirstInput') {
          if (tNeg <= tPos) {
            testActiveOutputKeys.add(negKey);
            testCancelledKeys.add(posKey);
          } else {
            testActiveOutputKeys.add(posKey);
            testCancelledKeys.add(negKey);
          }
        } else if (mode.startsWith('AbsolutePriority') || mode.startsWith('Absolute')) {
          const favored = (p.favored || posKey);
          const other = favored === negKey ? posKey : negKey;
          testActiveOutputKeys.add(favored);
          testCancelledKeys.add(other);
        } else {
          // LastInputPriority (Default)
          if (tPos >= tNeg) {
            testActiveOutputKeys.add(posKey);
            testCancelledKeys.add(negKey);
          } else {
            testActiveOutputKeys.add(negKey);
            testCancelledKeys.add(posKey);
          }
        }
      } else if (isNegHeld) {
        processed.add(negKey);
        testActiveOutputKeys.add(negKey);
      } else if (isPosHeld) {
        processed.add(posKey);
        testActiveOutputKeys.add(posKey);
      }
    });

    testPhysicalHeldKeys.forEach(k => {
      if (processed.has(k)) return;
      const remapList = (appState.remapLayer === 'fn' ? curProf.fn_rules : curProf.remaps) || [];
      const remap = remapList.find(r => r.from_name === k || (KEY_DICT[k] && KEY_DICT[k].name === r.from_name));
      if (remap) {
        if (remap.to?.type === 'Disabled') {
          testCancelledKeys.add(k);
        } else if (remap.to?.value?.name) {
          testActiveOutputKeys.add(remap.to.value.name);
        } else {
          testActiveOutputKeys.add(k);
        }
      } else {
        testActiveOutputKeys.add(k);
      }
    });
  }

  function paintTestKeyboard() {
    if (!testKeyboardFrame) return;
    const allKeys = testKeyboardFrame.querySelectorAll('.kb-key');
    const curProf = appState.profiles[appState.selectedProfileIdx];

    const socdKeys = new Set();
    if (curProf && curProf.pairs) {
      curProf.pairs.forEach(p => {
        const parts = (p.name || '').split('/');
        if (parts[0]) socdKeys.add(parts[0].trim());
        if (parts[1]) socdKeys.add(parts[1].trim());
      });
    }

    const remapKeys = new Set();
    const list = appState.remapLayer === 'fn' ? curProf?.fn_rules : curProf?.remaps;
    if (list) {
      list.forEach(r => {
        if (r.from_name) remapKeys.add(r.from_name);
      });
    }

    allKeys.forEach(btn => {
      const keyId = btn.dataset.key;
      if (!keyId) return;

      const keyName = KEY_DICT[keyId]?.name;
      const isActive = testActiveOutputKeys.has(keyId) || (keyName && testActiveOutputKeys.has(keyName));
      const isCancelled = testCancelledKeys.has(keyId) || (keyName && testCancelledKeys.has(keyName));

      btn.classList.toggle('test-held', isActive);
      btn.classList.toggle('test-socd-cancelled', isCancelled);

      if (isActive) {
        btn.style.background = '#ffffff';
        btn.style.color = '#0a0c10';
        btn.style.borderColor = '#ffffff';
        btn.style.boxShadow = '0 0 14px rgba(255, 255, 255, 0.9)';
        btn.style.fontWeight = '700';
      } else if (isCancelled) {
        btn.style.background = 'rgba(244, 63, 94, 0.15)';
        btn.style.color = 'var(--accent-danger)';
        btn.style.borderColor = 'rgba(244, 63, 94, 0.7)';
        btn.style.boxShadow = '0 0 10px rgba(244, 63, 94, 0.4)';
        btn.style.fontWeight = '700';
      } else if (socdKeys.has(keyId) || (keyName && socdKeys.has(keyName))) {
        btn.style.background = 'rgba(255, 255, 255, 0.08)';
        btn.style.borderColor = 'rgba(255, 255, 255, 0.4)';
        btn.style.color = '#ffffff';
        btn.style.fontWeight = '500';
        btn.style.boxShadow = 'none';
      } else if (remapKeys.has(keyId) || (keyName && remapKeys.has(keyName))) {
        btn.style.background = 'rgba(203, 213, 225, 0.06)';
        btn.style.borderColor = 'rgba(203, 213, 225, 0.3)';
        btn.style.color = '#cbd5e1';
        btn.style.fontWeight = '500';
        btn.style.boxShadow = 'none';
      } else {
        btn.style.background = 'var(--bg-key)';
        btn.style.borderColor = 'var(--bg-key-border)';
        btn.style.color = 'var(--text-key)';
        btn.style.fontWeight = '400';
        btn.style.boxShadow = 'none';
      }
    });
  }

  function updateTestMonitorStats(physKey = null, outText = null, latencyUs = null) {
    if (testMonProfile) {
      const curProf = appState.profiles[appState.selectedProfileIdx];
      testMonProfile.textContent = curProf ? curProf.name : 'Default';
    }
    if (testMonEngine) {
      testMonEngine.textContent = appState.engineEnabled ? 'Active' : 'Bypassed';
      testMonEngine.style.color = appState.engineEnabled ? '#ffffff' : 'var(--text-muted)';
    }
    if (physKey && testMonPhys) {
      testMonPhys.textContent = physKey;
    }
    if (outText && testMonOut) {
      testMonOut.textContent = outText;
    }
    if (latencyUs !== null && latencyUs !== undefined && testMonLatency) {
      testMonLatency.textContent = `${latencyUs} µs`;
    }
    if (testMonHeld) {
      if (testActiveOutputKeys.size > 0) {
        let txt = Array.from(testActiveOutputKeys).join(', ');
        if (testCancelledKeys.size > 0) {
          txt += ` [${Array.from(testCancelledKeys).join(', ')} cancelled]`;
        }
        testMonHeld.textContent = txt;
      } else if (testCancelledKeys.size > 0) {
        testMonHeld.textContent = `None [${Array.from(testCancelledKeys).join(', ')} cancelled]`;
      } else {
        testMonHeld.textContent = 'None';
      }
    }
  }

  function handleTestKeyEvent(keyName, isDown, details = null) {
    if (!keyName) return;

    if (keyName.startsWith('PHYS ')) {
      keyName = keyName.replace(/^PHYS\s+/, '').split(' ')[0];
    }

    if (isDown) {
      testPhysicalHeldKeys.add(keyName);
      testPhysicalHeldTimes.set(keyName, performance.now());
    } else {
      testPhysicalHeldKeys.delete(keyName);
      testPhysicalHeldTimes.delete(keyName);
    }

    // Resolve active vs cancelled keys according to current SOCD profile
    resolveTestKeyStates();
    paintTestKeyboard();

    const physDisplay = `${keyName} (${isDown ? 'CLICK' : 'RELEASE'})`;
    let engineOut = details?.out;
    let eventStatus = 'Direct Pass';

    const curProf = appState.profiles[appState.selectedProfileIdx];
    const isEngineActive = appState.engineEnabled;

    if (curProf && isEngineActive) {
      const pair = (curProf.pairs || []).find(p => {
        const parts = (p.name || '').split('/');
        return parts[0]?.trim() === keyName || parts[1]?.trim() === keyName;
      });

      if (pair) {
        const parts = (pair.name || '').split('/');
        const other = parts[0]?.trim() === keyName ? parts[1]?.trim() : parts[0]?.trim();
        const otherHeld = testPhysicalHeldKeys.has(other);
        const mode = pair.mode || 'LastInput';

        if (testCancelledKeys.has(keyName)) {
          eventStatus = `SOCD (${mode}) → ${keyName} Cancelled`;
          if (!engineOut) {
            engineOut = `${keyName} release`;
          }
        } else if (otherHeld) {
          eventStatus = `SOCD (${mode}) → ${keyName} Active Output`;
          if (!engineOut) {
            engineOut = isDown ? `${other} release, ${keyName} click` : `${other} click`;
          }
        } else {
          eventStatus = `SOCD (${mode}) → Single Input`;
          if (!engineOut) {
            engineOut = isDown ? `${keyName} click` : `${keyName} release`;
          }
        }
      } else {
        const remap = (curProf.remaps || []).find(r => r.from_name === keyName);
        if (remap) {
          const toTarget = remap.to?.type === 'Disabled' ? 'Disabled' : (remap.to?.value?.name || '?');
          eventStatus = `Remapped (${remap.from_name} -> ${toTarget})`;
          if (!engineOut) {
            engineOut = remap.to?.type === 'Disabled' ? '(suppressed)' : (isDown ? `${toTarget} click` : `${toTarget} release`);
          }
        } else {
          const macro = (appState.macros || []).find(m => m.trigger?.name === keyName);
          if (macro) {
            eventStatus = `Macro (${macro.name})`;
          }
        }
      }
    }

    if (!engineOut) {
      engineOut = isDown ? `${keyName} click` : `${keyName} release`;
    }

    const latency = details?.latency_us !== undefined ? details.latency_us : 0;
    updateTestMonitorStats(physDisplay, engineOut, latency);

    appendTestStreamEvent({
      time: new Date().toLocaleTimeString('en-GB') + '.' + String(Date.now() % 1000).padStart(3, '0'),
      action: isDown ? 'CLICK' : 'RELEASE',
      phys: keyName,
      out: engineOut,
      latency: `${latency} µs`,
      status: eventStatus
    });
  }

  function appendTestStreamEvent(evt) {
    if (!testStreamTbody) return;

    const emptyRow = testStreamTbody.querySelector('.test-stream-empty');
    if (emptyRow) {
      emptyRow.closest('tr')?.remove();
    }

    const tr = document.createElement('tr');
    tr.className = 'test-stream-row';
    tr.innerHTML = `
      <td class="stream-col-time">${evt.time}</td>
      <td class="stream-col-action"><span class="badge-stream-action ${evt.action.toLowerCase()}">${evt.action}</span></td>
      <td class="stream-col-key"><strong>${evt.phys}</strong></td>
      <td class="stream-col-out">${evt.out}</td>
      <td class="stream-col-lat">${evt.latency}</td>
      <td class="stream-col-status">${evt.status}</td>
    `;

    testStreamTbody.insertBefore(tr, testStreamTbody.firstChild);

    while (testStreamTbody.children.length > 50) {
      testStreamTbody.removeChild(testStreamTbody.lastChild);
    }
  }

  function clearTestLog() {
    testPhysicalHeldKeys.clear();
    testPhysicalHeldTimes.clear();
    testActiveOutputKeys.clear();
    testCancelledKeys.clear();
    if (testStreamTbody) {
      testStreamTbody.innerHTML = '<tr><td colspan="6" class="test-stream-empty">No events captured yet. Press any key on your keyboard.</td></tr>';
    }
    if (testMonPhys) testMonPhys.textContent = '-';
    if (testMonOut) testMonOut.textContent = '-';
    if (testMonLatency) testMonLatency.textContent = '0 µs';
    if (testMonHeld) testMonHeld.textContent = 'None';
    paintTestKeyboard();
  }

  // Live Physical Key Press Highlights & Hardware Mouse/Keyboard Recording
  function setupLiveKeyListeners() {
    listen('socd_event', (event) => {
      const payload = event.payload;
      if (payload) {
        let kName = payload.key || payload.key_name || payload.name;
        if (kName && typeof kName === 'string') {
          if (kName.startsWith('PHYS ')) {
            kName = kName.replace(/^PHYS\s+/, '').split(' ')[0];
          }
          const isDown = typeof payload.down === 'boolean' ? payload.down : (payload.is_down ?? true);
          handleTestKeyEvent(kName, isDown, payload);
          highlightPhysicalKey(kName, isDown);
          if (macroRecordingMode && isDown) {
            applyRecordedKey(kName);
          }
        }
      }
    });

    listen('profile_switched', (event) => {
      const payload = event.payload;
      if (!payload) return;
      const newId = typeof payload === 'string' ? payload : payload.new_profile_id;
      if (newId) {
        appState.activeProfileId = newId;
        const found = appState.profiles.findIndex(p => p.id === newId);
        if (found !== -1) appState.selectedProfileIdx = found;
        syncStateFromCurrentProfile();
        renderProfilesAll();
        renderAll();
        renderRemapAll();
        if (appState.currentTab === 'test') renderTestView();
      }
    });

    // Window key listeners for instant local feedback & testing
    window.addEventListener('keydown', (e) => {
      if (e.target.tagName === 'INPUT' || e.target.tagName === 'TEXTAREA' || e.target.tagName === 'SELECT') return;
      const keyId = codeToKeyId(e.code) || e.key.toUpperCase();
      if (keyId) {
        handleTestKeyEvent(keyId, true);
        highlightPhysicalKey(keyId, true);
        if (macroRecordingMode) {
          applyRecordedKey(keyId);
        }
      }
    });

    window.addEventListener('keyup', (e) => {
      if (e.target.tagName === 'INPUT' || e.target.tagName === 'TEXTAREA' || e.target.tagName === 'SELECT') return;
      const keyId = codeToKeyId(e.code) || e.key.toUpperCase();
      if (keyId) {
        handleTestKeyEvent(keyId, false);
        highlightPhysicalKey(keyId, false);
      }
    });
  }

  function codeToKeyId(code) {
    if (code.startsWith('Key')) return code.slice(3);
    if (code.startsWith('Digit')) return code.slice(5);
    if (/^F\d+$/.test(code)) return code;
    if (code === 'Space') return 'Space';
    if (code === 'Backspace') return 'Bksp';
    if (code === 'Tab') return 'Tab';
    if (code === 'CapsLock') return 'Caps';
    if (code === 'Enter') return 'Enter';
    if (code === 'Escape') return 'Esc';
    if (code === 'ShiftLeft') return 'LShift';
    if (code === 'ShiftRight') return 'RShift';
    if (code === 'ControlLeft') return 'LCtrl';
    if (code === 'ControlRight') return 'RCtrl';
    if (code === 'AltLeft') return 'LAlt';
    if (code === 'AltRight') return 'RAlt';
    if (code === 'ArrowUp') return 'Up';
    if (code === 'ArrowDown') return 'Down';
    if (code === 'ArrowLeft') return 'Left';
    if (code === 'ArrowRight') return 'Right';
    if (code === 'Insert') return 'Ins';
    if (code === 'Delete') return 'Del';
    if (code === 'Home') return 'Home';
    if (code === 'End') return 'End';
    if (code === 'PageUp') return 'PgUp';
    if (code === 'PageDown') return 'PgDn';
    if (code === 'PrintScreen') return 'PrtSc';
    if (code === 'ScrollLock') return 'ScrLk';
    if (code === 'Pause') return 'Pause';

    // Numpad Keys
    if (code === 'Numpad0') return 'N0';
    if (code === 'Numpad1') return 'N1';
    if (code === 'Numpad2') return 'N2';
    if (code === 'Numpad3') return 'N3';
    if (code === 'Numpad4') return 'N4';
    if (code === 'Numpad5') return 'N5';
    if (code === 'Numpad6') return 'N6';
    if (code === 'Numpad7') return 'N7';
    if (code === 'Numpad8') return 'N8';
    if (code === 'Numpad9') return 'N9';
    if (code === 'NumpadDivide') return 'N/';
    if (code === 'NumpadMultiply') return 'N*';
    if (code === 'NumpadSubtract') return 'N-';
    if (code === 'NumpadAdd') return 'N+';
    if (code === 'NumpadDecimal') return 'N.';
    if (code === 'NumpadEnter') return 'NEnter';
    if (code === 'NumLock') return 'NLk';

    return null;
  }

  function highlightPhysicalKey(keyId, isDown) {
    const keyObj = resolveKeyByName(keyId);
    const lookupId = keyObj ? keyObj.id : keyId;
    document.querySelectorAll(`.visual-keyboard-chassis .kb-key[data-key="${lookupId}"], .visual-keyboard-chassis .kb-key[data-key="${keyId}"]`).forEach(btn => {
      btn.classList.toggle('phys-pressed', isDown);
    });
  }

  // Loaders
  async function loadInitialConfig() {
    try {
      const cfg = await invoke('get_config');
      appState.config = cfg;
      appState.engineEnabled = cfg.enabled;
      appState.activeProfileId = cfg.active_profile_id;
      appState.autoGameSwitch = cfg.auto_profile_switch;
      if (!cfg.disclaimer_accepted) {
        disclaimerModal.classList.remove('hidden');
      }
      btnToggleAutoDetect.classList.toggle('active', cfg.auto_profile_switch);
    } catch (e) {
      console.error(e);
    }
  }

  async function loadProfiles() {
    try {
      const profs = await invoke('get_profiles');
      appState.profiles = profs || [];
      const act = await invoke('get_active_profile');
      appState.activeProfileId = act.id;
      appState.selectedProfileIdx = appState.profiles.findIndex(p => p.id === act.id);
      if (appState.selectedProfileIdx === -1) appState.selectedProfileIdx = 0;
    } catch (e) {
      console.error(e);
    }
  }

  async function loadDriverStatus() {
    try {
      const status = await invoke('get_driver_status');
      const isB = status.mode === 'DriverLevel' || status.active_backend?.includes('B') || status.active_backend?.includes('Driver');
      headerDriverLabel.textContent = isB ? 'EndCoder B (Driver)' : 'EndCoder A (UserMode)';
      headerDriverDot.style.background = '#ffffff';
      headerDriverDot.style.boxShadow = '0 0 6px rgba(255, 255, 255, 0.7)';
    } catch (e) {
      console.error(e);
    }
  }

  // Floating Toast Notification
  function showToast(message, duration = 3000) {
    let toast = document.getElementById('arvane-toast');
    if (!toast) {
      toast = document.createElement('div');
      toast.id = 'arvane-toast';
      toast.className = 'arvane-toast';
      document.body.appendChild(toast);
    }
    toast.textContent = message;
    toast.classList.add('show');
    clearTimeout(toast._timeout);
    toast._timeout = setTimeout(() => {
      toast.classList.remove('show');
    }, duration);
  }

  // Populate Keyboard Selection Dropdown
  function populateDeviceDropdown() {
    const sel = document.getElementById('device-select');
    if (!sel) return;

    sel.innerHTML = '';

    // Standard preset group
    const grpPresets = document.createElement('optgroup');
    grpPresets.label = 'Global & Type Presets';

    const optAll = document.createElement('option');
    optAll.value = 'all';
    optAll.textContent = 'All Keyboards (Global)';
    grpPresets.appendChild(optAll);

    const optBuiltin = document.createElement('option');
    optBuiltin.value = 'builtin';
    optBuiltin.textContent = 'Built-in Keyboard Only';
    grpPresets.appendChild(optBuiltin);

    const optExternal = document.createElement('option');
    optExternal.value = 'external';
    optExternal.textContent = 'External Keyboards Only';
    grpPresets.appendChild(optExternal);

    sel.appendChild(grpPresets);

    // Detected hardware devices group
    if (appState.devices && appState.devices.length > 0) {
      const grpDevs = document.createElement('optgroup');
      grpDevs.label = 'Physical Keyboards';

      appState.devices.forEach((dev) => {
        const opt = document.createElement('option');
        if (dev.path) {
          opt.value = `path:${dev.path}`;
        } else if (dev.vid !== null && dev.pid !== null) {
          opt.value = `vidpid:${dev.vid}:${dev.pid}`;
        } else {
          opt.value = `handle:${dev.handle}`;
        }
        const tag = dev.is_builtin ? '[Built-in]' : '[External]';
        opt.textContent = `${tag} ${dev.friendly_name || 'Keyboard'}`;
        grpDevs.appendChild(opt);
      });

      sel.appendChild(grpDevs);
    }

    syncSelectedDeviceInDropdown();
  }

  function syncSelectedDeviceInDropdown() {
    const sel = document.getElementById('device-select');
    if (!sel) return;

    const filter = appState.config?.filter;
    if (!filter || filter === 'All' || (typeof filter === 'object' && filter.All !== undefined)) {
      sel.value = 'all';
    } else if (filter === 'BuiltinOnly' || (typeof filter === 'object' && filter.BuiltinOnly !== undefined)) {
      sel.value = 'builtin';
    } else if (filter === 'ExternalOnly' || (typeof filter === 'object' && filter.ExternalOnly !== undefined)) {
      sel.value = 'external';
    } else if (typeof filter === 'object') {
      if (filter.ByPath) {
        sel.value = `path:${filter.ByPath}`;
      } else if (filter.ByVidPid) {
        sel.value = `vidpid:${filter.ByVidPid[0]}:${filter.ByVidPid[1]}`;
      } else if (filter.ByHandle !== undefined) {
        sel.value = `handle:${filter.ByHandle}`;
      }
    }
  }

  async function onDeviceSelectChange() {
    const sel = document.getElementById('device-select');
    if (!sel) return;

    const val = sel.value;
    let filterObj = 'All';

    if (val === 'all') {
      filterObj = 'All';
    } else if (val === 'builtin') {
      filterObj = 'BuiltinOnly';
    } else if (val === 'external') {
      filterObj = 'ExternalOnly';
    } else if (val.startsWith('path:')) {
      filterObj = { ByPath: val.slice(5) };
    } else if (val.startsWith('vidpid:')) {
      const parts = val.slice(7).split(':');
      filterObj = { ByVidPid: [parseInt(parts[0], 10), parseInt(parts[1], 10)] };
    } else if (val.startsWith('handle:')) {
      filterObj = { ByHandle: parseInt(val.slice(7), 10) };
    }

    try {
      await invoke('update_filter', { filter: filterObj });
      if (!appState.config) appState.config = {};
      appState.config.filter = filterObj;
      const text = sel.options[sel.selectedIndex]?.text || 'Keyboard';
      showToast(`Target keyboard: ${text}`);
    } catch (err) {
      console.error('Failed to update filter:', err);
    }
  }

  async function loadDevices() {
    try {
      const devs = await invoke('get_devices');
      appState.devices = devs || [];
      populateDeviceDropdown();
    } catch (e) {
      console.error(e);
    }
  }

  async function loadMacros() {
    try {
      const macs = await invoke('get_macros');
      appState.macros = macs || [];
      appState.selectedMacroIdx = 0;
    } catch (e) {
      console.error(e);
    }
  }

  let autoSaveDebounce = null;
  function triggerAutoSave(statusText = 'Auto-saved') {
    const pills = document.querySelectorAll('.autosave-pill');
    const indicators = document.querySelectorAll('.save-status-indicator');

    indicators.forEach(el => el.textContent = 'Saving...');
    pills.forEach(p => {
      p.classList.remove('saved');
      p.classList.add('saving');
    });

    if (autoSaveDebounce) clearTimeout(autoSaveDebounce);
    autoSaveDebounce = setTimeout(async () => {
      try {
        await saveCurrentConfig();
        indicators.forEach(el => el.textContent = statusText);
        pills.forEach(p => {
          p.classList.remove('saving');
          p.classList.add('saved');
        });
      } catch (e) {
        console.error('Auto-save error:', e);
        indicators.forEach(el => el.textContent = 'Save failed');
        pills.forEach(p => p.classList.remove('saving'));
      }
    }, 120);
  }

  async function executeManualSave() {
    if (autoSaveDebounce) clearTimeout(autoSaveDebounce);

    const allManualBtns = document.querySelectorAll('.btn-manual-save');
    const allPills = document.querySelectorAll('.autosave-pill');
    const allIndicators = document.querySelectorAll('.save-status-indicator');

    allManualBtns.forEach(btn => {
      btn.classList.add('saving');
      const label = btn.querySelector('.btn-save-label');
      if (label) label.textContent = 'Saving...';
    });
    allPills.forEach(p => {
      p.classList.remove('saved');
      p.classList.add('saving');
    });
    allIndicators.forEach(i => i.textContent = 'Saving...');

    try {
      await saveCurrentConfig();

      allManualBtns.forEach(btn => {
        btn.classList.remove('saving');
        btn.classList.add('saved-success');
        const icon = btn.querySelector('.btn-save-icon');
        const label = btn.querySelector('.btn-save-label');
        if (icon) icon.textContent = '✓';
        if (label) label.textContent = 'Saved!';
      });

      allPills.forEach(p => {
        p.classList.remove('saving');
        p.classList.add('saved');
      });
      allIndicators.forEach(i => i.textContent = 'Saved manually');

      showSocdHint('Configuration saved manually & active in engine!', false);
      showRemapHint('Configuration saved manually & active in engine!', false);

      setTimeout(() => {
        allManualBtns.forEach(btn => {
          btn.classList.remove('saved-success');
          const icon = btn.querySelector('.btn-save-icon');
          const label = btn.querySelector('.btn-save-label');
          if (icon) icon.textContent = '';
          if (label) label.textContent = 'Manual save';
        });
      }, 1800);
    } catch (err) {
      console.error('Manual save failed:', err);
      allManualBtns.forEach(btn => {
        btn.classList.remove('saving');
        const label = btn.querySelector('.btn-save-label');
        if (label) label.textContent = 'Save failed';
      });
      allPills.forEach(p => p.classList.remove('saving'));
      allIndicators.forEach(i => i.textContent = 'Save failed');
      showSocdHint('Failed to save configuration manually.', true);
      showRemapHint('Failed to save configuration manually.', true);
    }
  }

  async function saveCurrentConfig() {
    const curProf = appState.profiles[appState.selectedProfileIdx];
    if (curProf) {
      curProf.pairs = appState.pairs.filter(p => p.a && p.b && p.a !== '?' && p.b !== '?').map(p => {
        const keyA = KEY_DICT[p.a] || { scancode: 0, ext: false, name: p.a };
        const keyB = KEY_DICT[p.b] || { scancode: 0, ext: false, name: p.b };
        return {
          name: `${p.a}/${p.b}`,
          mode: p.mode,
          neg: { scancode: keyA.scancode, is_extended: !!keyA.ext, name: keyA.name },
          pos: { scancode: keyB.scancode, is_extended: !!keyB.ext, name: keyB.name }
        };
      });
      await invoke('save_profile', { profile: curProf });
      if (curProf.id === appState.activeProfileId) {
        showSocdHint('Changes saved & active in engine!', false);
        showRemapHint('Changes saved & active in engine!', false);
      } else {
        showSocdHint('Saved to profile. Click "Activate" to run in engine.', false);
        showRemapHint('Saved to profile. Click "Activate" to run in engine.', false);
      }
    }
    // Also save current macro if selected
    if (appState.macros && appState.macros.length > 0 && appState.selectedMacroIdx >= 0 && appState.macros[appState.selectedMacroIdx]) {
      const curMacro = appState.macros[appState.selectedMacroIdx];
      try {
        await invoke('save_macro', { macroCfg: curMacro });
      } catch (e) {
        await invoke('save_macro', { macro_cfg: curMacro }).catch(() => {});
      }
    }
  }

  // Mock Fallbacks
  function mockInvoke(cmd, args) {
    if (cmd === 'get_config') return Promise.resolve({
      enabled: true, disclaimer_accepted: true, auto_profile_switch: true, active_profile_id: 'default'
    });
    if (cmd === 'get_profiles') {
      if (!appState.profiles || appState.profiles.length === 0) {
        appState.profiles = [
          { id: 'default', name: 'Default', process_names: ['All applications'], pairs: [{ name: 'A/D', mode: 'LastInputPriority' }, { name: 'W/S', mode: 'Neutral' }], remaps: [], fn_rules: [] },
          { id: 'valorant', name: 'Valorant', process_names: ['valorant.exe'], pairs: [{ name: 'A/D', mode: 'LastInputPriority' }], remaps: [], fn_rules: [] },
          { id: 'cs2', name: 'CS2', process_names: ['cs2.exe'], pairs: [{ name: 'A/D', mode: 'LastInputPriority' }], remaps: [], fn_rules: [] }
        ];
      }
      return Promise.resolve(appState.profiles);
    }
    if (cmd === 'get_driver_status') {
      const mode = appState.backendMode || 'UserMode';
      return Promise.resolve({
        mode,
        active_backend: mode === 'DriverLevel' ? 'EndCoder B (Driver)' : 'EndCoder A (UserMode)',
        driver_installed: true
      });
    }
    if (cmd === 'set_backend_mode') {
      appState.backendMode = args.mode;
      return Promise.resolve({
        mode: args.mode,
        active_backend: args.mode === 'DriverLevel' ? 'EndCoder B (Driver)' : 'EndCoder A (UserMode)',
        driver_installed: true
      });
    }
    if (cmd === 'get_macros') {
      if (!appState.macros || appState.macros.length === 0) {
        appState.macros = [
          { id: 'm1', name: 'Quick reload', trigger: { name: 'F5', scancode: 0x3F, is_extended: false }, steps: [
            { action: { type: 'KeyDown', value: { scancode: 0x13, is_extended: false, name: 'R' } } },
            { action: { type: 'Delay', value: { ms: 50 } } },
            { action: { type: 'KeyUp', value: { scancode: 0x13, is_extended: false, name: 'R' } } }
          ], enabled: true }
        ];
      }
      return Promise.resolve(appState.macros);
    }
    if (cmd === 'save_macro') {
      const m = args.macroCfg || args.macro_cfg;
      if (m) {
        const idx = appState.macros.findIndex(x => x.id === m.id);
        if (idx >= 0) appState.macros[idx] = m;
        else appState.macros.push(m);
      }
      return Promise.resolve();
    }
    if (cmd === 'delete_macro') {
      const mid = args.macroId || args.macro_id;
      appState.macros = (appState.macros || []).filter(m => m.id !== mid);
      return Promise.resolve();
    }
    if (cmd === 'toggle_engine') return Promise.resolve(!appState.engineEnabled);
    if (cmd === 'pick_executable_file') return Promise.resolve({
      file_name: 'game.exe',
      file_path: 'C:\\Games\\CustomGame\\game.exe'
    });
    if (cmd === 'get_active_process') return Promise.resolve('cs2.exe');
    if (cmd === 'create_profile') {
      const newP = {
        id: (args.name || 'profile').toLowerCase().replace(/\s+/g, '_'),
        name: args.name || 'New Profile',
        process_names: args.process_names || args.processNames || [],
        pairs: [{ name: 'A/D', mode: 'LastInputPriority' }, { name: 'W/S', mode: 'LastInputPriority' }],
        remaps: [],
        fn_rules: []
      };
      if (appState.profiles) appState.profiles.push(newP);
      return Promise.resolve(newP);
    }
    if (cmd === 'delete_profile') {
      const pid = args.profileId || args.profile_id;
      if (appState.profiles) appState.profiles = appState.profiles.filter(p => p.id !== pid);
      return Promise.resolve();
    }
    if (cmd === 'save_profile') {
      if (args.profile && appState.profiles) {
        const idx = appState.profiles.findIndex(p => p.id === args.profile.id);
        if (idx >= 0) appState.profiles[idx] = args.profile;
      }
      return Promise.resolve();
    }
    return Promise.resolve(null);
  }

  document.addEventListener('DOMContentLoaded', init);
})();
