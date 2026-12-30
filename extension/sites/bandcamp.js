// Bandcamp: an album's or a song's own page, on the artist's address
// (artist.bandcamp.com), and the bar of bandcamp.com's own pages (below). Its player is an <audio> in the page, read as any
// other, but the page does not name the song to the browser: Windows would
// see only the page's title, the album's. So the song is read from the
// player above the list of songs, and named to the browser here, with the
// cover, unless the page has named it itself.
'use strict';
(() => {
  // What the page says about the album or song it is, as the page wrote it.
  const about = () => {
    const holder = document.querySelector('script[data-tralbum]');
    try {
      return holder ? JSON.parse(holder.getAttribute('data-tralbum')) : null;
    } catch {
      return null;
    }
  };

  const text = (selector) => {
    const found = document.querySelector(selector);
    return found ? found.textContent.trim() : '';
  };

  let named = '';
  const tell = (song) => {
    const session = navigator.mediaSession;
    if (!session || typeof MediaMetadata !== 'function') return;
    const told = session.metadata;
    if (told && told.title && told.title !== named) return; // The page's own.
    if (told && told.title === song.title && told.artist === song.artist) return;
    const cover = document.querySelector('#tralbumArt img');
    named = song.title;
    session.metadata = new MediaMetadata({
      title: song.title,
      artist: song.artist,
      album: song.album,
      artwork: cover && cover.src ? [{ src: cover.src }] : [],
    });
  };

  const said = (song) => {
    tell(song);
    return song;
  };

  // bandcamp.com's own pages (Discover) play from a bar at the bottom. They
  // name the song to the browser themselves, but their player is not part
  // of the page: where the song is and whether it plays are read from the bar.
  const BAR = '.player-bar';
  const JUMP_S = 2;

  const fromBar = () => {
    const bar = document.querySelector(BAR);
    const title = bar ? bar.querySelector('.title-text strong') : null;
    if (!title || !title.textContent.trim()) return null;
    const by = bar.querySelector('.artist-name');
    const place = Number(bar.querySelector('.track-progress')?.getAttribute('modelvalue') ?? NaN);
    const length = Number(bar.querySelector('.track-progress input[type="range"]')?.max);
    const button = bar.querySelector('.play-pause-button');
    return {
      title: title.textContent.trim(),
      artist: by ? by.textContent.trim().replace(/^by\s+/, '') : '',
      album: '',
      duration_ms: Number.isFinite(length) && length > 0 ? length * 1000 : null,
      position_ms: Number.isFinite(place) && place >= 0 ? place * 1000 : null,
      playing: button ? button.getAttribute('aria-label') === 'Pause' : undefined,
    };
  };

  globalThis.companionSite = {
    key: 'bandcamp',
    // An artist's page has these; bandcamp.com's bar only its play button.
    buttons: {
      play: '.inline_player .playbutton, .player-bar .play-pause-button',
      pause: '.inline_player .playbutton, .player-bar .play-pause-button',
      next: '.inline_player .nextbutton',
      previous: '.inline_player .prevbutton',
    },
    read() {
      let title = text('.inline_player .title');
      if (!title) return fromBar();
      const page = about() || {};
      const songs = (Array.isArray(page.trackinfo) ? page.trackinfo : []).filter(
        (one) => one && typeof one.title === 'string',
      );
      const song = songs.find((one) => one.title.trim() === title);
      // An album's page is titled with the album; a song's says which it is from.
      const album = page.item_type === 'album' ? text('#name-section .trackTitle') : text('#name-section .fromAlbum');
      // Some compilations name each song's own artist.
      if (song && typeof song.artist === 'string' && song.artist) {
        return said({ title, artist: song.artist, album });
      }
      // Most put it in the songs' titles ("Calibre - Two Drop") and give the
      // label as the artist: when every song on the album is named so, the
      // name is split.
      let artist = typeof page.artist === 'string' ? page.artist : '';
      const parts = title.split(' - ');
      if (songs.length > 1 && songs.every((one) => one.title.includes(' - ')) && parts.length === 2) {
        [artist, title] = parts.map((part) => part.trim());
      }
      return said({ title, artist, album });
    },
    // The bar changes without the page's title or an <audio> in it saying so.
    watch(nudge) {
      let lastPlace = null;
      let lastAt = 0;
      // The clock beside the line and the moving bars by the title change as
      // the song plays: they are the song moving on, not news.
      const ticking = (change) => {
        const element = change.target.nodeType === Node.ELEMENT_NODE ? change.target : change.target.parentElement;
        return change.attributeName === 'modelvalue' || !!(element && element.closest('.time, .animated-equalizer'));
      };
      const seen = (changes) => {
        // The song moving on by itself is not news; a jump along it is.
        if (changes.every(ticking)) {
          const line = document.querySelector(`${BAR} .track-progress`);
          const place = Number((line && line.getAttribute('modelvalue')) ?? NaN);
          const now = performance.now();
          const expected = lastPlace === null ? place : lastPlace + (now - lastAt) / 1000;
          lastPlace = place;
          lastAt = now;
          if (!(Math.abs(place - expected) > JUMP_S)) return;
        }
        nudge();
      };
      const attach = (bar) =>
        new MutationObserver(seen).observe(bar, {
          subtree: true,
          childList: true,
          characterData: true,
          attributes: true,
          attributeFilter: ['aria-label', 'modelvalue', 'href'],
        });
      const bar = document.querySelector(BAR);
      if (bar) {
        attach(bar);
        return;
      }
      // An artist's pages play from their own player, read through <audio>.
      if (location.hostname !== 'bandcamp.com') return;
      // bandcamp.com's pages show the bar with the first song: wait for it.
      const waiting = new MutationObserver(() => {
        const late = document.querySelector(BAR);
        if (!late) return;
        waiting.disconnect();
        attach(late);
        nudge();
      });
      waiting.observe(document.documentElement, { childList: true, subtree: true });
    },
  };
})();
