//! Settings: appearance, the connected computer, and app information.
import { copy } from "./copy.js";
import { h, icon, redraw } from "./dom.js";
import { native, route } from "./native.js";
import { About } from "./about.js";
import { segments } from "./segments.js";

export class Settings {
  #look;
  #computer = h("div", { class: "card" });
  #leaveButton = h("button", { type: "button", class: "card-row settings-leave danger", onclick: () => this.#leave() }, icon("cross"), h("span", {}, copy.leave));
  #about = native ? new About() : null;
  #actions;

  /** `actions`: onTheme(theme), onComputer(id), onPair(), onLeave(). */
  constructor(root, actions) {
    this.#actions = actions;
    this.#look = segments(copy.appearance, ["auto", "light", "dark"].map((theme, index) => [theme, copy.themeOption[theme], ["monitor", "sun", "moon"][index]]), actions.onTheme);
    const group = (title, ...content) => h("section", { class: "settings-group" }, h("h2", {}, title), ...content);
    root.replaceChildren(group(copy.appearance, this.#look), group(copy.computer, this.#computer), ...(this.#about ? [group(copy.about, this.#about.element)] : []));
  }

  async draw(state, computers) {
    this.#look.show(state.theme);
    this.#drawComputer(state, computers, native && state.online ? await route() : null);
  }

  opened() {
    this.#leaveButton.removeAttribute("data-confirming");
    this.#leaveButton.lastElementChild.textContent = copy.leave;
    this.#about?.opened();
  }

  #drawComputer({ online, overview }, { list, current }, way) {
    const reachable = online && Boolean(overview?.reachable);
    redraw(this.#computer, JSON.stringify([online, reachable, way, list.map(({ id, name }) => [id, name]), current?.id]), () => [
      ...(native ? list.map(({ id, name }) => h("button", { type: "button", class: "card-row settings-device", "aria-current": id === current?.id ? "true" : undefined, onclick: () => this.#actions.onComputer(id) }, icon("monitor"), h("span", {}, name ?? copy.computer), id === current?.id ? icon("check") : null)) : []),
      h("dl", { class: "card-row settings-status" },
        status(copy.connection, online ? copy.connected : copy.notConnected, online ? "online" : "offline"),
        way ? status(copy.route, copy.routes[way]) : null,
        status("Grok Build", reachable ? copy.connected : copy.notConnected, reachable ? "online" : "offline"),
      ),
      native ? h("button", { type: "button", class: "card-row settings-action", onclick: this.#actions.onPair }, icon("plus"), h("span", {}, copy.addComputer), icon("right")) : null,
      this.#leaveButton,
    ]);
  }

  /** Asked twice: pairing again needs the computer. */
  #leave() {
    if (this.#leaveButton.dataset.confirming === "true") return this.#actions.onLeave();
    this.#leaveButton.dataset.confirming = "true";
    this.#leaveButton.lastElementChild.textContent = copy.leaveSure;
  }
}

const status = (name, value, state) => h("div", {}, h("dt", {}, name), h("dd", {}, state ? h("span", { class: "state", "data-state": state, "aria-hidden": "true" }) : null, value));
