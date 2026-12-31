import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import TooltipHost from '../components/TooltipHost.svelte';

beforeEach(() => vi.useFakeTimers());
afterEach(() => vi.useRealTimers());

it('draws tooltips in the page and never leaves a native title under the pointer', async () => {
  const target = document.createElement('div');
  target.innerHTML = '<div title="fora"><button title="Definições"><svg></svg></button></div>';
  document.body.appendChild(target);
  const app = mount(TooltipHost, { target });
  flushSync();
  const button = target.querySelector('button')!;
  const over = () => button.dispatchEvent(new Event('pointerover', { bubbles: true }));
  const tip = () => target.querySelector('[role="tooltip"]')?.textContent?.trim();

  over();
  expect(target.querySelector('[title]')).toBeNull();
  expect(button.getAttribute('aria-label')).toBe('Definições');
  await vi.advanceTimersByTimeAsync(500);
  flushSync();
  expect(tip()).toBe('Definições');

  button.dispatchEvent(new Event('pointerdown', { bubbles: true }));
  flushSync();
  expect(tip()).toBeUndefined();

  // A click can redraw the button under a still pointer: the tip must not come back.
  over();
  await vi.advanceTimersByTimeAsync(500);
  flushSync();
  expect(tip()).toBeUndefined();

  // A changed title replaces the earlier text, once the pointer has left and come back.
  button.setAttribute('title', 'Outro');
  document.body.dispatchEvent(new Event('pointerover', { bubbles: true }));
  over();
  await vi.advanceTimersByTimeAsync(500);
  flushSync();
  expect(tip()).toBe('Outro');
  unmount(app);
  target.remove();
});
