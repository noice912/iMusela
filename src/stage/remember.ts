// What the big screen keeps between openings, in the page's own storage:
// whether the clock beside the lyrics was hidden. (Whether the lyrics are
// shown is not kept: they come by themselves with a song that has them.)

export const CLOCK_HIDDEN_KEY = "stage.clockHidden";

/** Whether `key` was last kept on. Off when it never was. */
export function recall(storage: Pick<Storage, "getItem">, key: string): boolean {
  return storage.getItem(key) === "1";
}

/** Keeps `key` on or off for the next time. */
export function keep(storage: Pick<Storage, "setItem">, key: string, on: boolean): void {
  storage.setItem(key, on ? "1" : "0");
}
