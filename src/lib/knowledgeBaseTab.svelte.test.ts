import { afterEach, describe, expect, it, vi } from 'vitest';
import { flushSync, mount, unmount } from 'svelte';

const invoke = vi.fn(async (cmd: string) => {
  if (cmd === 'kb_get_state') {
    return {
      enabled: true,
      topK: 4,
      embedBackend: '',
      ollamaUrl: '',
      ollamaModel: '',
      documents: [
        { id: 'd1', fileName: 'precos.md', extension: 'md', addedAt: 1, charCount: 10, chunkCount: 1, contentHash: 'h', truncated: true },
        { id: 'd2', fileName: 'sub/guia.md', extension: 'md', addedAt: 1, charCount: 10, chunkCount: 1, contentHash: 'g', truncated: false, folder: 'C:\\Docs' },
      ],
      folders: ['C:\\Docs'],
      chunkCount: 1,
      embeddingsIndexed: 0,
    };
  }
  if (cmd === 'kb_connect_folder') {
    return { added: 2, updated: 0, removed: 0, duplicates: 0, unreadable: ['mau.pdf'], cloudOnly: 3, overLimit: 0, unavailable: [] };
  }
  return undefined;
});
vi.mock('@tauri-apps/api/core', () => ({ invoke: (...a: [string]) => invoke(...a), Channel: class {} }));
vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn(async () => () => {}) }));

import KnowledgeBaseTab from '../components/KnowledgeBaseTab.svelte';
import { defaultSettings } from '../stores/app.svelte';

describe('KnowledgeBaseTab', () => {
  let instance: ReturnType<typeof mount> | null = null;
  afterEach(() => {
    if (instance) unmount(instance);
    instance = null;
    document.body.innerHTML = '';
  });

  it('lists documents, flags a cut one, and has no native select', async () => {
    const onSave = vi.fn();
    instance = mount(KnowledgeBaseTab, {
      target: document.body,
      props: { settings: structuredClone(defaultSettings), onSave },
    });
    await vi.waitFor(() => expect(document.body.textContent).toContain('precos.md'));
    expect(document.body.textContent).toContain('o fim não foi incluído');
    expect(document.querySelector('select')).toBeNull();

    const toggle = Array.from(document.querySelectorAll('button')).find(
      (b) => b.textContent?.trim() === 'Ligado',
    ) as HTMLButtonElement;
    toggle.click();
    flushSync();
    expect(onSave).toHaveBeenCalledWith(expect.objectContaining({ kbEnabled: false }));
  });

  it('connects a folder, says what was left out, and only lets hand-added files be removed', async () => {
    instance = mount(KnowledgeBaseTab, {
      target: document.body,
      props: { settings: structuredClone(defaultSettings), onSave: vi.fn() },
    });
    await vi.waitFor(() => expect(document.body.textContent).toContain('C:\\Docs'));
    expect(document.querySelectorAll('button[title="Remover"]')).toHaveLength(1);

    const connect = Array.from(document.querySelectorAll('button')).find((b) =>
      b.textContent?.includes('Ligar pasta'),
    ) as HTMLButtonElement;
    connect.click();
    await vi.waitFor(() => expect(document.body.textContent).toContain('Documentos: 2 novos.'));
    expect(document.body.textContent).toContain('3 só na nuvem');
    expect(document.body.textContent).toContain('mau.pdf');
  });

  it('takes OneNote sections as files', async () => {
    instance = mount(KnowledgeBaseTab, {
      target: document.body,
      props: { settings: structuredClone(defaultSettings), onSave: vi.fn() },
    });
    await vi.waitFor(() => expect(document.body.textContent).toContain('C:\\Docs'));
    const input = document.querySelector('input[type="file"]') as HTMLInputElement;
    expect(input.accept.split(',')).toContain('.one');
    expect(document.body.textContent).not.toContain('Ligar OneNote');
  });
});
