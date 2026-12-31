<script lang="ts">
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import { Database, Folder, FolderPlus, Upload, Trash2, Search, RefreshCw, Sparkles, FileText } from 'lucide-svelte';
  import { createHudClient } from '../stores/app.svelte';
  import type { AppSettings, KbStatePayload, KbSearchHit, KbSyncReport } from '../lib/types';
  import DropdownMenu from './DropdownMenu.svelte';
  import { describeSync, formatChars, formatAddedAt, scorePercent, preview } from '../lib/kbFormat';

  interface Props {
    settings: AppSettings;
    onSave: (next: AppSettings) => void;
  }
  let { settings, onSave }: Props = $props();

  const hud = createHudClient();

  let kb = $state<KbStatePayload | null>(null);
  let busy = $state(false);
  let error = $state<string | null>(null);
  let notice = $state<string | null>(null);

  let pasteName = $state('');
  let pasteText = $state('');

  let searchQuery = $state('');
  let searchHits = $state<KbSearchHit[]>([]);
  let searching = $state(false);

  let embedBackend = $state(settings.kbEmbedBackend || '');
  let ollamaUrl = $state(settings.kbOllamaUrl || 'http://localhost:11434');
  let ollamaModel = $state(settings.kbOllamaModel || 'nomic-embed-text');
  let indexing = $state(false);
  let indexProgress = $state<{ done: number; total: number } | null>(null);

  let folderBusy = $state(false);
  let folderProgress = $state<{ done: number; total: number } | null>(null);
  let folderWarning = $state<string | null>(null);

  async function runFolderTask(task: () => Promise<KbSyncReport | null>) {
    folderBusy = true;
    folderProgress = null;
    folderWarning = null;
    error = null;
    notice = null;
    try {
      const report = await task();
      if (report) {
        const text = describeSync(report);
        notice = text.done;
        folderWarning = text.warning;
      }
    } catch (e) {
      error = String(e);
    }
    folderBusy = false;
    try {
      kb = await hud.kbGetState();
    } catch (e) {
      error = String(e);
    }
  }

  async function disconnectFolder(path: string) {
    folderBusy = true;
    error = null;
    folderWarning = null;
    try {
      await hud.kbDisconnectFolder(path);
      notice = 'Pasta desligada. Os ficheiros no PC não foram alterados.';
      kb = await hud.kbGetState();
    } catch (e) {
      error = String(e);
    }
    folderBusy = false;
  }

  async function refresh() {
    try {
      kb = await hud.kbGetState();
      error = null;
    } catch (e) {
      error = String(e);
    }
  }

  onMount(() => {
    void refresh();
    const un = listen<{ done: number; total: number }>('kb:index-progress', (ev) => {
      indexProgress = ev.payload;
    });
    const unFolder = listen<{ done: number; total: number }>('kb:folder-progress', (ev) => {
      folderProgress = ev.payload;
    });
    const unChanged = listen('kb:changed', () => void refresh());
    return () => {
      for (const stop of [un, unFolder, unChanged]) void stop.then((f) => f());
    };
  });

  function toggleEnabled() {
    onSave({ ...settings, kbEnabled: !settings.kbEnabled });
    void refresh();
  }

  async function addFiles(fileList: FileList | null) {
    if (!fileList || fileList.length === 0) return;
    busy = true;
    error = null;
    notice = null;
    let added = 0;
    for (const file of Array.from(fileList)) {
      if (file.size > 20 * 1024 * 1024) {
        error = `${file.name} tem mais de 20 MB.${/\.one$/i.test(file.name) ? ' Usa Ligar pasta, que lê secções até 200 MB.' : ''}`;
        continue;
      }
      try {
        const buf = await file.arrayBuffer();
        const bytes = Array.from(new Uint8Array(buf));
        await hud.kbAddBytes(file.name, bytes);
        added += 1;
      } catch (e) {
        error = `${file.name}: ${String(e)}`;
      }
    }
    busy = false;
    if (added > 0) notice = `Documentos adicionados: ${added}.`;
    await refresh();
  }

  async function addPaste() {
    if (!pasteText.trim()) return;
    busy = true;
    error = null;
    try {
      await hud.kbAddText(pasteName.trim() || 'nota.md', pasteText);
      pasteText = '';
      pasteName = '';
      notice = 'Nota guardada.';
      await refresh();
    } catch (e) {
      error = String(e);
    }
    busy = false;
  }

  async function removeDoc(id: string) {
    busy = true;
    try {
      await hud.kbRemoveDocument(id);
      await refresh();
    } catch (e) {
      error = String(e);
    }
    busy = false;
  }

  async function doSearch() {
    if (!searchQuery.trim()) return;
    searching = true;
    error = null;
    try {
      searchHits = await hud.kbSearch(searchQuery);
    } catch (e) {
      error = String(e);
    }
    searching = false;
  }

  function saveEmbedConfig() {
    onSave({
      ...settings,
      kbEmbedBackend: embedBackend,
      kbOllamaUrl: ollamaUrl,
      kbOllamaModel: ollamaModel,
    });
    notice = 'Definições da pesquisa guardadas.';
  }

  async function indexEmbeddings() {
    indexing = true;
    error = null;
    indexProgress = null;
    try {
      const n = await hud.kbIndexEmbeddings();
      notice = n > 0 ? `Excertos processados: ${n}.` : 'Os documentos já estavam todos processados.';
      await refresh();
    } catch (e) {
      error = String(e);
    }
    indexing = false;
  }
