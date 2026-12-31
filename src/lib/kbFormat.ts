import type { KbSyncReport } from './types';

// Small formatting helpers for the Knowledge Base tab (pure, unit-testable).

export function formatChars(n: number): string {
  if (!Number.isFinite(n) || n < 0) return '0 caracteres';
  if (n >= 1000) {
    const k = n / 1000;
    return `${k >= 10 ? Math.round(k) : k.toFixed(1)}k caracteres`;
  }
  return `${n} caracteres`;
}

export function formatAddedAt(unixSeconds: number): string {
  if (!unixSeconds) return '—';
  const d = new Date(unixSeconds * 1000);
  if (Number.isNaN(d.getTime())) return '—';
  return d.toLocaleDateString('pt-PT', { year: 'numeric', month: 'short', day: 'numeric' });
}

export function scorePercent(score: number): number {
  if (!Number.isFinite(score)) return 0;
  return Math.max(0, Math.min(100, Math.round(score * 100)));
}

export function preview(text: string, max = 220): string {
  const t = text.replace(/\s+/g, ' ').trim();
  return t.length > max ? `${t.slice(0, max)}…` : t;
}

/** Says in one or two sentences what a folder sync did and what it left out. */
export function describeSync(r: KbSyncReport): { done: string; warning: string | null } {
  const changes = [
    r.added > 0 ? `${r.added} novos` : '',
    r.updated > 0 ? `${r.updated} atualizados` : '',
    r.removed > 0 ? `${r.removed} removidos` : '',
  ].filter(Boolean);
  const left = [
    r.unavailable.length > 0 ? `pasta indisponível: ${r.unavailable.join(', ')}` : '',
    r.cloudOnly > 0 ? `${r.cloudOnly} só na nuvem (descarrega-os no OneDrive)` : '',
    r.unreadable.length > 0 ? `${r.unreadable.length} sem texto legível: ${r.unreadable.slice(0, 3).join(', ')}` : '',
    r.overLimit > 0 ? `${r.overLimit} acima dos limites` : '',
    r.duplicates > 0 ? `${r.duplicates} repetidos` : '',
  ].filter(Boolean);
  return {
    done: changes.length > 0 ? `Documentos: ${changes.join(', ')}.` : 'Nada mudou nas pastas.',
    warning: left.length > 0 ? `Ficou de fora: ${left.join('; ')}.` : null,
  };
}
