/* Settings window logic. */
(() => {
  const i18n = window.BidiFixI18n || {
    setLang() {},
    tr: (key) => key,
    applyStatic() {}
  };
  const { setLang, tr, applyStatic } = i18n;
  const tauri = window.__TAURI__;
  const invoke = tauri?.core?.invoke;

  function call(command, args) {
    return invoke ? invoke(command, args) : Promise.reject(new Error("Tauri is unavailable."));
  }

  const DEFAULTS = {
    shortcut: "Ctrl+Alt+F",
    fallbackShortcut: "Ctrl+Alt+Shift+F",
    strictness: "normal",
    baseDirection: "auto",
    autostart: true,
    autostartMigrated: false,
    shortcutsMigrated: false,
    notifications: true,
    language: "en"
  };

  const FIELDS = [
    "shortcut",
    "fallbackShortcut",
    "strictness",
    "baseDirection",
    "autostart",
    "notifications",
    "language"
  ];

  const $ = (id) => document.getElementById(id);
  const els = {
    version: $("version"),
    fixKbd: $("fixKbd"),
    fixKbd2: $("fixKbd2"),
    fallbackKbd: $("fallbackKbd"),
    switchFixer: $("switchFixer"),
    fixNow: $("fixNow"),
    openFixer: $("openFixer"),
    hide: $("hide"),
    quit: $("quit"),
    warnings: $("warnings"),
    warningList: $("warningList"),
    dirty: $("dirty"),
    shortcutBtn: $("shortcutBtn"),
    fallbackBtn: $("fallbackBtn"),
    shortcutStatus: $("shortcutStatus"),
    fallbackStatus: $("fallbackStatus"),
    autostart: $("autostart"),
    notifications: $("notifications"),
    save: $("save"),
    reset: $("reset"),
    saveStatus: $("saveStatus")
  };

  let info = null;
  let draft = { ...DEFAULTS };
  let capturing = null;
  let statusTimer = 0;
  let saving = false;

  function sameSettings(a, b) {
    return FIELDS.every((field) => a[field] === b[field]);
  }

  function isDirty() {
    return Boolean(info) && !sameSettings(draft, info.settings);
  }

  function keyFromEvent(event) {
    const code = event.code || "";
    if (/^Key[A-Z]$/.test(code)) return code.slice(3);
    if (/^Digit[0-9]$/.test(code)) return code.slice(5);
    if (/^F([1-9]|1[0-9]|2[0-4])$/.test(code)) return code;
    if (/^Numpad[0-9]$/.test(code)) return code;
    const named = {
      NumpadAdd: "NumpadAdd",
      NumpadSubtract: "NumpadSubtract",
      NumpadMultiply: "NumpadMultiply",
      NumpadDivide: "NumpadDivide",
      NumpadDecimal: "NumpadDecimal",
      NumpadEnter: "NumpadEnter",
      Space: "Space",
      Enter: "Enter",
      Tab: "Tab",
      Backspace: "Backspace",
      Delete: "Delete",
      Insert: "Insert",
      Home: "Home",
      End: "End",
      PageUp: "PageUp",
      PageDown: "PageDown",
      ArrowUp: "Up",
      ArrowDown: "Down",
      ArrowLeft: "Left",
      ArrowRight: "Right",
      Minus: "Minus",
      Equal: "Equal",
      Comma: "Comma",
      Period: "Period",
      Slash: "Slash",
      Semicolon: "Semicolon",
      Quote: "Quote",
      Backquote: "Backquote"
    };
    return named[code] || null;
  }

  function showStatus(text, isError) {
    if (!text) {
      els.saveStatus.textContent = "";
      els.saveStatus.classList.remove("error");
      return;
    }
    els.saveStatus.textContent = text;
    els.saveStatus.classList.toggle("error", Boolean(isError));
    window.clearTimeout(statusTimer);
    statusTimer = window.setTimeout(() => {
      // While disconnected the error must stay visible: a toast that
      // silently disappears would leave a pristine-looking dead window.
      if (!info && isError) return;
      els.saveStatus.textContent = "";
      els.saveStatus.classList.remove("error");
    }, isError ? 9000 : 4000);
  }

  function renderShortcut(field, button, status) {
    const value = draft[field];
    const active = field === "shortcut" ? info?.shortcutBound : info?.fallbackBound;
    const saved = field === "shortcut" ? info?.settings?.shortcut : info?.settings?.fallbackShortcut;
    const changed = Boolean(info) && saved !== value;

    const labelTarget = button.querySelector("span") || button;
    labelTarget.textContent = capturing === field ? tr("capturePrompt") : value;
    button.classList.toggle("capturing", capturing === field);

    let text;
    let on = false;
    if (capturing === field) {
      text = tr("captureCancel");
    } else if (!info) {
      text = tr("inactive");
    } else if (changed) {
      text = tr("activeAfterSave");
    } else if (active) {
      text = tr("active");
      on = true;
    } else {
      text = tr("inactive");
    }

    const dot = status.querySelector(".dot");
    const label = status.querySelector("span:last-child");
    if (dot) dot.classList.toggle("off", !on);
    if (label) label.textContent = text;
  }

  function renderWarnings() {
    const list = info?.warnings || [];
    els.warnings.hidden = list.length === 0;

    const items = list.map((warning) => {
      const key = `warn.${warning.code}`;
      const label = tr(key);
      const prefix = label === key ? warning.code : label;
      const item = document.createElement("li");
      item.textContent = warning.detail ? `${prefix} ${warning.detail}` : prefix;
      return item;
    });
    els.warningList.replaceChildren(...items);
  }

  function render() {
    setLang(draft.language);
    applyStatic();

    els.version.textContent = info?.version ? `v${info.version}` : "v—";
    els.fixKbd.textContent = draft.shortcut;
    if (els.fixKbd2) els.fixKbd2.textContent = draft.shortcut;
    if (els.fallbackKbd) els.fallbackKbd.textContent = draft.fallbackShortcut;

    for (const button of document.querySelectorAll("[data-lang]")) {
      button.setAttribute("aria-pressed", String(button.dataset.lang === draft.language));
    }

    els.autostart.setAttribute("aria-checked", String(Boolean(draft.autostart)));
    els.notifications.setAttribute("aria-checked", String(Boolean(draft.notifications)));

    renderShortcut("shortcut", els.shortcutBtn, els.shortcutStatus);
    renderShortcut("fallbackShortcut", els.fallbackBtn, els.fallbackStatus);

    els.dirty.hidden = !isDirty();
    els.save.disabled = saving || !isDirty();

    renderWarnings();
  }

  function startCapture(field, button) {
    if (!info) {
      // Never fail silently: retry the connection and say why nothing
      // happened, instead of leaving a dead-looking button.
      showStatus(tr("connectFailed"), true);
      refresh().catch(() => {});
      return;
    }
    capturing = field;
    call("set_capture", { active: true }).catch(() => {});
    render();
    if (button) button.focus();
  }

  function handleCaptureKey(event, field) {
    if (event.key === "Escape") {
      stopCapture();
      return;
    }

    const key = keyFromEvent(event);
    if (!key) return;

    const isFunctionKey = /^F([1-9]|1[0-9]|2[0-4])$/.test(key);
    if (!event.ctrlKey && !event.altKey && !event.metaKey && !isFunctionKey) {
      showStatus(tr("modifierRequired"), true);
      return;
    }

    const parts = [];
    if (event.ctrlKey) parts.push("Ctrl");
    if (event.altKey) parts.push("Alt");
    if (event.shiftKey) parts.push("Shift");
    if (event.metaKey) parts.push("Win");
    parts.push(key);

    draft[field] = parts.join("+");
    capturing = null;
    call("set_capture", { active: false }).catch(() => {});
    render();
  }

  function stopCapture() {
    if (!capturing) return;
    capturing = null;
    call("set_capture", { active: false }).catch(() => {});
    render();
  }

  function bindHotkeyField(button, field) {
    button.addEventListener("click", () => {
      if (capturing === field) {
        stopCapture();
      } else {
        startCapture(field, button);
      }
    });

    button.addEventListener("keydown", (event) => {
      if (capturing !== field) return;
      event.preventDefault();
      event.stopPropagation();
      handleCaptureKey(event, field);
    });

    button.addEventListener("blur", () => {
      if (capturing === field) stopCapture();
    });
  }

  async function refresh() {
    if (!invoke) throw new Error("Tauri is unavailable.");
    const data = await invoke("get_state");
    info = data;
    draft = { ...data.settings };
    capturing = null;
    render();
  }

  async function save() {
    if (!draft || saving || !isDirty()) return;
    stopCapture();
    saving = true;
    showStatus(tr("saving"));
    render();

    try {
      const outcome = await invoke("save_settings", { next: draft });
      const warnings = outcome.warnings || [];
      await refresh();
      info.warnings = warnings;
      render();
      showStatus(warnings.length ? tr("savedWarning") : tr("saved"));
    } catch (error) {
      const detail = error && typeof error === "object" ? error.detail || error.code || "" : String(error);
      const prefix = error?.code === "shortcut-taken" ? tr("shortcutTaken") : tr("saveFailed");
      showStatus(`${prefix} ${detail}`.trim(), true);
    } finally {
      saving = false;
      render();
    }
  }

  function resetDraft() {
    stopCapture();
    draft = { ...DEFAULTS, language: draft.language };
    showStatus("");
    render();
  }

  function bindEvents() {
    bindHotkeyField(els.shortcutBtn, "shortcut");
    bindHotkeyField(els.fallbackBtn, "fallbackShortcut");

    for (const button of document.querySelectorAll("[data-lang]")) {
      button.addEventListener("click", () => {
        draft.language = button.dataset.lang;
        render();
      });
    }

    els.autostart.addEventListener("click", () => {
      draft.autostart = !draft.autostart;
      render();
    });

    els.notifications.addEventListener("click", () => {
      draft.notifications = !draft.notifications;
      render();
    });

    els.save.addEventListener("click", save);
    els.reset.addEventListener("click", resetDraft);

    els.hide.addEventListener("click", () => {
      stopCapture();
      call("hide_window", { label: "settings" }).catch(() => {});
    });

    els.quit.addEventListener("click", () => {
      call("quit_app").catch(() => {});
    });

    els.fixNow.addEventListener("click", () => {
      stopCapture();
      call("fix_now").catch(() => {});
    });

    els.openFixer.addEventListener("click", () => {
      stopCapture();
      call("open_fallback").catch(() => {});
    });

    els.switchFixer?.addEventListener("click", () => {
      stopCapture();
      call("open_fallback").catch(() => {});
    });

    const listen = tauri?.event?.listen;
    if (listen) {
      listen("settings-changed", (event) => {
        if (!event?.payload) return;
        if (!info?.version) {
          // A partial info object would render stale bound/version state;
          // do a full refresh instead of merging into an empty shell.
          refresh().catch(() => {});
          return;
        }
        const wasDirty = isDirty();
        info.settings = event.payload;
        if (!wasDirty) draft = { ...event.payload };
        render();
      }).catch(() => {});
    }

    document.addEventListener("keydown", (event) => {
      if (capturing) {
        // Keys pressed while focus is outside the button still belong to
        // the capture instead of being dropped on the floor.
        event.preventDefault();
        handleCaptureKey(event, capturing);
        return;
      }
      if (event.key === "Escape") {
        event.preventDefault();
        stopCapture();
        call("hide_window", { label: "settings" }).catch(() => {});
        return;
      }
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "s") {
        event.preventDefault();
        save();
      }
    });

    window.addEventListener("blur", stopCapture);
    window.addEventListener("focus", () => {
      // A window whose first get_state failed stays dead unless something
      // retries; refocusing it is the user's natural recovery gesture.
      if (!info && !capturing) {
        refresh().catch(() => {});
      }
    });
    window.addEventListener("beforeunload", () => {
      call("set_capture", { active: false }).catch(() => {});
    });
  }

  async function boot() {
    bindEvents();
    setLang(draft.language);
    applyStatic();
    render();

    // One-shot boot used to freeze the window forever if the first IPC
    // raced app startup. Retry with a pause until the backend answers.
    for (let attempt = 0; attempt < 12 && !info; attempt++) {
      try {
        await refresh();
      } catch (error) {
        showStatus(tr("connectFailed"), true);
        await new Promise((resolve) => window.setTimeout(resolve, 1500));
      }
    }
  }

  boot();
})();
