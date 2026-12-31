<script lang="ts">
  import { onMount, tick } from 'svelte';

  // The browser draws `title` tooltips in a separate system window, which screen share can
  // show. This host takes the text over and draws it inside the protected window.
  let text = $state('');
  let left = $state(0);
  let top = $state(0);
  let placed = $state(false);
  let box = $state<HTMLDivElement | null>(null);

  onMount(() => {
    let current: Element | null = null;
    // Its tip stays hidden until the pointer leaves: a click can redraw the button under it.
    let clicked: Element | null = null;
    let timer: ReturnType<typeof setTimeout> | undefined;

    function hide() {
      clearTimeout(timer);
      current = null;
      text = '';
      placed = false;
    }

    async function show(el: Element, tip: string) {
      text = tip;
      placed = false;
      await tick();
      if (!box || current !== el) return;
      const r = el.getBoundingClientRect();
      const w = box.offsetWidth;
      const h = box.offsetHeight;
      const gap = 4;
      if (r.bottom + gap + h <= window.innerHeight) {
        top = r.bottom + gap;
        left = r.left + r.width / 2 - w / 2;
      } else if (r.top - gap - h >= 0) {
        top = r.top - gap - h;
        left = r.left + r.width / 2 - w / 2;
      } else {
        // The toolbar has no room above or below: use the side.
        top = r.top + r.height / 2 - h / 2;
        left = r.right + gap + w <= window.innerWidth ? r.right + gap : r.left - gap - w;
      }
      left = Math.max(4, Math.min(left, window.innerWidth - w - 4));
      placed = true;
    }

    function takeOver(el: Element): string {
      const title = el.getAttribute('title');
      if (title !== null) {
        el.removeAttribute('title');
        el.setAttribute('data-tip', title);
        if (!el.hasAttribute('aria-label') || el.hasAttribute('data-tip-label')) {
          if (!el.textContent?.trim()) {
            el.setAttribute('aria-label', title);
            el.setAttribute('data-tip-label', '');
          }
        }
      }
      return el.getAttribute('data-tip') ?? '';
    }

    function onOver(e: Event) {
      const start = e.target instanceof Element ? e.target : null;
      // Every titled ancestor counts: the browser would fall back to the next one.
      for (let el = start?.closest('[title]'); el; el = el.parentElement?.closest('[title]')) takeOver(el);
      const el = start?.closest('[data-tip]') ?? null;
      if (el && el === clicked) return;
      clicked = null;
      if (el === current) return;
      hide();
      const tip = el?.getAttribute('data-tip')?.trim();
      if (!el || !tip) return;
      current = el;
      timer = setTimeout(() => void show(el, tip), el.hasAttribute('data-tip-now') ? 0 : 450);
    }

    function onDown(e: Event) {
      hide();
      clicked = e.target instanceof Element ? e.target.closest('[data-tip]') : null;
    }

    document.addEventListener('pointerover', onOver, true);
    document.addEventListener('pointerdown', onDown, true);
    document.documentElement.addEventListener('pointerleave', hide);
    return () => {
      hide();
      document.removeEventListener('pointerover', onOver, true);
      document.removeEventListener('pointerdown', onDown, true);
      document.documentElement.removeEventListener('pointerleave', hide);
    };
  });
</script>

{#if text}
  <div
    bind:this={box}
    role="tooltip"
    class="fixed z-[100] max-w-[280px] rounded-md border border-white/15 bg-[#0b0d12] px-2 py-1 text-[10px] leading-snug text-slate-100 shadow-lg pointer-events-none {placed
      ? ''
      : 'invisible'}"
    style="left:{left}px; top:{top}px;"
  >
    {text}
  </div>
{/if}
