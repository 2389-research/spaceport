// Browser checks for the fictional design only. No native hardware qualification.
import assert from 'node:assert/strict';
import { mkdir, writeFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
const browser = await chromium.launch({ headless: true, channel: 'chrome' });
const page = await browser.newPage({ viewport: { width: 1440, height: 1100 }, reducedMotion: 'reduce' });
const errors = [];
page.on('pageerror', error => errors.push(error.message));
const url = new URL('./mockup.html', import.meta.url).href;
const captures = new URL('./review/', import.meta.url);
await mkdir(captures, { recursive: true });
await page.goto(url);
assert.equal(await page.locator('#keys .key').count(), 8);
assert.equal(await page.locator('#strip .segment').count(), 4);
assert.equal(await page.locator('#knobs .dial').count(), 4);
assert.equal(await page.locator('.key canvas').count(), 8);
assert.equal(await page.locator('.segment canvas').count(), 4);
assert.equal(await page.locator('.key canvas').evaluateAll(cs => cs.every(c => c.nativeBitmap.width === 120 && c.nativeBitmap.height === 120 && c.width >= c.clientWidth * devicePixelRatio && c.dataset.labelPixels === '24' && c.dataset.statusPixels === '20')), true);
assert.equal(await page.locator('.segment canvas').evaluateAll(cs => cs.every(c => c.nativeBitmap.width === 200 && c.nativeBitmap.height === 100 && c.width >= c.clientWidth * devicePixelRatio && c.dataset.headingPixels === '20' && c.dataset.valuePixels === '28')), true);
assert.equal(await page.locator('#selectedName').innerText(), 'Waffles');
const defaultIdentity = await page.locator('#identity').innerText();
assert.match(defaultIdentity, /host-a/);
assert.match(defaultIdentity, /project-a/);
assert.ok(!defaultIdentity.includes('toaster'));
assert.ok(!defaultIdentity.includes('spaceport'));
for (const selector of ['#keys', '#strip']) {
  const text = await page.locator(selector).textContent();
  for (const privateName of ['Waffles McCompile', 'Sir Goblin of Git', 'toaster', 'big-potato', 'spaceport']) assert.ok(!text.includes(privateName));
}
await page.getByRole('button', { name: 'Show full silly names', exact: true }).click();
assert.equal(await page.locator('#selectedName').innerText(), 'Waffles McCompile');
assert.match(await page.locator('#identity').innerText(), /toaster/);
assert.match(await page.locator('#identity').innerText(), /spaceport/);
assert.match(await page.locator('#keys').textContent(), /Waffles McCompile/);
assert.match(await page.locator('#strip').textContent(), /Waffles McCompile.*toaster/s);
await page.getByRole('button', { name: 'Use short nicknames', exact: true }).click();
assert.equal(await page.locator('#selectedName').innerText(), 'Waffles');
await page.locator('#nativeInspection summary').click();
assert.equal(await page.locator('#nativeKeySample').evaluate(c => c.width === 120 && c.getBoundingClientRect().width === 120), true);
assert.equal(await page.locator('#nativeStripSample').evaluate(c => c.width === 200 && c.getBoundingClientRect().width === 200), true);
assert.equal(await page.locator('.key canvas').first().evaluate(c => getComputedStyle(c).imageRendering), 'auto');
await page.locator('#nativeInspection summary').click();
assert.ok(await page.locator('.key').first().evaluate(el => el.getBoundingClientRect().width >= 200));
assert.ok(await page.locator('.key .label').first().evaluate(el => parseFloat(getComputedStyle(el).fontSize) >= 22));
assert.ok(await page.locator('.detent').first().evaluate(el => el.getBoundingClientRect().width >= 44));
for (const theme of ['dark', 'light', 'warm', 'unavailable']) {
  await page.locator('#themePreview').selectOption(theme);
  const ratios = await page.evaluate(() => {
    const lum = color => {
      const rgb = color.match(/[\d.]+/g).slice(0, 3).map(Number).map(c => { c /= 255; return c <= .04045 ? c / 12.92 : ((c + .055) / 1.055) ** 2.4; });
      return rgb[0] * .2126 + rgb[1] * .7152 + rgb[2] * .0722;
    };
    const contrast = (a, b) => { a = lum(a); b = lum(b); return (Math.max(a, b) + .05) / (Math.min(a, b) + .05); };
    return [...document.querySelectorAll('.key .label,.key .sub,.segment small,.segment b')].map(el => {
      const bg = el.closest('.key') || el.closest('.strip');
      return contrast(getComputedStyle(el).color, getComputedStyle(bg).backgroundColor);
    });
  });
  assert.ok(Math.min(...ratios) >= 4.5, theme + ': minimum contrast ' + Math.min(...ratios));
}
await page.locator('#themePreview').selectOption('light');
await page.locator('#stylePreview').selectOption('orbital');
await page.locator('.deck').screenshot({ path: fileURLToPath(new URL('light-theme.png', captures)) });
const native = await page.evaluate(() => {
  const strip = document.createElement('canvas'); strip.width = 800; strip.height = 100;
  document.querySelectorAll('.segment canvas').forEach((canvas, index) => strip.getContext('2d').drawImage(canvas.nativeBitmap, index * 200, 0));
  return { key: document.querySelector('.key canvas').nativeBitmap.toDataURL('image/png'), strip: strip.toDataURL('image/png') };
});
for (const [name, data] of [['native-key-120.png', native.key], ['native-strip-800.png', native.strip]]) {
  await writeFile(new URL(name, captures), Buffer.from(data.split(',')[1], 'base64'));
}
await page.locator('#themePreview').selectOption('dark');
await page.locator('#stylePreview').selectOption('plain');
await page.screenshot({ path: fileURLToPath(new URL('desktop.png', captures)), fullPage: true });
await page.getByRole('button', { name: 'Knob 1: right', exact: false }).click();
assert.equal(await page.locator('#selectedName').innerText(), 'Goblin');
assert.ok(!(await page.locator('#events').innerText()).includes('OPEN ·'));
await page.getByRole('button', { name: 'Knob 1: press', exact: false }).click();
assert.match(await page.locator('#events').innerText(), /OPEN · Goblin/);
assert.ok(!(await page.locator('#events').innerText()).includes('big-potato'));
await page.locator('#scenario').selectOption('stale');
assert.equal(await page.locator('#keys .key:not(:disabled)').count(), 1);
assert.match(await page.locator('#badge').innerText(), /ACTIONS DISABLED/);
await page.getByRole('button', { name: 'Privacy: aliases', exact: true }).click();
assert.match(await page.locator('#badge').innerText(), /ACTIONS DISABLED/);
assert.equal(await page.locator('#scenario').inputValue(), 'stale');
await page.screenshot({ path: fileURLToPath(new URL('stale.png', captures)), fullPage: false });
for (const scene of ['disconnected', 'unsupported', 'empty']) {
  await page.locator('#scenario').selectOption(scene);
  assert.equal(await page.locator('#keys .key:not(:disabled)').count(), 1);
}
await page.locator('#scenario').selectOption('live');
await page.getByRole('button', { name: 'Briefing', exact: true }).click();
assert.equal(await page.getByRole('button', { name: 'Reviewed: shown only', exact: true }).isDisabled(), true);
await page.getByRole('button', { name: 'Simulate feature enabled', exact: true }).click();
await page.getByRole('button', { name: 'Reviewed: shown only', exact: true }).click();
assert.match(await page.locator('#events').innerText(), /through demo-record:42 only/);
assert.match(await page.locator('#events').innerText(), /Three newer changes remain unread/);
await page.getByRole('button', { name: 'Inbox', exact: true }).click();
assert.equal(await page.getByRole('button', { name: 'Acknowledge: event only', exact: true }).isDisabled(), true);
await page.getByRole('button', { name: 'Simulate feature enabled', exact: true }).click();
await page.getByRole('button', { name: 'Acknowledge: event only', exact: true }).click();
assert.match(await page.locator('#events').innerText(), /ACKNOWLEDGED · event-demo-a/);
assert.match(await page.locator('#identity').innerText(), /Rex opt-in fixture/);
await page.getByRole('button', { name: 'Transport', exact: true }).click();
await page.getByRole('button', { name: 'Stop turn: confirm first', exact: true }).click();
assert.equal(await page.locator('#confirmDialog').evaluate(d => d.open), true);
assert.equal(await page.locator('#cancel').evaluate(b => b === document.activeElement), true);
await page.keyboard.press('Escape');
assert.equal(await page.locator('#confirmDialog').evaluate(d => d.open), false);
await page.getByRole('button', { name: 'Stop turn: confirm first', exact: true }).click();
await page.evaluate(() => { state.generation += 1; }); // Explicit changed-observation fixture.
await page.getByRole('button', { name: 'Confirm', exact: true }).click();
assert.match(await page.locator('#events li').first().innerText(), /REFUSED/);
await page.getByRole('button', { name: 'Agents', exact: true }).click();
await page.getByRole('button', { name: 'Knob 1: press', exact: false }).focus();
await page.keyboard.press('ArrowRight');
assert.equal(await page.locator('#selectedName').innerText(), 'Goblin');
assert.match(await page.evaluate(() => document.activeElement.getAttribute('aria-label')), /Knob 1: press/);
await page.locator('#scenario').selectOption('privacy');
assert.equal(await page.locator('#names').isDisabled(), true);
assert.ok(!(await page.locator('#identity').innerText()).includes('~/'));
await page.setViewportSize({ width: 390, height: 844 });
await page.locator('#scenario').selectOption('live');
assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true);
assert.ok(await page.locator('.key .label').first().evaluate(el => parseFloat(getComputedStyle(el).fontSize) >= 22));
assert.ok(await page.locator('.key').first().evaluate(el => el.getBoundingClientRect().width >= 150));
assert.ok(await page.locator('.deck-viewport').evaluate(el => el.scrollWidth > el.clientWidth));
await page.screenshot({ path: fileURLToPath(new URL('phone.png', captures)), fullPage: true });
await page.locator('.deck-viewport').evaluate(el => { el.scrollLeft = el.scrollWidth; });
assert.ok(await page.locator('.deck-viewport').evaluate(el => el.scrollLeft > 0));
await page.locator('.deck-viewport').evaluate(el => { el.scrollLeft = 0; });
for (const mode of ['Agents', 'Briefing', 'Inbox', 'Transport', 'Hosts', 'Focus', 'Orrery']) {
  await page.getByRole('button', { name: mode, exact: true }).click();
  assert.equal(await page.locator('#keys .key').count(), 8);
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true, mode + ' overflow');
}
for (const width of [320, 390, 740, 800]) {
  await page.setViewportSize({ width, height: 1000 });
  await page.locator('#themePreview').selectOption('light');
  await page.locator('#stylePreview').selectOption('orbital');
  assert.ok(await page.locator('.detent').first().evaluate(el => el.getBoundingClientRect().width >= 44));
  for (const mode of ['Agents', 'Briefing', 'Inbox', 'Transport', 'Hosts', 'Focus', 'Orrery']) {
    await page.getByRole('button', { name: mode, exact: true }).click();
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true, width + ' body overflow');
    assert.equal(await page.locator('.key').evaluateAll(keys => keys.every(key => key.scrollHeight <= key.clientHeight)), true, width + ' ' + mode + ' key clipping');
  }
}
await page.locator('#themePreview').selectOption('unavailable');
assert.match(await page.locator('#appearanceStatus').innerText(), /Appearance unavailable/);
assert.equal(await page.locator('#stylePreview').isDisabled(), true);
assert.equal(await page.locator('.deck').getAttribute('data-style'), 'plain');
assert.deepEqual(errors, []);
const retina = await browser.newPage({ viewport: { width: 1440, height: 1100 }, deviceScaleFactor: 2 });
retina.on('pageerror', error => errors.push(error.message));
await retina.goto(url);
for (const width of [1440, 390, 1200]) {
  await retina.setViewportSize({ width, height: 1100 });
  await retina.waitForFunction(() => [...document.querySelectorAll('.key canvas,.segment canvas')].every(c => c.width >= Math.ceil(c.getBoundingClientRect().width * devicePixelRatio)));
}
assert.equal(await retina.locator('.key canvas').evaluateAll(cs => cs.every(c => c.nativeBitmap.width === 120 && c.nativeBitmap.height === 120)), true);
assert.deepEqual(errors, []);
await browser.close();
console.log('PASS: geometry, aliases, selection/open separation, stale/empty/unsupported guards, Briefing boundary, Rex acknowledgement, confirmation invalidation, keyboard focus, 390px layout, seven modes, no browser errors.');
