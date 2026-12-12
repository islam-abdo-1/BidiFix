/* Manual fixer window logic. */
(() => {
  const i18n = window.BidiFixI18n || {
    setLang() {},
    tr: (key) => key,
    applyStatic() {},
    kindLabel: (kind) => kind
  };
  const { setLang, tr, applyStatic, kindLabel } = i18n;
  const tauri = window.__TAURI__;
  const invoke = tauri?.core?.invoke;
  const listen = tauri?.event?.listen;

  const $ = (id) => document.getElementById(id);
  const els = {
    input: $("input"),
    output: $("output"),
    count: $("count"),
    changes: $("changes"),
    reportLabel: $("reportLabel"),
    fix: $("fix"),
    fixLabel: $("fixLabel"),
    paste: $("paste"),
    clear: $("clear"),
    copy: $("copy"),
    status: $("fixerStatus"),
    mode: $("fixerMode"),
    strictNote: $("strictNote"),
    hide: $("hide"),
    openSettingsTop: $("openSettingsTop")
  };

  let info = null;
  let busy = false;

  function call(command, args) {
    return invoke ? invoke(command, args) : Promise.reject(new Error("Tauri is unavailable."));
  }

  function setStatus(text, isError) {
    els.status.textContent = text || "";
    els.status.classList.toggle("error", Boolean(isError));
  }

  function updateCount() {
    els.count.textContent = String(Array.from(els.input.value).length);
  }

  function renderNote() {
    els.strictNote.textContent = tr("localNote");
  }

  // Older builds opened this window in mixed-direction-only mode from the
  // second shortcut (keyboard layout untouched). Captures now run the full
  // fix, but if a "bidi" pending mode ever arrives, say so out loud instead
  // of letting the user discover it by pressing Fix and seeing nothing.
  function renderMode() {
    if (!els.mode) return;
    if (currentMode === "bidi") {
      els.mode.textContent = tr("modeBidi");
      els.mode.hidden = false;
    } else {
      els.mode.textContent = "";
      els.mode.hidden = true;
    }
  }

  function applyLanguage() {
    const language = info?.settings?.language || "en";
    setLang(language);
    applyStatic();
    renderNote();
    renderMode();
    for (const button of document.querySelectorAll("[data-lang]")) {
      button.setAttribute("aria-pressed", String(button.dataset.lang === language));
    }
  }

  async function setLanguage(language) {
    try {
      const state = await call("get_state");
      const next = { ...state.settings, language };
      await call("save_settings", { next });
      info = await call("get_state");
      applyLanguage();
    } catch {
      // The settings window can still change the language.
    }
  }

  function renderChanges(changes) {
    els.changes.replaceChildren(
      ...changes.map((change) => {
        const chip = document.createElement("span");
        chip.className = "chip-change";
        const label = kindLabel(change.kind);
        chip.textContent = change.count > 1 ? `${label} · ${change.count}` : label;
        return chip;
      })
    );
    els.reportLabel.hidden = changes.length === 0;
  }

  function resetOutput() {
    els.output.value = "";
    renderChanges([]);
    els.copy.disabled = true;
  }

  let currentMode = "full";

  async function pullPending() {
    try {
      const pending = await call("take_fallback_text");
      if (!pending) return;
      // Apply the mode even when there is no text: an empty pending item
      // (manual tray open) must not leave a stale mode from an earlier
      // capture attached to this long-lived hidden window.
      currentMode = pending.mode || "full";
      renderMode();
      // An empty pending item means "open the window", not "clear the
      // user's manual text", so only replace the input when there is text.
      if (typeof pending.text === "string" && pending.text.length > 0) {
        els.input.value = pending.text;
        updateCount();
        resetOutput();
        setStatus("");
        els.input.focus();
        els.input.setSelectionRange(pending.text.length, pending.text.length);
        await runFix();
      }
    } catch {
      // The window still works with manual paste.
    }
  }

  async function runFix() {
    if (busy) return;
    const text = els.input.value;
    if (!text.trim()) {
      setStatus(tr("emptyInput"), true);
      return;
    }

    busy = true;
    els.fix.disabled = true;
    els.fixLabel.textContent = tr("fixing");
    setStatus("");

    try {
      const data = await call("fix_text_input", { text, mode: currentMode });
      els.output.value = data.text;
      renderChanges(data.report?.changes || []);
      els.copy.disabled = false;
      setStatus(data.changed ? tr("changed") : tr("noChanges"));
    } catch (error) {
      resetOutput();
      if (error?.code === "tooLong") {
        setStatus(tr("tooLong"), true);
      } else {
        setStatus(error?.detail || String(error), true);
      }
    } finally {
      busy = false;
      els.fix.disabled = false;
      els.fixLabel.textContent = tr("fix");
    }
  }

  async function copyResult() {
    const text = els.output.value;
    if (!text) return;
    try {
      await call("copy_text", { text });
      setStatus(tr("copied"));
    } catch {
      setStatus(tr("copyFailed"), true);
    }
  }

  async function pasteFromClipboard() {
    try {
      const text = await call("read_clipboard_text");
      if (typeof text === "string" && text.length > 0) {
        currentMode = "full";
        renderMode();
        els.input.value = text;
        updateCount();
        resetOutput();
        setStatus("");
      }
    } catch {
      setStatus(tr("emptyInput"), true);
    }
  }

  function clearAll() {
    currentMode = "full";
    renderMode();
    els.input.value = "";
    updateCount();
    resetOutput();
    setStatus("");
    els.input.focus();
  }

  function bind() {
    els.fix.addEventListener("click", runFix);
    els.copy.addEventListener("click", copyResult);
    els.paste.addEventListener("click", pasteFromClipboard);
    els.clear.addEventListener("click", clearAll);

    els.input.addEventListener("input", () => {
      updateCount();
      // Typing or pasting by hand always means the full fix; never let a
      // capture mode stick to text the user is now editing manually.
      if (currentMode !== "full") {
        currentMode = "full";
        renderMode();
      }
    });

    els.input.addEventListener("keydown", (event) => {
      if (event.key === "Enter" && (event.ctrlKey || event.metaKey)) {
        event.preventDefault();
        runFix();
      }
    });

    els.hide.addEventListener("click", () => {
      call("hide_window", { label: "fixer" }).catch(() => {});
    });

    els.openSettingsTop?.addEventListener("click", () => {
      call("open_settings").catch(() => {});
    });

    for (const button of document.querySelectorAll("[data-lang]")) {
      button.addEventListener("click", () => setLanguage(button.dataset.lang));
    }

    document.addEventListener("keydown", (event) => {
      if (event.key === "Escape") {
        event.preventDefault();
        call("hide_window", { label: "fixer" }).catch(() => {});
      }
    });

    // The one-shot event can be missed if it fires before this listener is
    // registered; pulling on focus makes pending text impossible to lose.
    window.addEventListener("focus", () => {
      pullPending();
    });

    if (listen) {
      listen("fallback-open", pullPending).catch(() => {});
      listen("settings-changed", (event) => {
        if (event?.payload) {
          info = info || {};
          info.settings = event.payload;
          applyLanguage();
        }
      }).catch(() => {});
    }
  }

  async function boot() {
    bind();
    applyLanguage();

    try {
      info = await call("get_state");
      applyLanguage();
    } catch {
      setStatus(tr("connectFailed"), true);
    }

    await pullPending();
  }

  boot();
})();
