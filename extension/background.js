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
  soundcloud: { tabs: ['https://soundcloud.com/*'], search: 'https://soundcloud.com/search?q=' },
  'amazon-music': { tabs: AMAZON, search: 'https://music.amazon.com/search/' },
};
const EVERY_TAB = Object.values(SITES).flatMap((site) => site.tabs);
const RETRY_MS = 5000;
const MOST_URL = 700;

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
  }
}

// Opens a search on one of the three sites, in that site's tab when there is one.
async function open({ site, url }) {
  const known = SITES[site];
  if (!known || typeof url !== 'string' || url.length > MOST_URL || !url.startsWith(known.search)) return;
  const rest = url.slice(new URL(known.search).origin.length);
  const tabs = await chrome.tabs.query({ url: known.tabs });
  const tab = tabs.find((one) => one.id === current) || tabs.find((one) => one.audible) || tabs[0];
  if (!tab) {
    await chrome.tabs.create({ url });
    return;
  }
  // The tab keeps its own country's address (music.amazon.co.uk and the like).
  await chrome.tabs.update(tab.id, { url: new URL(tab.url).origin + rest, active: true });
  await chrome.windows.update(tab.windowId, { focused: true });
}
