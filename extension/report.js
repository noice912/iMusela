// Says what is playing in this tab, when it changes. Reads only what the page
// already shows; sends it to the extension's background script and nowhere else.
(() => {
  'use strict';
  const site = globalThis.companionSite;
  if (!site) return;

  const MOST_NAME = 300;
  const JUMP_MS = 2000;

  let sent = ''; // The last report, without its position.
  let sentPosition = null;
  let sentAt = 0;
  let sentPlaying = false;
  let first = 0;
  let second = 0;

  const name = (value) => (typeof value === 'string' ? value.trim().slice(0, MOST_NAME) : '');
  const whole = (value) => (Number.isFinite(value) && value >= 0 ? Math.round(value) : null);

  // The page's own player, when it is part of the page.
  function player() {
    const all = Array.from(document.querySelectorAll('video, audio'));
    return all.find((one) => !one.paused && !one.ended) || all.find((one) => one.currentSrc) || null;
  }

  function look() {
    // The site first: it may name the song to the browser as it reads it.
    const own = site.read() || {};
    const session = navigator.mediaSession;
    const told = (session && session.metadata) || {};
    const title = name(told.title) || name(own.title);
    if (!title) return null;
    const media = player();
    let duration = whole(own.duration_ms);
    let position = whole(own.position_ms);
    let playing = typeof own.playing === 'boolean' ? own.playing : null;
    if (media) {
      if (duration === null) duration = whole(media.duration * 1000);
      if (position === null) position = whole(media.currentTime * 1000);
      if (playing === null) playing = !media.paused && !media.ended;
    }
    if (playing === null) playing = !!session && session.playbackState === 'playing';
    return {
      type: 'now',
      site: site.key,
      title,
      artist: name(told.artist) || name(own.artist),
      album: name(told.album) || name(own.album),
      duration_ms: duration,
      position_ms: position,
      playing,
    };
  }

  function tell(message) {
    try {
      chrome.runtime.sendMessage(message).catch(() => {});
    } catch {
      // The extension was reloaded; this page's script is an orphan now.
    }
  }

  // Sends a report only when the song, the playing or the place in it changed.
  function check() {
    const now = look();
    if (!now) {
      if (sent) {
        sent = '';
        tell({ type: 'gone' });
      }
      return;
    }
    const { position_ms: position, ...rest } = now;
    const same = JSON.stringify(rest);
    let jumped = (position === null) !== (sentPosition === null);
    if (position !== null && sentPosition !== null) {
      const expected = sentPosition + (sentPlaying ? Date.now() - sentAt : 0);
      jumped = Math.abs(position - expected) > JUMP_MS;
    }
    if (same === sent && !jumped) return;
    sent = same;
    sentPosition = position;
    sentAt = Date.now();
    sentPlaying = now.playing;
    tell(now);
  }

  // Something happened: look shortly, and once more when the page has settled.
  function nudge() {
    clearTimeout(first);
    clearTimeout(second);
    first = setTimeout(check, 300);
    second = setTimeout(check, 1500);
  }

  // A player's events do not bubble, but they can be caught on their way down.
  for (const event of ['play', 'playing', 'pause', 'seeked', 'ended', 'emptied', 'durationchange', 'loadedmetadata']) {
    document.addEventListener(event, nudge, true);
  }
  const heading = document.querySelector('title');
  if (heading) new MutationObserver(nudge).observe(heading, { childList: true, characterData: true, subtree: true });
  if (typeof site.watch === 'function') site.watch(nudge);

  // Presses one of the player's buttons for the app: the site's own where the
  // site's file knows it, else the page's player directly.
  function press(name, position) {
    const playing = (look() || {}).playing === true;
    const wanted = name === 'toggle' ? (playing ? 'pause' : 'play') : name;
    if ((wanted === 'play' && playing) || (wanted === 'pause' && !playing)) return;
    const selector = (site.buttons || {})[wanted];
    const button = selector ? document.querySelector(selector) : null;
    if (button) {
      button.click();
      return;
    }
    const media = player();
    if (!media) return;
    if (wanted === 'play') media.play().catch(() => {});
    else if (wanted === 'pause') media.pause();
    else if (wanted === 'seek' && Number.isFinite(position) && position >= 0) media.currentTime = position / 1000;
  }

  chrome.runtime.onMessage.addListener((message, sender) => {
    if (sender.id !== chrome.runtime.id) return;
    if (message && message.type === 'ask') {
      sent = '';
      check();
    } else if (message && message.type === 'play-first' && typeof site.playFirst === 'function') {
      // The app asked for a song: this page is its search, so its first song is it.
      site.playFirst();
    } else if (message && message.type === 'press') {
      press(message.name, message.position_ms);
    }
  });
  addEventListener('pagehide', () => {
    if (sent) tell({ type: 'gone' });
    sent = '';
  });
  nudge();
})();
