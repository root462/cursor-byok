//! Gives controls and conversation events a short vibration on supported devices.
/** Milliseconds on and off, for browsers; the app has the phone's own effects. */
const VIBRATIONS = { tap: 8, toggle: 10, hold: 24, send: 14, confirm: [10, 40, 16], warn: [22, 60, 22], done: [12, 70, 20] };

/** `kind`: tap, toggle, hold, send, confirm, warn or done. */
export function feel(kind) {
  if (globalThis.Feel) globalThis.Feel.play(kind);
  else globalThis.navigator?.vibrate?.(VIBRATIONS[kind]);
}

/** The first that matches says how a touch on an element feels. */
const TOUCHES = [
  [".composer button[type=submit]", "send"],
  [".go", "confirm"],
  [".quiet, .danger", "warn"],
  [".segments button, .tune button, #tabs button, .folder-toggle, .option, .thread-pin, summary", "toggle"],
  ["button", "tap"],
];

/** Every control answers, wherever it is on the page. */
export function feelTouches(root) {
  root.addEventListener("click", ({ target }) => {
    const control = target.closest?.("button, summary");
    if (control && !control.disabled) feel(TOUCHES.find(([selector]) => control.matches(selector))[1]);
  });
}
