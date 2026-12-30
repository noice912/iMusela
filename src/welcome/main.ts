import { welcomeClose, welcomeExtension, welcomeStartup, welcomeState } from "../lib/events";
import { onMac } from "../lib/system";

const startup = document.getElementById("startup") as HTMLInputElement;
const extension = document.getElementById("extension")!;
const showExtension = document.getElementById("show-extension") as HTMLButtonElement;

if (onMac) {
  // Should the screen be too low for all of it, it scrolls.
  document.querySelector("main")!.style.overflowY = "auto";
  document.getElementById("where")!.textContent = "at the top of the screen, in the menu bar";
  document.getElementById("startup-label")!.textContent = "Open when I sign in";
  document.getElementById("which-menu")!.textContent = "the settings";
}

void welcomeState().then((state) => {
  startup.checked = state.start_with_windows;
  extension.hidden = !state.has_extension;
});

startup.addEventListener("change", () => {
  void welcomeStartup(startup.checked).then((on) => {
    startup.checked = on;
  });
});

showExtension.addEventListener("click", () => {
  void welcomeExtension().then((opened) => {
    if (!opened) showExtension.textContent = "The folder could not be opened";
  });
});

document.getElementById("done")!.addEventListener("click", () => void welcomeClose());
