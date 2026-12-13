import "./styles.css";
import { initMainView } from "./clip";
import { initSettingsView } from "./settings";

const view = new URLSearchParams(window.location.search).get("view");

if (view === "settings") {
  initSettingsView();
} else {
  initMainView();
}