</script>

<div class="space-y-4">
  <!-- Header + enable -->
  <div class="rounded-xl border border-emerald-400/20 bg-emerald-500/[0.04] p-3 flex flex-col gap-2">
    <div class="flex items-center justify-between gap-3">
      <div class="flex items-center gap-2">
        <Database class="w-4 h-4 text-emerald-300" />
        <div>
          <div class="font-medium text-emerald-200">Documentos</div>
          <div class="text-[11px] text-slate-400">
            As respostas usam os excertos dos teus documentos que têm a ver com a pergunta.
          </div>
        </div>
      </div>
      <button
        type="button"
        onclick={toggleEnabled}
        class="rounded-lg px-3 py-1.5 text-[11px] font-medium cursor-pointer border {settings.kbEnabled
          ? 'bg-emerald-500/20 text-emerald-200 border-emerald-400/30'
          : 'bg-white/5 text-slate-300 border-white/10 hover:bg-white/10'}"
      >
        {settings.kbEnabled ? 'Ligado' : 'Desligado'}
      </button>
    </div>
    {#if kb}
      <div class="flex flex-wrap gap-3 text-[11px] text-slate-400">
        <span>{kb.documents.length} documentos</span>
        <span>{kb.chunkCount} excertos</span>
        <span>{kb.embeddingsIndexed} processados por significado</span>
        <span>até {kb.topK} por resposta</span>
      </div>
    {/if}
  </div>

  {#if error}
    <div class="rounded-lg border border-red-400/30 bg-red-500/10 px-3 py-2 text-[11px] text-red-200">{error}</div>
  {/if}
  {#if notice}
    <div class="rounded-lg border border-emerald-400/30 bg-emerald-500/10 px-3 py-2 text-[11px] text-emerald-200">{notice}</div>
  {/if}

  <!-- Connected folders -->
  <div class="rounded-xl border border-white/10 bg-white/[0.03] p-3 space-y-2">
    <div class="flex items-center justify-between gap-3">
      <div>
        <div class="flex items-center gap-2 font-medium text-slate-200">
          <Folder class="w-3.5 h-3.5" /> Pastas do PC
        </div>
        <p class="text-[11px] text-slate-400">
          Lê os documentos da pasta e das subpastas, e atualiza-os quando a app abre. Nunca altera os teus ficheiros.
        </p>
      </div>
      <button
        type="button"
        onclick={() => void runFolderTask(() => hud.kbConnectFolder())}
        disabled={folderBusy}
        class="shrink-0 inline-flex items-center gap-1.5 rounded-lg border border-emerald-400/30 bg-emerald-500/15 px-3 py-1.5 text-[11px] text-emerald-200 cursor-pointer hover:bg-emerald-500/25 disabled:opacity-40"
      >
        <FolderPlus class="w-3.5 h-3.5" /> Ligar pasta
      </button>
    </div>
    {#each kb?.folders ?? [] as path (path)}
      <div class="flex items-center justify-between gap-2 rounded-lg border border-white/5 bg-black/20 px-2.5 py-1.5">
        <div class="min-w-0">
          <div class="truncate text-[11px] font-medium text-slate-200">{path}</div>
          <div class="text-[10px] text-slate-500">
            {kb?.documents.filter((d) => d.folder === path).length ?? 0} documentos
          </div>
        </div>
        <div class="flex items-center gap-2 shrink-0">
          <button
            type="button"
            onclick={() => void runFolderTask(() => hud.kbSyncFolders())}
            disabled={folderBusy}
            class="text-slate-400 hover:text-emerald-200 cursor-pointer disabled:opacity-40"
            title="Procurar alterações agora"
          >
            <RefreshCw class="w-3.5 h-3.5 {folderBusy ? 'animate-spin' : ''}" />
          </button>
          <button
            type="button"
            onclick={() => void disconnectFolder(path)}
            disabled={folderBusy}
            class="text-slate-500 hover:text-red-300 cursor-pointer disabled:opacity-40"
            title="Desligar pasta (não apaga ficheiros)"
          >
            <Trash2 class="w-3.5 h-3.5" />
          </button>
        </div>
      </div>
    {/each}
    {#if folderBusy && folderProgress}
      <div class="text-[10px] text-slate-400">A ler {folderProgress.done} de {folderProgress.total}…</div>
    {/if}
    {#if folderWarning}
      <div class="text-[10px] text-amber-200 break-words">{folderWarning}</div>
    {/if}
    <p class="text-[10px] text-slate-500">
      PDF, DOCX, DOC, OneNote (.one), TXT, MD e CSV, até 500 por pasta. Código, registos e ficheiros ocultos são ignorados.
    </p>
    <p class="text-[10px] text-slate-500">
      Do OneNote, secções com palavra-passe e escrita à mão não são lidas.
    </p>
  </div>

  <!-- Add documents -->
  <div class="rounded-xl border border-white/10 bg-white/[0.03] p-3 space-y-2">
    <div class="flex items-center gap-2 font-medium text-slate-200">
      <Upload class="w-3.5 h-3.5" /> Adicionar documentos
    </div>
    <p class="text-[11px] text-slate-400">
      PDF, DOCX, DOC, secções do OneNote (.one), TXT, MD e ficheiros de código, até 20 MB. São lidos e guardados no teu PC. Só os excertos usados numa resposta vão para a IA que escolheste.
    </p>
    <label class="inline-flex items-center gap-2 rounded-lg border border-white/10 bg-white/5 px-3 py-2 text-[11px] text-slate-200 cursor-pointer hover:bg-white/10">
      <Upload class="w-3.5 h-3.5" />
      {busy ? 'A processar…' : 'Escolher ficheiros'}
      <input
        type="file"
        multiple
        accept=".pdf,.docx,.doc,.one,.txt,.md,.markdown,.json,.csv,.log,.rtf,.rs,.py,.ts,.js,.tsx,.jsx,.go,.java,.sql,.yaml,.yml,.toml,.sh"
        class="hidden"
        onchange={(e) => addFiles((e.currentTarget as HTMLInputElement).files)}
      />
    </label>

    <div class="pt-1 space-y-1.5">
      <div class="text-[11px] font-medium text-slate-300">…ou cola uma nota</div>
      <input
        type="text"
        placeholder="Nome (ex.: precos.md)"
        bind:value={pasteName}
        class="w-full rounded-lg border border-white/10 bg-black/30 px-2.5 py-1.5 text-[11px] text-slate-200 placeholder:text-slate-500"
      />
      <textarea
        placeholder="Preços, procedimentos, contactos, decisões…"
        bind:value={pasteText}
        rows="3"
        class="w-full rounded-lg border border-white/10 bg-black/30 px-2.5 py-1.5 text-[11px] text-slate-200 placeholder:text-slate-500 hud-scroll"
      ></textarea>
      <button
        type="button"
        onclick={addPaste}
        disabled={busy || !pasteText.trim()}
        class="rounded-lg border border-white/10 bg-white/5 px-3 py-1.5 text-[11px] text-slate-200 cursor-pointer hover:bg-white/10 disabled:opacity-40"
      >
        Guardar nota
      </button>
    </div>
  </div>

  <!-- Document list -->
  <div class="rounded-xl border border-white/10 bg-white/[0.03] p-3 space-y-2">
    <div class="flex items-center justify-between">
      <div class="flex items-center gap-2 font-medium text-slate-200">
        <FileText class="w-3.5 h-3.5" /> Os teus documentos
      </div>
      <button type="button" onclick={refresh} class="text-slate-400 hover:text-slate-100 cursor-pointer" title="Atualizar">
        <RefreshCw class="w-3.5 h-3.5" />
      </button>
    </div>
    {#if kb && kb.documents.length > 0}
      <div class="space-y-1.5 max-h-64 overflow-y-auto hud-scroll">
        {#each kb.documents as doc (doc.id)}
          <div class="flex items-center justify-between gap-2 rounded-lg border border-white/5 bg-black/20 px-2.5 py-1.5">
            <div class="min-w-0">
              <div class="truncate text-[11px] font-medium text-slate-200">{doc.fileName}</div>
              <div class="text-[10px] text-slate-500">
                {doc.chunkCount} excertos · {formatChars(doc.charCount)} · {formatAddedAt(doc.addedAt)}
                {#if doc.truncated}<span class="text-amber-300"> · demasiado longo: o fim não foi incluído</span>{/if}
              </div>
            </div>
            {#if doc.folder}
              <Folder class="shrink-0 w-3.5 h-3.5 text-slate-600" />
            {:else}
            <button
              type="button"
              onclick={() => removeDoc(doc.id)}
              disabled={busy}
              class="shrink-0 text-slate-500 hover:text-red-300 cursor-pointer disabled:opacity-40"
              title="Remover"
            >
              <Trash2 class="w-3.5 h-3.5" />
            </button>
            {/if}
          </div>
        {/each}
      </div>
    {:else}
      <div class="text-[11px] text-slate-500">Ainda não há documentos. Escolhe ficheiros ou cola uma nota.</div>
    {/if}
  </div>

  <!-- Test search -->
  <div class="rounded-xl border border-white/10 bg-white/[0.03] p-3 space-y-2">
    <div class="flex items-center gap-2 font-medium text-slate-200">
      <Search class="w-3.5 h-3.5" /> Testar a pesquisa
    </div>
    <div class="flex gap-2">
      <input
        type="text"
        placeholder="ex.: qual é o prazo de resposta do suporte?"
        bind:value={searchQuery}
        onkeydown={(e) => { if (e.key === 'Enter') void doSearch(); }}
        class="flex-1 rounded-lg border border-white/10 bg-black/30 px-2.5 py-1.5 text-[11px] text-slate-200 placeholder:text-slate-500"
      />
      <button
        type="button"
        onclick={doSearch}
        disabled={searching || !searchQuery.trim()}
        class="rounded-lg border border-white/10 bg-white/5 px-3 py-1.5 text-[11px] text-slate-200 cursor-pointer hover:bg-white/10 disabled:opacity-40"
      >
        {searching ? '…' : 'Procurar'}
      </button>
    </div>
    {#if searchHits.length > 0}
      <div class="space-y-1.5">
        {#each searchHits as hit, i (i)}
          <div class="rounded-lg border border-white/5 bg-black/20 px-2.5 py-1.5">
            <div class="flex items-center justify-between text-[10px] text-slate-500">
              <span>{hit.docName} · excerto {hit.ordinal}</span>
              <span class="text-emerald-300/80">{scorePercent(hit.score)}%</span>
            </div>
            <div class="text-[11px] text-slate-300">{preview(hit.text)}</div>
          </div>
        {/each}
      </div>
    {/if}
  </div>

  <!-- Embeddings (optional) -->
  <div class="rounded-xl border border-white/10 bg-white/[0.03] p-3 space-y-2">
    <div class="flex items-center gap-2 font-medium text-slate-200">
      <Sparkles class="w-3.5 h-3.5" /> Pesquisa por significado (opcional)
    </div>
    <p class="text-[11px] text-slate-400">
      A pesquisa por palavras já funciona sem configurar nada. Para encontrar também por significado, instala o
      <span class="text-slate-300">Ollama</span> com um modelo próprio (ex.: <code>nomic-embed-text</code>) e processa os documentos em baixo.
    </p>
    <div class="grid grid-cols-2 gap-2">
      <div class="text-[10px] text-slate-500 space-y-1">
        <span>Tipo de pesquisa</span>
        <DropdownMenu
          value={embedBackend}
          options={[
            { id: '', label: 'Só por palavras' },
            { id: 'ollama', label: 'Palavras e significado (Ollama)' },
          ]}
          onSelect={(id) => (embedBackend = id)}
        />
      </div>
      <label class="text-[10px] text-slate-500 space-y-1">
        <span>Modelo</span>
        <input type="text" bind:value={ollamaModel} class="w-full rounded-lg border border-white/10 bg-black/30 px-2 py-1.5 text-[11px] text-slate-200" />
      </label>
    </div>
    <label class="text-[10px] text-slate-500 space-y-1 block">
      <span>Endereço do Ollama</span>
      <input type="text" bind:value={ollamaUrl} class="w-full rounded-lg border border-white/10 bg-black/30 px-2 py-1.5 text-[11px] text-slate-200" />
    </label>
    <div class="flex items-center gap-2">
      <button type="button" onclick={saveEmbedConfig} class="rounded-lg border border-white/10 bg-white/5 px-3 py-1.5 text-[11px] text-slate-200 cursor-pointer hover:bg-white/10">
        Guardar
      </button>
      <button
        type="button"
        onclick={indexEmbeddings}
        disabled={indexing || embedBackend !== 'ollama'}
        class="rounded-lg border border-emerald-400/30 bg-emerald-500/15 px-3 py-1.5 text-[11px] text-emerald-200 cursor-pointer hover:bg-emerald-500/25 disabled:opacity-40"
      >
        {indexing ? 'A processar…' : 'Processar documentos'}
      </button>
      {#if indexProgress}
        <span class="text-[10px] text-slate-500">{indexProgress.done}/{indexProgress.total}</span>
      {/if}
    </div>
  </div>

  <p class="text-[10px] text-slate-500">
    Privacidade: os documentos ficam neste PC. Só os excertos relevantes vão para a IA que escolheste. És responsável pelo consentimento dos participantes e pelas regras da tua empresa ao transcrever chamadas.
  </p>
</div>
