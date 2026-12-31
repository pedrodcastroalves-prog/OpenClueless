<script lang="ts">
  import { Ghost } from 'lucide-svelte';

  interface Props {
    /** True when the windows are hidden from screen share. */
    hidden: boolean;
  }
  let { hidden }: Props = $props();

  // Only the ghost shows; its color gives the state and the text appears on hover.
  let expanded = $state(false);
  const label = $derived(hidden ? 'Invisível na partilha' : 'Visível na partilha');
</script>

<button
  type="button"
  aria-label={label}
  aria-expanded={expanded}
  data-hidden={hidden}
  onmouseenter={() => (expanded = true)}
  onmouseleave={() => (expanded = false)}
  onfocus={(e) => (expanded = e.currentTarget.matches(':focus-visible'))}
  onblur={() => (expanded = false)}
  class="inline-flex items-center rounded-full border px-1.5 py-1 cursor-pointer shrink-0 transition-colors {hidden
    ? 'border-violet-400/40 bg-violet-500/20 text-violet-300'
    : 'border-rose-400/40 bg-rose-500/20 text-rose-300'}"
>
  <Ghost class="w-3.5 h-3.5 shrink-0 {hidden ? 'drop-shadow-[0_0_5px_rgba(167,139,250,0.85)]' : ''}" />
  <span
    class="overflow-hidden whitespace-nowrap text-[10px] font-medium transition-all duration-300 {expanded
      ? 'max-w-[150px] opacity-100 pl-1.5 pr-0.5'
      : 'max-w-0 opacity-0'}">{label}</span
  >
</button>
