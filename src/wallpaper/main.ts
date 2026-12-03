import { onWallpaperState, wallpaperState, type WallpaperState } from "../lib/events";

const wallpaper = document.getElementById("wallpaper")!;
const picture = document.getElementById("picture")!;
let cover: string | null = null;

function show(state: WallpaperState): void {
  if (state.cover !== cover) {
    cover = state.cover;
    // The picture is made by the app from the cover: a data: address only.
    picture.style.backgroundImage = cover && cover.startsWith("data:image/") ? `url("${cover}")` : "";
  }
  wallpaper.classList.toggle("test", state.test);
  wallpaper.classList.toggle("shown", state.test || (state.playing && cover !== null));
  // Still while paused (it is faded out then anyway) and in calm mode: a
  // still picture costs nothing to keep on screen.
  wallpaper.classList.toggle("moving", state.playing && !state.calm && !state.test);
}

void onWallpaperState(show);
void wallpaperState().then(show);
