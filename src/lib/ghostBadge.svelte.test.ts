import { flushSync, mount, unmount } from 'svelte';
import { describe, expect, it } from 'vitest';
import GhostBadge from '../components/GhostBadge.svelte';

describe('GhostBadge', () => {
  it.each([
    [true, 'violet', 'Invisível na partilha'],
    [false, 'rose', 'Visível na partilha'],
  ])('hidden=%s shows a %s ghost, and its text only on hover', (hidden, color, label) => {
    const target = document.createElement('div');
    document.body.appendChild(target);
    const app = mount(GhostBadge, { target, props: { hidden } });
    flushSync();
    const button = target.querySelector('button')!;
    const expanded = () => button.getAttribute('aria-expanded');

    expect(button.className).toContain(color);
    expect(button.getAttribute('aria-label')).toBe(label);
    expect(expanded()).toBe('false');
    button.dispatchEvent(new MouseEvent('mouseenter'));
    flushSync();
    expect(expanded()).toBe('true');
    button.dispatchEvent(new MouseEvent('mouseleave'));
    flushSync();
    expect(expanded()).toBe('false');

    unmount(app);
    target.remove();
  });
});
