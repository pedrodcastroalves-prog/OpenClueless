import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { createRawSnippet, flushSync, mount, unmount } from 'svelte';
import HoverLabelButton from '../components/HoverLabelButton.svelte';

const icon = createRawSnippet(() => ({ render: () => '<i></i>' }));

describe('HoverLabelButton', () => {
  let instance: ReturnType<typeof mount> | null = null;
  const onclick = vi.fn();

  function setup(confirmLabel?: string): HTMLButtonElement {
    instance = mount(HoverLabelButton, {
      target: document.body,
      props: { label: 'Sair', confirmLabel, onclick, icon },
    });
    return document.querySelector('button') as HTMLButtonElement;
  }
  function click(button: HTMLButtonElement) {
    button.click();
    flushSync();
  }

  beforeEach(() => {
    vi.useFakeTimers();
    onclick.mockClear();
  });
  afterEach(() => {
    if (instance) unmount(instance);
    instance = null;
    document.body.innerHTML = '';
    vi.useRealTimers();
  });

  it('acts at once when there is nothing to confirm', () => {
    click(setup());
    expect(onclick).toHaveBeenCalledTimes(1);
  });

  it('asks first, ignores a double click, and acts on the second click', () => {
    const button = setup('Carrega outra vez para sair');
    click(button);
    click(button);
    expect(onclick).not.toHaveBeenCalled();
    expect(button.textContent).toContain('Carrega outra vez para sair');
    vi.advanceTimersByTime(500);
    click(button);
    expect(onclick).toHaveBeenCalledTimes(1);
    expect(button.dataset.armed).toBe('false');
  });

  it('forgets the first click after a while or when the mouse leaves', () => {
    const button = setup('Carrega outra vez para sair');
    click(button);
    vi.advanceTimersByTime(4100);
    click(button);
    expect(onclick).not.toHaveBeenCalled();
    button.dispatchEvent(new MouseEvent('mouseleave'));
    vi.advanceTimersByTime(500);
    click(button);
    expect(onclick).not.toHaveBeenCalled();
  });
});
