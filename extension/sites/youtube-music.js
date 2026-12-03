// YouTube Music. Its player is a <video> in the page and it names the song to
// the browser itself, so this only fills in from the bar at the bottom when
// the page has not said anything yet.
'use strict';
globalThis.companionSite = {
  key: 'youtube-music',
  read() {
    const bar = document.querySelector('ytmusic-player-bar');
    if (!bar) return null;
    const title = bar.querySelector('.content-info-wrapper .title');
    // The line under the title reads "Artist • Album • Year".
    const byline = bar.querySelector('.content-info-wrapper .byline');
    const parts = byline && byline.textContent ? byline.textContent.split('•').map((part) => part.trim()) : [];
    return {
      title: title ? title.textContent : '',
      artist: parts[0] || '',
      album: parts.length > 2 ? parts[1] : '',
    };
  },
};
