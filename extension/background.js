// Keeps one line open to the desktop app and passes on what the music tabs say.
// Nothing here talks to the internet.
'use strict';

const HOST = 'dev.appname.companion';
const AMAZON = [
  'https://music.amazon.com/*',
  'https://music.amazon.co.uk/*',
  'https://music.amazon.de/*',
  'https://music.amazon.fr/*',
  'https://music.amazon.it/*',
  'https://music.amazon.es/*',
  'https://music.amazon.ca/*',
  'https://music.amazon.co.jp/*',
  'https://music.amazon.in/*',
  'https://music.amazon.com.au/*',
  'https://music.amazon.com.mx/*',
  'https://music.amazon.com.br/*',
];
const SITES = {
  'youtube-music': { tabs: ['https://music.youtube.com/*'], search: 'https://music.youtube.com/search?q=' },
  soundcloud: {
    tabs: ['https://soundcloud.com/*'],
    search: 'https://soundcloud.com/search?q=',
    tracks: 'https://soundcloud.com/search/sounds?q=',
  },
  // Each country's Amazon keeps its own address when a search opens there.
  'amazon-music': { tabs: AMAZON, search: 'https://music.amazon.com/search/', ownCountry: true },
  // Songs play on each artist's own address; the search is on bandcamp.com.
  bandcamp: { tabs: ['https://*.bandcamp.com/*'], search: 'https://bandcamp.com/search?q=' },
};
const EVERY_TAB = Object.values(SITES).flatMap((site) => site.tabs);
const RETRY_MS = 5000;
const MOST_URL = 700;
// A song's own page on YouTube Music, by its video's id: going there plays it.
const WATCH = /^https:\/\/music\.youtube\.com\/watch\?v=[A-Za-z0-9_-]{11}$/;
// How long a page may take to load before it is asked to play its first song.
const LOAD_MS = 15000;

let port = null;
let triedAt = 0;
// Why the line to the app last closed; kept for whoever looks into a fault.
let problem = '';
// The tab whose song the app has, and what each music tab last said.
let current = null;
const said = new Map();

function connect() {
  if (port) return port;
  const now = Date.now();
  if (now - triedAt < RETRY_MS) return null;
  triedAt = now;
  try {
    port = chrome.runtime.connectNative(HOST);
  } catch {
    port = null;
    return null;
  }
  port.onMessage.addListener(fromApp);
  port.onDisconnect.addListener(() => {
    // The app is not installed, or it went away.
    problem = (chrome.runtime.lastError && chrome.runtime.lastError.message) || 'closed';
    port = null;
  });
  return port;
}

function send(message) {
  const line = connect();
  if (!line) return;
  try {
    line.postMessage(message);
  } catch {
    port = null;
  }
}

// Only the fields the app expects go on, whatever the page's script sent.
function clean(report) {
  return {
    type: 'now',
    site: String(report.site),
    title: String(report.title || ''),
    artist: String(report.artist || ''),
    album: String(report.album || ''),
    duration_ms: Number.isFinite(report.duration_ms) ? report.duration_ms : null,
    position_ms: Number.isFinite(report.position_ms) ? report.position_ms : null,
    playing: report.playing === true,
  };
}

function ask(tabId) {
  chrome.tabs.sendMessage(tabId, { type: 'ask' }).catch(() => said.delete(tabId));
}

function drop(tabId) {
  said.delete(tabId);
  if (current !== tabId) return;
  current = null;
  send({ type: 'gone' });
  const next = said.keys().next();
  if (!next.done) ask(next.value);
}

chrome.runtime.onMessage.addListener((message, sender) => {
  if (sender.id !== chrome.runtime.id || !sender.tab || !message) return;
  const tabId = sender.tab.id;
  if (message.type === 'now' && SITES[message.site]) {
    said.set(tabId, message);
    if (message.playing === true || current === null || current === tabId) {
      current = tabId;
      send(clean(message));
    }
  } else if (message.type === 'gone') {
    drop(tabId);
  }
});

chrome.tabs.onRemoved.addListener(drop);

function fromApp(message) {
  if (!message) return;
  if (message.type === 'ask') {
    // The app has just started: every music tab says afresh where it is.
    chrome.tabs.query({ url: EVERY_TAB }).then((tabs) => tabs.forEach((tab) => ask(tab.id)));
  } else if (message.type === 'open') {
    open(message).catch(() => {});
  } else if (message.type === 'play') {
    play(message).catch(() => {});
  } else if (message.type === 'press' && current !== null) {
    // A button of the app's player, for the tab whose song it shows. Only a
    // Mac asks this: Windows presses the browser's own media buttons.
    const { name, position_ms } = message;
    chrome.tabs.sendMessage(current, { type: 'press', name, position_ms }).catch(() => {});
  }
}

// Opens a search on one of the sites, in that site's tab when there is
// one; with `first`, the page is then asked to play the first song it found.
async function open({ site, url, first }) {
  const known = SITES[site];
  if (!known || typeof url !== 'string' || url.length > MOST_URL) return;
  if (!url.startsWith(known.search) && !(known.tracks && url.startsWith(known.tracks))) return;
  const tabId = await go(known, url);
  if (first === true && tabId !== null) {
    await loaded(tabId);
    chrome.tabs.sendMessage(tabId, { type: 'play-first' }).catch(() => {});
  }
}

// Sends the YouTube Music tab to a song's own page, which plays it.
async function play({ site, url }) {
  if (site !== 'youtube-music' || typeof url !== 'string' || !WATCH.test(url)) return;
  await go(SITES[site], url);
}

// Takes the site's tab (the one playing, else any) to `url`, or opens a tab
// there. Gives the tab's id.
async function go(known, url) {
  const tabs = await chrome.tabs.query({ url: known.tabs });
  const tab = tabs.find((one) => one.id === current) || tabs.find((one) => one.audible) || tabs[0];
  if (!tab) {
    const made = await chrome.tabs.create({ url });
    return made.id ?? null;
  }
  // The tab keeps its own country's address (music.amazon.co.uk and the like).
  const there = known.ownCountry ? new URL(tab.url).origin + url.slice(new URL(url).origin.length) : url;
  await chrome.tabs.update(tab.id, { url: there, active: true });
  await chrome.windows.update(tab.windowId, { focused: true });
  return tab.id;
}

// Resolves once the tab has finished loading, or after a while regardless.
function loaded(tabId) {
  return new Promise((resolve) => {
    const done = () => {
      clearTimeout(timer);
      chrome.tabs.onUpdated.removeListener(seen);
      resolve();
    };
    const seen = (id, change) => {
      if (id === tabId && change.status === 'complete') done();
    };
    const timer = setTimeout(done, LOAD_MS);
    chrome.tabs.onUpdated.addListener(seen);
  });
}
