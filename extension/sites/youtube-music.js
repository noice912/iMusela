// YouTube Music. Its player is a <video> in the page and it names the song to
// the browser itself, so this only fills in from the bar at the bottom when
// the page has not said anything yet.
'use strict';
globalThis.companionSite = {
  key: 'youtube-music',
  // Playing, pausing and seeking are asked of the page's <video> itself.
  buttons: { next: 'ytmusic-player-bar .next-button', previous: 'ytmusic-player-bar .previous-button' },
  read() {
    const bar = document.querySelector('ytmusic-player-bar');
    if (!bar) return null;
    const title = bar.querySelector('.content-info-wrapper .title');
    // Under a song's title: "Artist • Album • Year". Under a music video's:
    // "Artist • 627M views • 12M likes", which has no album in it.
    const byline = bar.querySelector('.content-info-wrapper .byline');
    const parts = byline && byline.textContent ? byline.textContent.split('•').map((part) => part.trim()) : [];
    const isSong = parts.length >= 3 && /^\d{4}$/.test(parts[2]);
    return {
      title: title ? title.textContent : '',
      artist: parts[0] || '',
      album: isSong ? parts[1] : '',
    };
  },
};
