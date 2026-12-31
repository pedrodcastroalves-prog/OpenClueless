import { describe, expect, it } from 'vitest';
import { defaultSettings } from '../stores/app.svelte';
import { cloudMode, describePrivacy, localMode } from './privacy';

describe('privacy label', () => {
  it('does not claim to be local while Claude answers', () => {
    const status = describePrivacy(defaultSettings);
    expect(status.local).toBe(false);
    expect(status.label).not.toContain('100%');
    expect(status.detail).toContain('Anthropic Claude');
  });

  it('local mode keeps audio, search and answers here, and can be undone', () => {
    const remote = structuredClone(defaultSettings);
    remote.sttEngine = 'deepgram';
    remote.kbEmbedBackend = 'ollama';
    remote.kbOllamaUrl = 'http://10.0.0.5:11434';
    const local = localMode(remote);
    expect(describePrivacy(local).label).toBe('100% local e privado');
    expect(local.routes.filter((r) => r.enabled).map((r) => r.provider)).toEqual(['ollama']);
    expect(describePrivacy(cloudMode(local)).local).toBe(false);
  });

  it.each([
    ['another machine', { baseUrl: 'http://192.168.1.20:11434' }],
    ['a look-alike host', { baseUrl: 'http://localhost.example.com:11434' }],
    ['an Ollama cloud model', { model: 'gpt-oss:120b-cloud' }],
  ])('is not local with %s', (_name, change) => {
    const s = localMode(defaultSettings);
    s.routes = s.routes.map((r) => (r.provider === 'ollama' ? { ...r, ...change } : r));
    expect(describePrivacy(s).local).toBe(false);
  });

  it('is not local when any enabled fallback is a cloud provider', () => {
    const s = localMode(defaultSettings);
    s.routes = s.routes.map((r) => (r.provider === 'gemini' ? { ...r, enabled: true } : r));
    expect(describePrivacy(s).local).toBe(false);
  });
});
