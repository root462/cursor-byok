//! Shows the installed Cnod version and checks for updates on request.
import { copy } from "./copy.js";
import { h, icon } from "./dom.js";
import { checkUpdate, openUpdate, version } from "./native.js";

export class About {
  #version = h("span", { class: "card-value" }, "—");
  #status = h("span", { class: "card-value", role: "status" });
  #check = h("button", { type: "button", class: "card-row settings-action", onclick: () => this.#find() }, h("span", {}, copy.update.check), this.#status, icon("right"));
  #download = h("button", { type: "button", class: "card-row", hidden: true, onclick: () => this.#open() }, h("span", {}, copy.update.download), h("span", { class: "card-value" }, icon("right")));
  #available = null;

  element = h("div", { class: "card" }, h("div", { class: "card-row" }, copy.version, this.#version), this.#check, this.#download);

  opened() {
    version().then((value) => { this.#version.textContent = value; }).catch(() => {});
  }

  async #find() {
    this.#check.disabled = true;
    this.#download.hidden = true;
    this.#available = null;
    this.#status.textContent = copy.update.checking;
    try {
      const result = await checkUpdate();
      if (result.status === "available") {
        this.#available = result.version;
        this.#status.textContent = copy.update.available(result.version);
        this.#download.hidden = false;
      } else {
        this.#status.textContent = copy.update[result.status];
      }
    } catch {
      this.#status.textContent = copy.update.checkFailed;
    } finally {
      this.#check.disabled = false;
    }
  }

  async #open() {
    const version = this.#available;
    if (!version) return;
    this.#download.disabled = true;
    try {
      await openUpdate(version);
      if (this.#available === version) this.#status.textContent = copy.update.available(version);
    } catch {
      if (this.#available === version) this.#status.textContent = copy.update.openFailed;
    } finally {
      this.#download.disabled = false;
    }
  }
}
