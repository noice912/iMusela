import { welcomeClose, welcomeExtension, welcomeStartup, welcomeState } from "../lib/events";

const startup = document.getElementById("startup") as HTMLInputElement;
const extension = document.getElementById("extension")!;
const showExtension = document.getElementById("show-extension") as HTMLButtonElement;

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
