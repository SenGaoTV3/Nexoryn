// Offline DOM layout test. Install playwright-core in .tools/ui-lab on D: first.
const { chromium } = require('../../.tools/ui-lab/node_modules/playwright-core');
const fs = require('node:fs'),
  path = require('node:path'),
  assert = require('node:assert/strict');
const { pathToFileURL } = require('node:url');
const dir = path.resolve(__dirname, '../../.tools');
const theme = {
  preset: 'obsidian',
  accent: '#00e5ff',
  background: '#0c0e12',
  text: '#f2f5f8',
  border: 15,
  blur: 16,
  shadow: true,
  radius: 999,
  height: 46,
  margin: 0,
  dockWidth: 64,
  dockEdge: 'left',
  icon: 30,
  magnify: 135,
  island: 414,
  speed: 100,
  motion: 'none',
  widgetScale: 100,
  widgetOpacity: 100,
  layout: [
    'left:workspace',
    'left:search',
    'right:weather',
    'right:link',
    'right:volume',
    'right:battery',
    'center:media',
    'desktop:clock',
    'desktop:meters',
    'panel:network',
    'panel:running',
    'panel:tray',
    'panel:specs',
  ],
};
const config = {
  appearance: { font: 'Segoe UI', opacity: 78, fontSize: 14 },
  desktop: {
    theme,
    profile: 'balanced',
    workspaces: 4,
    names: [],
    splitDock: true,
    customApps: [],
    widgets: true,
    clock: true,
    meters: true,
    gpu: true,
    song: true,
    shortcuts: ['One', 'Two'],
    positions: {},
    grid: 8,
    locked: false,
  },
  modules: {
    launcher: true,
    media: true,
    mediaMode: 'mini',
    islandMode: 'playing',
    weather: true,
    city: 'Cần Thơ',
    clock: true,
    network: true,
    cpu: true,
    ram: true,
    mixer: true,
    lyricsOffset: 0,
  },
  taskbar: { pins: [] },
  services: { pins: ['spotify', 'discord', 'youtube', 'facebook'], runningApps: true },
};
async function start(browser, label, scale, width, height) {
  const page = await browser.newPage({
    viewport: { width, height },
    deviceScaleFactor: scale,
    offline: true,
  });
  page.on('pageerror', (err) => {
    console.error(label, String(err));
    process.exitCode = 1;
  });
  await page.addInitScript(
    ({ label, config }) => {
      const events = {},
        callbacks = [],
        meta = { label };
      window.intervals = new Set();
      window.polls = 0;
      const add = window.setInterval.bind(window),
        stop = window.clearInterval.bind(window);
      window.setInterval = (fn, ms, ...args) => {
        const id = add(fn, ms, ...args);
        window.intervals.add(id);
        return id;
      };
      window.clearInterval = (id) => {
        stop(id);
        window.intervals.delete(id);
      };
      window.state = {
        config,
        view: label === 'hub' ? 'compact' : label,
        visible: true,
        registered: true,
        launcherRegistered: true,
        performance: 'balanced',
        open: [],
        warning: '',
      };
      window.fire = (event, payload) => {
        for (const fn of events[event] || []) fn({ event, payload });
      };
      window.__TAURI_INTERNALS__ = {
        metadata: { currentWindow: meta, currentWebview: meta },
        transformCallback: (f) => callbacks.push(f) - 1,
        invoke: async (cmd, arg) => {
          if (cmd === 'media_state') window.polls++;
          if (cmd === 'plugin:event|listen') {
            (events[arg.event] ??= []).push(callbacks[arg.handler]);
            return 1;
          }
          if (cmd === 'snapshot') return window.state;
          if (cmd === 'workspace') return [4, 0];
          if (cmd === 'clip_surface') {
            window.regions = arg.rects;
            return;
          }
          if (cmd === 'latest')
            return {
              cpu: 8,
              ram: { used: '2', total: '8', available: '6', percent: 25 },
              connection: 'wifi',
              power: { ac: true, battery: 88 },
            };
          if (cmd === 'running_windows') return { changed: [], removed: [] };
          if (cmd === 'media_state' && window.noTrack) return null;
          if (cmd === 'media_state')
            return {
              id: 'demo',
              source: 'test',
              title: 'Layout test',
              artist: 'Fixture',
              duration: 150000,
              position: 4000,
              playing: !!window.playing,
            };
          if (cmd === 'weather') throw Error('offline');
          if (cmd === 'screen_info') return { key: 'test', items: [] };
          if (cmd === 'change') {
            window.lastAction = arg.action;
            return window.state;
          }
          if (cmd === 'adapters' || cmd === 'catalog' || cmd === 'tray_icons') return [];
          return null;
        },
      };
    },
    { label, config },
  );
  await page.goto(pathToFileURL(path.resolve(__dirname, '../ui/index.html')).href);
  await page.waitForTimeout(340);
  return page;
}
(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.NEXORYN_CHROME || 'C:/Program Files/Google/Chrome/Application/chrome.exe',
    headless: true,
    args: ['--disable-background-networking', '--no-first-run'],
  });
  try {
    let count = 0;
    for (const scale of [1, 1.25, 1.5, 1.75, 2]) {
      const page = await start(browser, 'hub', scale, 1920, 110);
      for (const w of [1366, 1920, 2560, 3440, 3840]) {
        const width = Math.round(w / scale);
        await page.setViewportSize({ width, height: 110 });
        await page.waitForTimeout(90);
        const test = await page.evaluate(() => {
          const rect = (id) => document.getElementById(id).getBoundingClientRect();
          const r = rect('island'),
            bar = rect('compact');
          const left = Array.from(document.querySelectorAll('#leftZone>*')).map(
            (e) => e.getBoundingClientRect().right,
          );
          const right = Array.from(document.querySelectorAll('#rightZone>*'))
            .map((e) => e.getBoundingClientRect())
            .filter((r) => r.width)
            .map((r) => r.left);
          return {
            mid: r.left + r.width / 2,
            edge: bar.bottom,
            top: r.top,
            bottom: r.bottom,
            overlap: Math.max(...left) > r.left || Math.min(...right) < r.right,
          };
        });
        if (
          test.overlap ||
          test.edge !== test.top ||
          test.bottom > 110 ||
          Math.abs(test.mid - width / 2) > 1
        ) {
          console.error({ width, scale, test });
          process.exitCode = 1;
          await page.screenshot({ path: path.join(dir, 'layout-' + width + '.png') });
        } else count++;
      }
      if (scale === 1) {
        await page.waitForTimeout(2300);
        assert.equal((await page.evaluate(() => window.regions.at(-1)))[3], 10);
        await page.mouse.move(1920, 50);
        await page.waitForTimeout(200);
        assert.equal((await page.evaluate(() => window.regions.at(-1)))[3], 62);
        const playback = (playing) => page.evaluate((value) => {
          window.playing = value;
          fire('media-dirty');
        }, playing);
        const setIsland = (mode) => page.evaluate((value) => {
          state.config.modules.islandMode = value;
          fire('hub-state', state);
        }, mode);
        const height = () => page.evaluate(() => window.regions.at(-1)[3]);
        await page.mouse.move(20, 10);
        await playback(true);
        await page.waitForTimeout(2500);
        assert.equal(await height(), 62, 'playback holds the island open');
        await playback(false);
        await page.waitForTimeout(1200);
        assert.equal(await height(), 10, 'pausing folds the island');
        await playback(true);
        await page.waitForTimeout(400);
        assert.equal(await height(), 62, 'resuming the same track reopens it');
        await page.evaluate(() => fire('level', [50, false]));
        await page.waitForTimeout(3700);
        assert.equal(await height(), 62, 'restores after a notification');
        await setIsland('auto');
        await page.waitForTimeout(2500);
        assert.equal(await height(), 10, 'automatic folds even while playing');
        await setIsland('always');
        await page.evaluate(() => { window.noTrack = true; fire('media-dirty'); });
        await page.waitForTimeout(2650);
        assert.equal(await height(), 36, 'always shows idle with no session');
        await setIsland('playing');
        await page.waitForTimeout(1050);
        assert.equal(await height(), 10, 'no session folds in playback mode');
        console.log('Dynamic Island modes OK');
        for (const preset of ['classic', 'minimal', 'obsidian']) {
          await page.evaluate((p) => {
            state.config.desktop.theme.preset = p;
            fire('hub-state', state);
          }, preset);
          await page.waitForTimeout(160);
          assert.equal(await page.locator('#search').isVisible(), true);
          assert.equal(await page.locator('#openMixer').isVisible(), true);
        }
      }
      await page.close();
    }
    console.log(count + '/25 topbar layouts');
    for (const label of ['desktop', 'dock', 'windows-dock', 'control']) {
      const page = await start(
        browser,
        label,
        1,
        label === 'desktop' ? 1366 : label === 'control' ? 436 : 64,
        label === 'desktop' ? 722 : label === 'control' ? 722 : label === 'dock' ? 266 : 468,
      );
      await page.screenshot({ path: path.join(dir, 'fixture-' + label + '.png') });
      if (label === 'desktop') {
        for (const [id, child, y] of [
          ['wallClock', '#wallDate', 190],
          ['wallMonitor', '#plotcpu b', 380],
          ['wallMedia', '#songName', 565],
        ]) {
          const item = page.locator('#' + id);
          const before = await item.boundingBox();
          await page.mouse.move(before.x + before.width / 2, before.y + 18);
          await page.mouse.down();
          for (const [x, side] of [
            [225, 'left'],
            [683, 'center'],
            [1130, 'right'],
          ]) {
            await page.mouse.move(x, y, { steps: 3 });
            assert.equal(await item.getAttribute('data-align'), side);
            assert.equal(await page.locator(child).evaluate((el) => getComputedStyle(el).textAlign), side);
            const after = await item.boundingBox();
            assert.equal(after.width, before.width);
            assert.equal(after.height, before.height);
            if (id === 'wallMedia') {
              const cover = await page.locator('#songCover').boundingBox();
              const bars = await page.locator('#wallMedia .bars').boundingBox();
              if (cover) assert.equal(cover.x > bars.x, side === 'right');
            }
          }
          await page.mouse.up();
        }
        await page.evaluate(() => {
          state.config.desktop.positions = {};
          state.config.desktop.locked = true;
          fire('hub-state', state);
        });
        await page.waitForTimeout(100);
        await page.evaluate(() => {
          state.config.desktop.locked = true;
          fire('hub-state', state);
        });
        assert.equal(await page.evaluate(() => window.intervals.size), 1);
        const box = await page.locator('#wallMonitor').boundingBox();
        for (const row of ['cpu', 'ram', 'gpu']) {
          await page.locator('#plot' + row).hover();
          await page.waitForTimeout(110);
          const hint = await page.locator('#plotHint').boundingBox();
          assert.ok(hint && Math.abs(hint.y + hint.height - box.y) < 1);
          assert.deepEqual(await page.locator('#wallMonitor').boundingBox(), box);
        }
        await page.mouse.move(4, 4);
        assert.equal(await page.locator('#plotHint').isVisible(), false);
        await page.evaluate(() => {
          state.config.desktop.locked = false;
          fire('hub-state', state);
        });
        const count = await page.evaluate(() => {
          for (let i = 0; i < 10; i++) {
            state.config.desktop.song = i % 2 === 0;
            fire('hub-state', state);
          }
          fire('media-dirty');
          return window.polls;
        });
        await page.waitForTimeout(250);
        assert.equal(await page.evaluate(() => window.polls), count);
        assert.equal(await page.evaluate(() => window.intervals.size), 0);
        await page.evaluate(() => {
          state.config.desktop.positions['test/wallMonitor'] = [420, 1];
          state.config.desktop.locked = true;
          fire('hub-state', state);
        });
        await page.locator('#plotram').hover();
        const top = await page.locator('#wallMonitor').boundingBox();
        const below = await page.locator('#plotHint').boundingBox();
        assert.ok(Math.abs(below.y - top.y - top.height) < 1);
        await page.evaluate(() => {
          state.config.desktop.locked = false;
          fire('hub-state', state);
        });
        const { x, y } = await page.locator('#desktopApp0').boundingBox();
        await page.mouse.move(x + 45, y + 39);
        await page.mouse.down();
        await page.mouse.move(684, 362, { steps: 5 });
        assert.ok(await page.locator('#guideX').isVisible());
        assert.ok(await page.locator('#guideY').isVisible());
        await page.mouse.up();
        await page.waitForTimeout(100);
        assert.deepEqual(await page.evaluate(() => JSON.parse(window.lastAction.value)), [
          'test/shortcut/One',
          [638, 322],
        ]);
      }
      if (label === 'dock') {
        assert.equal(await page.locator('#rail button').count(), 4);
        for (const pin of ['spotify', 'youtube', 'facebook', 'discord']) {
          await page.locator('[data-id="' + pin + '"]').click();
          const action = await page.evaluate(() => window.lastAction);
          assert.equal(action.type, pin === 'spotify' ? 'player' : 'service');
          if (pin !== 'spotify') assert.equal(action.value, pin);
        }
      }
      if (label === 'windows-dock') assert.equal(await page.locator('#rail button').count(), 0);
      if (label === 'control') assert.ok(await page.locator('#miniToggle').isVisible());
      await page.close();
    }
  } finally {
    await browser.close();
  }
})().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
