import { type PointerEvent as ReactPointerEvent, useEffect, useRef, useState } from "react";

const THRESHOLD = 6;

interface Drag<Item> {
  item: Item;
  x: number;
  y: number;
}

/**
 * Drags an item with a mouse, pen or finger; HTML drag-and-drop does not support touch.
 *
 * A press that moves less than the threshold stays an ordinary click.
 */
export function useDrag<Item>(onDrop: (drag: Drag<Item>) => void) {
  const [drag, setDrag] = useState<Drag<Item>>();
  const latestOnDrop = useRef(onDrop);
  useEffect(() => {
    latestOnDrop.current = onDrop;
  });

  function startDrag(event: ReactPointerEvent, item: Item): void {
    if (event.button !== 0) return;
    const { pointerId, clientX: startX, clientY: startY } = event;
    const listeners = new AbortController();
    let dragging = false;

    const move = ({ pointerId: id, clientX: x, clientY: y }: PointerEvent) => {
      if (id !== pointerId) return;
      dragging ||= Math.hypot(x - startX, y - startY) >= THRESHOLD;
      if (dragging) setDrag({ item, x, y });
    };
    const end = ({ type, pointerId: id, clientX: x, clientY: y }: PointerEvent) => {
      if (id !== pointerId) return;
      listeners.abort();
      setDrag(undefined);
      if (!dragging) return;
      ignoreNextClick();
      if (type === "pointerup") latestOnDrop.current({ item, x, y });
    };
    const options = { signal: listeners.signal };
    window.addEventListener("pointermove", move, options);
    window.addEventListener("pointerup", end, options);
    window.addEventListener("pointercancel", end, options);
  }

  return { drag, startDrag };
}

/** The browser sends a click after a drag that ends where it can be read as one. */
function ignoreNextClick(): void {
  const stop = (event: MouseEvent) => event.stopPropagation();
  window.addEventListener("click", stop, { capture: true, once: true });
  setTimeout(() => window.removeEventListener("click", stop, { capture: true }));
}
