// Moving things on the big screen: lists that scroll by wheel or by dragging
// (and keep gliding when let go), and animations played again on demand.

/** Plays the CSS animation that `name` starts on `element` again from its beginning. */
export function restart(element: HTMLElement, name: string) {
  element.classList.remove(name);
  void element.offsetWidth;
  element.classList.add(name);
}

/** How far a press may move and still be a click. */
const CLICK_SLOP = 6;

/** Lets `list` (which scrolls up and down) be dragged as well as wheeled. It
 * glides on after a quick drag, and its ends fade only where there is more to
 * see (classes "more-above" and "more-below"). A drag never counts as a click. */
export function dragScroll(list: HTMLElement) {
  let startY = 0;
  let startTop = 0;
  let pressed = false;
  let dragged = false;
  let lastY = 0;
  let lastAt = 0;
  let speed = 0;
  let glide = 0;

  const edges = () => {
    list.classList.toggle("more-above", list.scrollTop > 2);
    list.classList.toggle("more-below", list.scrollTop + list.clientHeight < list.scrollHeight - 2);
  };

  list.addEventListener("scroll", edges, { passive: true });
  new ResizeObserver(edges).observe(list);
  new MutationObserver(edges).observe(list, { childList: true });

  list.addEventListener("pointerdown", (event) => {
    if (event.button !== 0) return;
    cancelAnimationFrame(glide);
    pressed = true;
    dragged = false;
    startY = lastY = event.clientY;
    startTop = list.scrollTop;
    lastAt = performance.now();
    speed = 0;
  });
  addEventListener("pointermove", (event) => {
    if (!pressed) return;
    const moved = event.clientY - startY;
    if (!dragged && Math.abs(moved) < CLICK_SLOP) return;
    if (!dragged) {
      dragged = true;
      list.classList.add("dragging");
      list.setPointerCapture?.(event.pointerId);
    }
    list.scrollTop = startTop - moved;
    const now = performance.now();
    const step = now - lastAt;
    if (step > 0) speed = 0.8 * ((lastY - event.clientY) / step) + 0.2 * speed;
    lastY = event.clientY;
    lastAt = now;
  });
  const release = () => {
    if (!pressed) return;
    pressed = false;
    list.classList.remove("dragging");
    if (!dragged) return;
    // Keeps going the way it was flung, slowing to a stop.
    let velocity = speed * 16;
    const go = () => {
      if (Math.abs(velocity) < 0.4) return;
      list.scrollTop += velocity;
      velocity *= 0.93;
      glide = requestAnimationFrame(go);
    };
    glide = requestAnimationFrame(go);
  };
  addEventListener("pointerup", release);
  addEventListener("pointercancel", release);
  // The click that ends a drag is not a click on the row under it.
  list.addEventListener(
    "click",
    (event) => {
      if (dragged) {
        event.stopPropagation();
        event.preventDefault();
        dragged = false;
      }
    },
    true,
  );
  list.addEventListener("wheel", () => cancelAnimationFrame(glide), { passive: true });
  edges();
}
