// SoundCloud. Its player is not part of the page, so the song's place is read
// from the bar at the bottom, which the page itself moves once a second.
'use strict';
(() => {
  const BAR = '.playControls';
  const LINE = '.playbackTimeline__progressWrapper';
  const JUMP_S = 2;

  const seconds = (line, attribute) => {
    const value = line ? Number(line.getAttribute(attribute)) : NaN;
    return Number.isFinite(value) ? value * 1000 : null;
  };

  // The play button of the first song in a search that can be played.
  const FIRST = '.searchList__item .sc-button-play:not(.sc-button-disabled)';
  const WAIT_MS = 10000;

  globalThis.companionSite = {
    key: 'soundcloud',
    buttons: {
      play: '.playControls__play',
      pause: '.playControls__play',
      next: '.playControls__next',
      previous: '.playControls__prev',
    },
    // Presses play on the first song found, once the search has shown it.
    playFirst() {
      const started = performance.now();
      const look = () => {
        const button = document.querySelector(FIRST);
        if (button) {
          button.click();
        } else if (performance.now() - started < WAIT_MS) {
          setTimeout(look, 300);
        }
      };
      look();
    },
    read() {
      const bar = document.querySelector(BAR);
      if (!bar) return null;
      const title = bar.querySelector('.playbackSoundBadge__titleLink');
      const artist = bar.querySelector('.playbackSoundBadge__lightLink');
      const line = bar.querySelector(LINE);
      const button = bar.querySelector('.playControl');
      return {
        title: title ? title.getAttribute('title') || title.textContent : '',
        artist: artist ? artist.getAttribute('title') || artist.textContent : '',
        duration_ms: seconds(line, 'aria-valuemax'),
        position_ms: seconds(line, 'aria-valuenow'),
        playing: button ? button.classList.contains('playing') : undefined,
      };
    },
    watch(nudge) {
      let lastPlace = null;
      let lastAt = 0;
      const seen = (changes) => {
        // The line moving on by itself is not news; a jump along it is.
        if (changes.every((change) => change.attributeName === 'aria-valuenow')) {
          const place = Number(changes[changes.length - 1].target.getAttribute('aria-valuenow'));
          const now = performance.now();
          const expected = lastPlace === null ? place : lastPlace + (now - lastAt) / 1000;
          lastPlace = place;
          lastAt = now;
          if (Math.abs(place - expected) <= JUMP_S) return;
        }
        nudge();
      };
      const attach = (bar) =>
        new MutationObserver(seen).observe(bar, {
          subtree: true,
          childList: true,
          attributes: true,
          attributeFilter: ['class', 'title', 'aria-valuenow', 'aria-valuemax'],
        });
      const bar = document.querySelector(BAR);
      if (bar) {
        attach(bar);
        return;
      }
      // The bar is not there yet: wait for it, then stop watching the whole page.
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
