<script lang="ts">
  import { onDestroy, type Snippet } from 'svelte';

  interface Props {
    /** Text that slides out on hover. */
    label: string;
    /** Full name for screen readers, when the label is short. */
    ariaLabel?: string;
    /** When set, the first click only shows this text and the second one acts. */
    confirmLabel?: string;
    tone?: 'neutral' | 'danger';
    onclick: () => void;
    icon: Snippet;
  }
  let { label, ariaLabel = label, confirmLabel, tone = 'neutral', onclick, icon }: Props = $props();

  /** A double click must not count as "ask" and "confirm". */
  const MIN_GAP_MS = 400;
  const ARMED_MS = 4000;

  let expanded = $state(false);
  let armed = $state(false);
  let armedAt = 0;
  let timer: ReturnType<typeof setTimeout> | undefined;

  function disarm() {
    clearTimeout(timer);
    armed = false;
  }

  function handleClick() {
    if (!confirmLabel) return onclick();
    if (!armed) {
      armed = true;
      armedAt = Date.now();
      timer = setTimeout(disarm, ARMED_MS);
      return;
    }
    if (Date.now() - armedAt < MIN_GAP_MS) return;
    disarm();
    onclick();
  }

  onDestroy(() => clearTimeout(timer));
</script>

<button
  type="button"
  aria-label={armed ? confirmLabel : ariaLabel}
  data-expanded={expanded || armed}
  data-armed={armed}
  onmouseenter={() => (expanded = true)}
  onmouseleave={() => {
    expanded = false;
    disarm();
  }}
  onfocus={(e) => (expanded = e.currentTarget.matches(':focus-visible'))}
  onblur={() => {
    expanded = false;
    disarm();
  }}
  onclick={handleClick}
  class="inline-flex items-center rounded-lg px-1.5 py-1.5 transition-colors cursor-pointer shrink-0 {armed
    ? 'bg-amber-500/30 hover:bg-amber-500/40 text-amber-100'
    : tone === 'danger'
      ? 'bg-rose-500/20 hover:bg-rose-500/35 text-rose-200'
      : 'bg-white/10 hover:bg-white/20 text-slate-200'}"
>
  {@render icon()}
  <span
    aria-live="polite"
    class="overflow-hidden whitespace-nowrap text-[10px] leading-[14px] font-medium transition-all duration-300 {expanded ||
    armed
      ? 'max-w-[170px] opacity-100 pl-1.5 pr-0.5'
      : 'max-w-0 opacity-0'}">{armed ? confirmLabel : label}</span
  >
</button>
