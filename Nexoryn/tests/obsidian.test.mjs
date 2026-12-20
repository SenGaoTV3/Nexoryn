import test from 'node:test';
import assert from 'node:assert/strict';
import { Notices, islandState } from '../src/modules/island/state.ts';
import { mergeWindows } from '../src/modules/running_apps/delta.ts';
import { alignment, snapAxis, snap } from '../src/modules/desktop/snap.ts';
import { History } from '../src/modules/desktop/history.ts';

test('keep existing icons across foreground updates and discard closed windows', () => {
  const items = [
    { id: 'a', icon: 'data:a' },
    { id: 'b', icon: 'data:b' },
  ];
  const next = mergeWindows(items, { removed: ['b'], changed: [{ id: 'a', active: true, icon: null }] });
  assert.deepEqual(next, [{ id: 'a', active: true, icon: 'data:a' }]);
  assert.deepEqual(mergeWindows(next, { reset: true, changed: [], removed: [] }), []);
});
test('alignment follows the widget centre and remains reachable at high scale', () => {
  for (const width of [180, 278, 345, 552]) {
    for (const screen of [683, 1366, 1920, 2560]) {
      assert.equal(alignment(0, width, screen), 'left');
      assert.equal(alignment((screen - width) / 2, width, screen), 'center');
      assert.equal(alignment(screen - width, width, screen), 'right');
    }
  }
  assert.equal(alignment(0, 700, 620), 'center');
  assert.equal(alignment(480, 320, 1920), 'center');
  assert.equal(alignment(1120, 320, 1920), 'center');
});
test('snap centres, equal edges, gaps, grid and Alt override', () => {
  assert.deepEqual(snapAxis(453, 100, 1000, [], 8), { at: 450, guide: 500 });
  assert.equal(snapAxis(502, 92, 1000, [[500, 180]], 8).at, 500);
  assert.equal(snapAxis(690, 92, 1000, [[500, 180]], 8).at, 688);
  assert.equal(snapAxis(690, 92, 1000, [[500, 180]], 8, true).at, 690);
  assert.equal(snapAxis(125, 92, 1000, [], 8).at, 128);
  assert.equal(snapAxis(-54, 1200, 1000, [], 8).at, 0);
});
test('widgets stay inside the visible area at fractional scales', () => {
  for (const scale of [1, 1.25, 1.5, 1.75, 2]) {
    const w = 1366 / scale,
      h = 768 / scale;
    const target = snap({ x: 2500, y: 1000, width: 320, height: 165 }, w, h, [], 8);
    assert.ok(target.x.at + 320 <= w && target.y.at + 165 <= h);
  }
});
test('the island restores the latest media state after a notice', () => {
  assert.equal(islandState(true, true, true, false), 'notice');
  assert.equal(islandState(false, true, false, false), 'idle');
  assert.equal(islandState(false, true, true, false), 'compact');
  assert.equal(islandState(false, false, false, false), 'hidden');
  assert.equal(islandState(false, true, true, true), 'icon');
});
test('rapid volume events coalesce, low battery takes priority', () => {
  const q = new Notices();
  for (let i = 0; i < 60; i++) q.push({ key: 'volume', label: String(i), priority: 2 });
  assert.equal(q.queue.length, 0);
  q.push({ key: 'low', label: '15%', priority: 3 });
  assert.equal(q.current.key, 'low');
  assert.equal(q.next().label, '59');
  assert.equal(q.next(), undefined);
});
test('backlog bounded even under changing sources', () => {
  const q = new Notices();
  for (let i = 0; i < 100; i++) q.push({ key: String(i), priority: i, label: 'test' });
  assert.equal(q.queue.length, 5);
});
test('sparkline wraps and clamps samples without fabricating history', () => {
  const h = new History();
  assert.deepEqual(h.values(), []);
  for (let i = 0; i < 60; i++) h.add(i);
  assert.deepEqual(
    h.values(),
    Array.from({ length: 45 }, (_, i) => i + 15),
  );
  h.add(101);
  h.add(-1);
  assert.deepEqual(h.values().slice(-2), [100, 0]);
});
