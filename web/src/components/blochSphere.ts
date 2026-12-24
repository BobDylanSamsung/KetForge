/** How far the x axis leans left and down, because it points towards the viewer. */
const X_LEFT = 0.42;
const X_DOWN = 0.32;

/** Projects a Bloch vector onto the page, in units of the sphere's radius. */
export function arrowTip([x, y, z]: readonly [number, number, number]): {
  right: number;
  down: number;
} {
  return { right: y - X_LEFT * x, down: X_DOWN * x - z };
}
