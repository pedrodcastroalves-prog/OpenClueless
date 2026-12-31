import { describe, expect, it } from 'vitest';
import { formatChars, formatAddedAt, scorePercent, preview } from './kbFormat';

describe('kbFormat', () => {
  it('formats char counts', () => {
    expect(formatChars(0)).toBe('0 caracteres');
    expect(formatChars(950)).toBe('950 caracteres');
    expect(formatChars(1200)).toBe('1.2k caracteres');
    expect(formatChars(15000)).toBe('15k caracteres');
    expect(formatChars(-5)).toBe('0 caracteres');
  });

  it('formats added-at dates and handles empty', () => {
    expect(formatAddedAt(0)).toBe('—');
    expect(formatAddedAt(1700000000)).toMatch(/2023/);
  });

  it('clamps score to a percentage', () => {
    expect(scorePercent(0.876)).toBe(88);
    expect(scorePercent(1.5)).toBe(100);
    expect(scorePercent(-1)).toBe(0);
    expect(scorePercent(NaN)).toBe(0);
  });

  it('collapses whitespace and truncates previews', () => {
    expect(preview('a   b\n c')).toBe('a b c');
    const long = 'x'.repeat(300);
    expect(preview(long, 220).length).toBe(221); // 220 + ellipsis
    expect(preview(long, 220).endsWith('…')).toBe(true);
  });
});
