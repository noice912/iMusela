// Amazon Music. It names the song to the browser itself, and its player is
// read as any <audio> in the page is. Nothing site-specific is read here yet:
// the web player only plays for a signed-in account, so this file has not
// been tried against the real page.
'use strict';
globalThis.companionSite = {
  key: 'amazon-music',
  read() {
    return null;
  },
};
