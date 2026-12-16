import "./app.css";
import { api } from "./lib/api";
import { chooseLanguage } from "./lib/strings";

// The language first: menus and commands take their texts when their modules are loaded.
void (async () => {
  const config = await api.config().catch(() => null);
  await api.languageSet(chooseLanguage(config?.language ?? null)).catch(() => {});
  const [{ mount }, { default: App }] = await Promise.all([import("svelte"), import("./App.svelte")]);
  mount(App, { target: document.getElementById("app")! });
})();
