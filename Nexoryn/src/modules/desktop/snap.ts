export type Box = { x: number; y: number; width: number; height: number };
// Use the displayed width after CSS scaling. Keep all three alignments
// reachable when a large widget has very little room to move.
export function alignment(left: number, width: number, screenWidth: number) {
  const distance = left + width / 2 - screenWidth / 2;
  const band = Math.min(screenWidth / 6, Math.max(0, screenWidth - width) / 3);
  if (width >= screenWidth || Math.abs(distance) <= band) return 'center';
  return distance < 0 ? 'left' : 'right';
}

export function snapAxis(
  value: number,
  size: number,
  extent: number,
  peers: [number, number][],
  grid: number,
  bypass = false,
) {
  const clamp = (n: number) => Math.max(0, Math.min(Math.round(n), Math.floor(extent - size)));
  if (bypass) return { at: clamp(value), guide: null };
  let at = clamp(Math.round(value / Math.max(grid, 1)) * Math.max(grid, 1)),
    distance = 9,
    guide: number | null = null;
  function match(target: number, offset: number) {
    const start = target - offset;
    if (start < -0.5 || start + size > extent + 0.5) return;
    const delta = Math.abs(start - value);
    if (delta < distance) {
      at = clamp(start);
      distance = delta;
      guide = Math.round(target);
    }
  }
  match(extent / 2, size / 2);
  match(0, 0);
  match(extent, size);
  for (const [x, w] of peers) {
    match(x, 0);
    match(x + w / 2, size / 2);
    match(x + w, size);
    match(x + w + 8, 0);
    match(x - 8, size);
  }
  return { at, guide };
}
export function snap(box: Box, w: number, h: number, peers: Box[], grid: number, bypass = false) {
  return {
    x: snapAxis(
      box.x,
      box.width,
      w,
      peers.map((r) => [r.x, r.width]),
      grid,
      bypass,
    ),
    y: snapAxis(
      box.y,
      box.height,
      h,
      peers.map((r) => [r.y, r.height]),
      grid,
      bypass,
    ),
  };
}
