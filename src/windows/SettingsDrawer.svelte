<script lang="ts">
  import { untrack } from 'svelte';
  import {
    Database,
    BookOpen,
    Check,
    Cpu,
    Download,
    Eye,
    FileText,
    Ghost,
    Info,
    Keyboard,
    Mic,
    Pause,
    Play,
    Power,
    RefreshCw,
    RotateCcw,
    ShieldCheck,
    Sparkles,
    Trash2,
    Upload,
    X,
  } from 'lucide-svelte';
  import { version as packageVersion } from '../../package.json';
  import GhostBadge from '../components/GhostBadge.svelte';
  import HoverLabelButton from '../components/HoverLabelButton.svelte';
  import DropdownMenu from '../components/DropdownMenu.svelte';
  import ModelPicker from '../components/ModelPicker.svelte';
  import KnowledgeBaseTab from '../components/KnowledgeBaseTab.svelte';
  import { clonePlain } from '../lib/clone';
  import { cloudMode, describePrivacy, localMode } from '../lib/privacy';
  import { handleDragRegionMouseDown } from '../lib/drag';
  import { getGlobalShortcutsForOs, getOsLabels, type MacosPermissionsStatus } from '../lib/platform';
  import {
    BUILTIN_SKILLS,
    MEETING_SKILLS,
    CODING_LANGUAGES,
    PROVIDER_PRESETS,
  } from '../lib/catalog';
  import type {
    AppSettings,
    AppUpdateState,
    AttachedDocument,
    CandidateProfile,
    LlmProviderId,
    LogEntry,
    ModelDownloadProgress,
    ParsedDocument,
    ProviderRoute,
    ResponseSpeedMode,
    RouteTestReport,
    StealthStatus,
    WhisperModelId,
    WhisperModelSpec,
  } from '../lib/types';

  interface Props {
    platformOs?: string;
    /** Shows the coding and interview options that meetings do not need. */
    codingTools?: boolean;
    macosPermissions?: MacosPermissionsStatus | null;
    settings: AppSettings;
    stealth: StealthStatus;
    apiKeysConfigured: Record<string, boolean>;
    whisperModels: WhisperModelSpec[];
    downloadProgress: ModelDownloadProgress | null;
    profile: CandidateProfile;
    updateState?: AppUpdateState | null;
    requestedTab?: { tab: 'about'; tick: number } | null;
    logs?: LogEntry[];
    fileDragActive?: boolean;
    dropFeedback?: string | null;
    onRequestMacosPermission?: (kind: 'screen' | 'accessibility' | 'microphone') => void;
    onRefreshMacosPermissions?: () => void;
    onSave: (next: AppSettings) => void;
    onSaveKey: (provider: string, key: string) => void;
    onVerifyKey?: (provider: LlmProviderId, key?: string, baseUrl?: string) => Promise<string>;
    onDownloadWhisper: (modelId: WhisperModelId) => void;
    onPauseDownload?: () => void;
    onResumeDownload?: () => void;
    onCancelDownload?: () => void;
    onCheckForUpdate?: () => void;
    onInstallUpdate?: () => void;
    onCancelUpdate?: () => void;
    /** Model ids that the provider lists; throws with the reason on failure. */
    onListModels?: (provider: LlmProviderId, key?: string, baseUrl?: string) => Promise<string[]>;
    onListLiveModels?: (apiKey?: string) => Promise<string[]>;
    onRefreshLogs?: () => void;
    onClearLogs?: () => void;
    onCopyText?: (text: string) => void;
    onOpenUrl?: (url: string) => void;
    /** Sends one short prompt through a route; throws with the reason on failure. */
    onTestRoute?: (route: ProviderRoute, key?: string) => Promise<RouteTestReport>;
    onSaveProfile: (profile: CandidateProfile) => void;
    onParseDocumentFile?: (file: File) => Promise<ParsedDocument>;
    onDistillProfile?: (profile: CandidateProfile) => Promise<string>;
    onResetDefaults?: () => void;
    onRestartOnboarding?: () => void;
    onClose: () => void;
    onQuit: () => void;
  }

  let {
    platformOs = 'windows',
    codingTools = false,
    macosPermissions = null,
    settings,
    stealth,
    apiKeysConfigured,
    whisperModels,
    downloadProgress,
    profile,
    updateState = null,
    requestedTab = null,
    logs = [],
    fileDragActive = false,
    dropFeedback = null,
    onRequestMacosPermission,
    onRefreshMacosPermissions,
    onSave,
    onSaveKey,
    onVerifyKey,
    onDownloadWhisper,
    onPauseDownload,
    onResumeDownload,
    onCancelDownload,
    onCheckForUpdate,
    onInstallUpdate,
    onCancelUpdate,
    onListModels,
    onListLiveModels,
    onRefreshLogs,
    onClearLogs,
    onCopyText,
    onOpenUrl,
    onTestRoute,
    onSaveProfile,
    onParseDocumentFile,
    onDistillProfile,
    onResetDefaults,
    onRestartOnboarding,
    onClose,
    onQuit,
  }: Props = $props();

  let activeTab = $state<'models' | 'kb' | 'voice' | 'skills' | 'stealth' | 'logs' | 'about'>('models');
  const osLabels = $derived(getOsLabels(platformOs));
  const osShortcuts = $derived(getGlobalShortcutsForOs(platformOs));
  let logFilter = $state<'ALL' | 'ERROR' | 'WARN' | 'INFO'>('ALL');
  let openInfoKey = $state<string | null>(null);
  let resetBanner = $state<string | null>(null);
  let draft = $state<AppSettings>(untrack(() => clonePlain(settings)));

  function handleResetDefaults() {
    onResetDefaults?.();
    resetBanner = 'Definições repostas. As chaves da API foram mantidas.';
    setTimeout(() => {
      resetBanner = null;
    }, 3500);
  }

  function toggleInfo(key: string) {
    openInfoKey = openInfoKey === key ? null : key;
  }
  let profileDraft = $state<CandidateProfile>(untrack(() => clonePlain(profile)));
  let profileStatus = $state<string | null>(null);
  let profileStatusError = $state(false);
  let profileStatusTimer: ReturnType<typeof setTimeout> | null = null;
  let distillingProfile = $state(false);
  let resumeFileInput = $state<HTMLInputElement | null>(null);
  let extraFileInputs = $state<Record<number, HTMLInputElement | null>>({});
  let keyInputs = $state<Record<string, string>>({});
  let keyStatus = $state<string | null>(null);
  let keyStatusError = $state(false);
  let verifyingProvider = $state<string | null>(null);
  let routeTests = $state<Record<string, { ok: boolean; text: string }>>({});
  let lastSettingsJson = '';
  let lastProfileJson = '';
  let lastTabTick = 0;

  $effect(() => {
    if (requestedTab && requestedTab.tick !== lastTabTick) {
      lastTabTick = requestedTab.tick;
      activeTab = requestedTab.tab;
    }
  });

  function normalizeRoutes(routes: AppSettings['routes']): AppSettings['routes'] {
    const out = clonePlain(routes);
    for (const preset of PROVIDER_PRESETS) {
      if (!out.some((r) => r.provider === preset.id)) {
        out.push({
          provider: preset.id,
          model: preset.defaultModel,
          baseUrl: preset.defaultBaseUrl,
          enabled: false,
        });
      }
    }
    return out;
  }

  $effect(() => {
    const incoming = JSON.stringify(settings);
    if (incoming !== lastSettingsJson) {
      lastSettingsJson = incoming;
      const cloned = clonePlain(settings);
      cloned.routes = normalizeRoutes(cloned.routes);
      draft = cloned;
    }
  });

  $effect(() => {
    const incomingProfile = JSON.stringify(profile);
    if (incomingProfile !== lastProfileJson) {
      lastProfileJson = incomingProfile;
      profileDraft = clonePlain(profile);
    }
  });

  function setProfileNotice(msg: string, isError = false) {
    profileStatusError = isError;
    profileStatus = msg;
    if (profileStatusTimer) clearTimeout(profileStatusTimer);
    profileStatusTimer = setTimeout(() => {
      profileStatus = null;
    }, 4000);
  }

  async function parseAttachedFile(file: File): Promise<ParsedDocument> {
    if (file.size > 20 * 1024 * 1024) {
      throw new Error(`${file.name} tem mais de 20 MB`);
    }
    if (onParseDocumentFile) {
      return onParseDocumentFile(file);
    }
    const text = await file.text();
    const trimmed = text.trim();
    const words = trimmed ? trimmed.split(/\s+/).length : 0;
    const ext = file.name.split('.').pop()?.toLowerCase() ?? 'txt';
    return {
      fileName: file.name,
      extension: ext,
      text: trimmed,
      wordCount: words,
      truncated: false,
    };
  }

  async function handleResumeFilePick(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = '';
    if (!file) return;
    try {
      const parsed = await parseAttachedFile(file);
      const next: CandidateProfile = {
        ...clonePlain(profileDraft),
        resumeSummary: parsed.text,
        resumeFileName: parsed.fileName,
      };
      profileDraft = next;
      onSaveProfile(next);
      setProfileNotice(`${parsed.fileName} anexado (${parsed.wordCount} palavras)`);
    } catch (err) {
      setProfileNotice(err instanceof Error ? err.message : String(err), true);
    }
  }

  function addExtraDocSlot() {
    const existing = clonePlain(profileDraft.extraDocs ?? []);
    if (existing.length >= 2) return;
    existing.push({
      id: `doc-${Date.now()}-${existing.length + 1}`,
      label: existing.length === 0 ? 'Contexto do projeto' : 'Referência adicional',
      fileName: '',
      content: '',
    });
    profileDraft = { ...clonePlain(profileDraft), extraDocs: existing };
  }

  function removeExtraDocSlot(idx: number) {
    const nextDocs = clonePlain(profileDraft.extraDocs ?? []).filter((_, i) => i !== idx);
    const next: CandidateProfile = { ...clonePlain(profileDraft), extraDocs: nextDocs };
    profileDraft = next;
    onSaveProfile(next);
  }

  async function handleExtraDocFilePick(idx: number, e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = '';
    if (!file) return;
    try {
      const parsed = await parseAttachedFile(file);
      const docs = clonePlain(profileDraft.extraDocs ?? []);
      const baseDoc: AttachedDocument = docs[idx] ?? {
        id: `doc-${Date.now()}-${idx + 1}`,
        label: parsed.fileName.replace(/\.[^.]+$/, ''),
        fileName: parsed.fileName,
        content: parsed.text,
      };
      docs[idx] = {
        ...baseDoc,
        label: baseDoc.label.trim() || parsed.fileName.replace(/\.[^.]+$/, ''),
        fileName: parsed.fileName,
        content: parsed.text,
      };
      const next: CandidateProfile = { ...clonePlain(profileDraft), extraDocs: docs };
      profileDraft = next;
      onSaveProfile(next);
      setProfileNotice(`${parsed.fileName} anexado (${parsed.wordCount} palavras)`);
    } catch (err) {
      setProfileNotice(err instanceof Error ? err.message : String(err), true);
    }
  }

  async function handleDistillProfile() {
    if (!onDistillProfile) return;
    distillingProfile = true;
    try {
      const brief = await onDistillProfile(clonePlain(profileDraft));
      const next: CandidateProfile = {
        ...clonePlain(profileDraft),
        distilledBrief: brief,
      };
      profileDraft = next;
      onSaveProfile(next);
      setProfileNotice('Resumo gerado e guardado');
    } catch (err) {
      setProfileNotice(err instanceof Error ? err.message : String(err), true);
    } finally {
      distillingProfile = false;
    }
  }

  function saveKeyInput(provider: string, label: string) {
    const raw = (keyInputs[provider] ?? '').trim();
    if (!raw) {
      keyStatusError = true;
      keyStatus = `Escreve a chave (${label}) antes de guardar`;
      return;
    }
    onSaveKey(provider, raw);
    keyInputs[provider] = '';
    keyStatusError = false;
    keyStatus = `Chave guardada (${label}) em ${osLabels.credStore}`;
    setTimeout(() => {
      keyStatus = null;
    }, 3200);
  }

  async function testKeyInput(provider: LlmProviderId, label: string, baseUrl?: string) {
    if (!onVerifyKey) return;
    verifyingProvider = provider;
    keyStatusError = false;
    keyStatus = `A testar ${label}...`;
    const typed = (keyInputs[provider] ?? '').trim() || undefined;
    let verified = false;
    try {
      const okMsg = await onVerifyKey(provider, typed, baseUrl);
      verified = true;
      if (typed) {
        onSaveKey(provider, typed);
        keyInputs[provider] = '';
      }
      keyStatusError = false;
      keyStatus = okMsg;
    } catch (err) {
      keyStatusError = true;
      keyStatus = `${label}: ${err instanceof Error ? err.message : String(err)}`;
    }
    try {
      const routeOk = await testRoute(provider, typed);
      if (!verified && routeOk && typed) {
        onSaveKey(provider, typed);
        keyInputs[provider] = '';
        keyStatusError = false;
        keyStatus = `${label}: testado e chave guardada`;
      }
    } finally {
      verifyingProvider = null;
    }
  }

  /**
   * A key check only reads the model list. One short prompt with the route's model shows the
   * real chat result: no credits, a retired model, or a Base URL that is not a chat API.
   */
  async function testRoute(provider: LlmProviderId, typedKey?: string): Promise<boolean> {
    const route = draft.routes.find((r) => r.provider === provider);
    if (!route || !onTestRoute) return false;
    routeTests[provider] = { ok: true, text: `A enviar um pedido curto a ${route.model}...` };
    try {
      const report = await onTestRoute(clonePlain(route), typedKey);
      const seconds = (report.elapsedMs / 1000).toFixed(1);
      routeTests[provider] = {
        ok: true,
        text: `Funciona: ${route.model} respondeu "${report.reply}" em ${seconds} s`,
      };
      return true;
    } catch (err) {
      routeTests[provider] = {
        ok: false,
        text: `Falhou: ${err instanceof Error ? err.message : String(err)}`,
      };
      return false;
    }
  }

  const filteredLogs = $derived(
    logFilter === 'ALL' ? logs : logs.filter((entry) => entry.level === logFilter)
  );

  const privacy = $derived(describePrivacy(draft));

  function commit(next: AppSettings) {
    draft = next;
    lastSettingsJson = JSON.stringify(next);
    onSave(clonePlain(next));
  }
</script>

<svelte:window
  onkeydown={(e) => {
    if (e.defaultPrevented) return;
    if (e.key === 'Escape') {
      e.preventDefault();
      onClose();
    }
  }}
/>

<div class="w-full h-full p-2">
  <div
    class="hud-surface w-full h-full rounded-2xl flex flex-col overflow-hidden text-slate-100 {draft.stealth.opaqueMode ? 'opaque-mode' : ''} {fileDragActive ? 'ring-1 ring-emerald-400/75' : ''}"
  >
    <!-- Header -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
      onmousedown={handleDragRegionMouseDown}
      class="px-4 py-3 border-b border-white/10 bg-white/[0.03] flex items-center justify-between select-none cursor-grab active:cursor-grabbing shrink-0"
    >
      <div class="flex items-center gap-2 min-w-0">
        <h1 class="text-xs font-semibold tracking-wide uppercase text-slate-200 pointer-events-none shrink-0">
          Definições
        </h1>
        <GhostBadge hidden={stealth.captureExcluded} />
      </div>

      <div class="flex items-center gap-1.5">
        {#if updateState?.status === 'available' && onInstallUpdate}
          <button
            type="button"
            onclick={() => onInstallUpdate?.()}
            class="inline-flex items-center gap-1 rounded-lg bg-emerald-500/20 hover:bg-emerald-500/30 border border-emerald-400/35 px-2 py-1 text-[10px] font-medium text-emerald-100 transition-colors cursor-pointer"
            title="Nova versão: clica para descarregar, instalar e reiniciar"
          >
            <Download class="w-3 h-3 text-emerald-300" />
            <span>Instalar v{updateState.availableVersion}</span>
          </button>
        {:else if updateState?.status === 'downloading'}
          <div class="inline-flex items-center gap-1 rounded-lg bg-emerald-500/15 border border-emerald-400/30 px-2 py-1 text-[10px] font-mono text-emerald-200">
            <span>A atualizar {updateState.percent}%</span>
            {#if updateState.canCancel && onCancelUpdate}
              <button
                type="button"
                onclick={() => onCancelUpdate?.()}
                class="rounded p-0.5 hover:bg-white/15 text-slate-300 hover:text-white cursor-pointer"
                title="Cancelar a atualização"
              >
                <X class="w-3 h-3" />
              </button>
            {/if}
          </div>
        {:else if updateState?.status === 'installing'}
          <span class="inline-flex items-center rounded-lg bg-emerald-500/15 border border-emerald-400/30 px-2 py-1 text-[10px] font-mono text-emerald-200 shrink-0">
            A instalar...
          </span>
        {:else if onCheckForUpdate}
          <button
            type="button"
            disabled={updateState?.status === 'checking'}
            onclick={() => onCheckForUpdate?.()}
            class="inline-flex items-center gap-1 rounded-lg bg-white/10 hover:bg-white/20 disabled:opacity-50 px-2 py-1 text-[10px] font-medium text-slate-200 transition-colors cursor-pointer disabled:cursor-not-allowed shrink-0"
            title={updateState?.status === 'error'
              ? (updateState.error ?? 'Update check failed. Click to retry')
              : updateState?.status === 'up_to_date'
                ? `On latest version (v${updateState.currentVersion}). Click to check again`
                : 'Check for the latest OpenCluely version'}
          >
            <RefreshCw class="w-3 h-3 {updateState?.status === 'checking' ? 'animate-spin' : ''}" />
            <span>
              {#if updateState?.status === 'checking'}
                A verificar...
              {:else if updateState?.status === 'up_to_date'}
                Atualizado
              {:else}
                Procurar atualizações
              {/if}
            </span>
          </button>
        {/if}
        {#if onResetDefaults}
          <HoverLabelButton label="Repor definições" confirmLabel="Carrega outra vez para repor" onclick={handleResetDefaults}>
            {#snippet icon()}<RotateCcw class="w-3.5 h-3.5 shrink-0" />{/snippet}
          </HoverLabelButton>
        {/if}
        <HoverLabelButton label="Sair" ariaLabel="Sair do OpenClueless" confirmLabel="Carrega outra vez para sair" tone="danger" onclick={onQuit}>
          {#snippet icon()}<Power class="w-3.5 h-3.5 shrink-0" />{/snippet}
        </HoverLabelButton>
        <button
          type="button"
          onclick={onClose}
          class="rounded-lg p-1 text-slate-400 hover:bg-white/10 hover:text-white transition-colors cursor-pointer"
        >
          <X class="w-4 h-4" />
        </button>
      </div>
    </div>

    {#if resetBanner}
      <div class="px-4 py-1.5 bg-emerald-500/15 border-b border-emerald-400/30 text-[11px] text-emerald-200 flex items-center justify-between shrink-0">
        <span>{resetBanner}</span>
      </div>
    {:else if updateState?.status === 'error' && updateState.error && activeTab !== 'about'}
      <div class="px-4 py-1.5 bg-amber-500/10 border-b border-amber-400/25 text-[11px] text-amber-200 flex items-center justify-between gap-2 shrink-0">
        <span class="truncate" title={updateState.error}>{updateState.error}</span>
        <button
          type="button"
          onclick={() => (activeTab = 'about')}
          class="shrink-0 rounded bg-white/10 hover:bg-white/20 px-2 py-0.5 text-[10px] font-medium text-white cursor-pointer"
        >
          Sobre
        </button>
      </div>
    {/if}

    {#if fileDragActive}
      <div class="px-4 py-1.5 bg-emerald-500/15 border-b border-emerald-400/30 text-[11px] font-medium text-emerald-200 shrink-0">
        Larga o ficheiro .txt ou .md para o juntar ao teu perfil
      </div>
    {:else if dropFeedback}
      <div class="px-4 py-1.5 bg-emerald-500/10 border-b border-emerald-400/20 text-[11px] text-emerald-200 shrink-0">
        {dropFeedback}
      </div>
    {/if}

    <!-- Navigation Pills -->
    <div class="px-4 py-2 border-b border-white/10 flex items-center gap-1 overflow-x-auto shrink-0">
      {#each [
        { id: 'models', label: 'Modelos de IA', icon: Cpu },
        { id: 'kb', label: 'Documentos', icon: Database },
        { id: 'voice', label: 'Áudio', icon: Mic },
        { id: 'skills', label: 'Perfil', icon: Keyboard },
        { id: 'stealth', label: 'Privacidade', icon: ShieldCheck },
        { id: 'logs', label: 'Guia e registos', icon: BookOpen },
        { id: 'about', label: 'Sobre', icon: Sparkles },
      ] as tab (tab.id)}
        {@const Icon = tab.icon}
        <button
          type="button"
          onclick={() => {
            activeTab = tab.id as typeof activeTab;
            if (tab.id === 'logs') onRefreshLogs?.();
          }}
          class="inline-flex items-center gap-1.5 rounded-lg px-2.5 py-1.5 text-[11px] font-medium transition-colors cursor-pointer shrink-0 {activeTab === tab.id
            ? 'bg-emerald-500/20 text-emerald-200 border border-emerald-400/30'
            : 'text-slate-400 hover:text-slate-100 hover:bg-white/5'}"
        >
          <Icon class="w-3.5 h-3.5" />
          {tab.label}
        </button>
      {/each}
    </div>

    <!-- Body -->
    <div class="flex-1 overflow-y-auto hud-scroll p-4 space-y-4 text-xs">
      {#if activeTab === 'models'}
        <div class="space-y-2.5">
          <div class="rounded-xl border p-3 flex items-center justify-between gap-3 {privacy.local ? 'border-emerald-400/35 bg-emerald-500/10' : 'border-white/10 bg-white/[0.03]'}">
            <div>
              <div class="font-medium text-slate-100">{privacy.label}</div>
              <div class="text-[11px] text-slate-400">{privacy.detail}</div>
            </div>
            <button
              type="button"
              onclick={() => commit(privacy.local ? cloudMode(draft) : localMode(draft))}
              class="shrink-0 rounded-lg border border-emerald-400/30 bg-emerald-500/20 hover:bg-emerald-500/30 px-3 py-1.5 text-[11px] font-medium text-emerald-100 cursor-pointer"
            >
              {privacy.local ? 'Usar o Claude' : 'Ativar modo 100% local'}
            </button>
          </div>
          <div class="rounded-xl border border-emerald-400/20 bg-emerald-500/[0.04] p-3 flex flex-col gap-2">
            <div class="flex items-center justify-between gap-3">
              <div>
                <div class="font-medium text-emerald-200">Velocidade de resposta</div>
                <div class="text-[11px] text-slate-400">Quanto o modelo pensa antes de responder</div>
              </div>
              <div class="inline-flex rounded-lg border border-white/10 bg-black/35 p-0.5 shrink-0">
                {#each [
                  { id: 'instant', label: 'Imediata' },
                  { id: 'balanced', label: 'Equilibrada' },
                  { id: 'deep', label: 'Profunda' },
                ] as mode (mode.id)}
                  <button
                    type="button"
                    aria-pressed={draft.responseSpeed === mode.id}
                    onclick={() => {
                      const next = clonePlain(draft);
                      next.responseSpeed = mode.id as ResponseSpeedMode;
                      commit(next);
                    }}
                    class="rounded-md px-2.5 py-1 text-[10px] font-medium transition-colors cursor-pointer {draft.responseSpeed === mode.id
                      ? 'bg-emerald-500/25 text-emerald-100 border border-emerald-400/35'
                      : 'text-slate-400 hover:text-slate-200'}"
                  >
                    {mode.label}
                  </button>
                {/each}
              </div>
            </div>
            <p class="text-[10px] text-slate-400">
              Equilibrada pensa pouco e responde depressa. Imediata reduz ainda mais nos modelos que o permitem (no Claude é igual à Equilibrada). Profunda pensa mais e demora mais.
            </p>
          </div>

          <div class="flex items-center justify-between gap-2">
            <p class="text-[11px] text-slate-400">
              Ativa um ou mais fornecedores. Se o primeiro falhar, usa o seguinte. As chaves ficam em {osLabels.credStore}.
            </p>
            {#if keyStatus}
              <span class="text-[10px] font-medium truncate max-w-[320px] {keyStatusError ? 'text-rose-300' : 'text-emerald-300'}">{keyStatus}</span>
            {/if}
          </div>
          {#each draft.routes as route, idx (route.provider)}
            {@const preset = PROVIDER_PRESETS.find((p) => p.id === route.provider)}
            {@const hasStoredKey = apiKeysConfigured[route.provider] ?? false}
            <div class="rounded-xl border border-white/10 bg-white/[0.03] p-3 flex flex-col gap-2">
              <div class="flex items-center justify-between">
                <div>
                  <div class="flex items-center gap-2">
                    <span class="font-medium text-slate-100">{preset?.name ?? route.provider}</span>
                    {#if hasStoredKey}
                      <span class="inline-flex items-center gap-1 text-[10px] font-mono px-1.5 py-0.5 rounded bg-emerald-500/15 text-emerald-300">
                        <Check class="w-3 h-3" /> Chave guardada
                      </span>
                    {/if}
                  </div>
                  <p class="text-[10px] text-slate-400">{preset?.hint}</p>
                </div>
                <label class="inline-flex items-center gap-2 cursor-pointer">
                  <input
                    type="checkbox"
                    checked={route.enabled}
                    onchange={(e) => {
                      const next = clonePlain(draft);
                      next.routes[idx].enabled = e.currentTarget.checked;
                      commit(next);
                    }}
                    class="accent-emerald-400"
                  />
                  <span class="text-[11px] text-slate-300">Ativo</span>
                </label>
              </div>

              <div class="grid grid-cols-1 sm:grid-cols-2 gap-2">
                <ModelPicker
                  value={route.model}
                  providerName={preset?.name ?? route.provider}
                  listSource={`${route.baseUrl ?? ''}|${hasStoredKey}`}
                  loadModels={onListModels
                    ? () =>
                        onListModels(
                          route.provider,
                          (keyInputs[route.provider] ?? '').trim() || undefined,
                          route.baseUrl
                        )
                    : undefined}
                  onChange={(model) => {
                    const next = clonePlain(draft);
                    next.routes[idx].model = model;
                    commit(next);
                  }}
                />
                {#if route.provider === 'ollama' || route.provider === 'custom'}
                  <div class="flex items-center gap-1.5">
                    <input
                      type="text"
                      value={route.baseUrl ?? preset?.defaultBaseUrl ?? ''}
                      onchange={(e) => {
                        const next = clonePlain(draft);
                        next.routes[idx].baseUrl = e.currentTarget.value.trim();
                        commit(next);
                      }}
                      placeholder="URL base"
                      class="flex-1 rounded-lg border border-white/10 bg-black/35 px-2.5 py-1.5 text-[11px] font-mono text-slate-100 outline-none focus:border-emerald-400/50"
                    />
                    {#if route.provider === 'ollama' && onVerifyKey}
                      <button
                        type="button"
                        disabled={verifyingProvider === route.provider}
                        onclick={() => void testKeyInput(route.provider, preset?.name ?? route.provider, route.baseUrl)}
                        title="Verifica a chave e envia um pedido curto a este modelo"
                        class="rounded-lg bg-white/10 hover:bg-cyan-500/25 disabled:opacity-40 px-2 py-1.5 text-[11px] text-slate-200 cursor-pointer"
                      >
                        {verifyingProvider === route.provider ? '...' : 'Testar'}
                      </button>
                    {/if}
                  </div>
                {:else}
                  <div class="flex items-center gap-1.5">
                    <input
                      type="password"
                      value={keyInputs[route.provider] ?? ''}
                      oninput={(e) => (keyInputs[route.provider] = e.currentTarget.value)}
                      onkeydown={(e) => {
                        if (e.key === 'Enter') saveKeyInput(route.provider, preset?.name ?? route.provider);
                      }}
                      placeholder={hasStoredKey ? '•••••••••••• (escreve outra para substituir)' : 'Cola a chave da API'}
                      class="flex-1 rounded-lg border border-white/10 bg-black/35 px-2.5 py-1.5 text-[11px] font-mono text-slate-200 outline-none focus:border-emerald-400/50"
                    />
                    <button
                      type="button"
                      onclick={() => saveKeyInput(route.provider, preset?.name ?? route.provider)}
                      class="rounded-lg bg-white/10 hover:bg-emerald-500/25 px-2.5 py-1.5 text-[11px] font-medium text-slate-200 cursor-pointer"
                    >
                      Guardar
                    </button>
                    {#if onVerifyKey}
                      <button
                        type="button"
                        disabled={verifyingProvider === route.provider}
                        onclick={() => void testKeyInput(route.provider, preset?.name ?? route.provider, route.baseUrl)}
                        title="Verifica a chave e envia um pedido curto a este modelo"
                        class="rounded-lg bg-white/10 hover:bg-cyan-500/25 disabled:opacity-40 px-2 py-1.5 text-[11px] text-slate-200 cursor-pointer"
                      >
                        {verifyingProvider === route.provider ? '...' : 'Testar'}
                      </button>
                    {/if}
                  </div>
                {/if}
              </div>
              {#if route.provider === 'custom'}
                <div class="flex items-center gap-1.5">
                  <input
                    type="password"
                    value={keyInputs.custom ?? ''}
                    oninput={(e) => (keyInputs.custom = e.currentTarget.value)}
                    onkeydown={(e) => {
                      if (e.key === 'Enter') saveKeyInput('custom', 'Compatível com OpenAI');
                    }}
                    placeholder={hasStoredKey ? '•••••••••••• (escreve outra para substituir)' : 'Chave da API (opcional)'}
                    class="flex-1 rounded-lg border border-white/10 bg-black/35 px-2.5 py-1.5 text-[11px] font-mono text-slate-200 outline-none focus:border-emerald-400/50"
                  />
                  <button
                    type="button"
                    onclick={() => saveKeyInput('custom', 'Compatível com OpenAI')}
                    class="rounded-lg bg-white/10 hover:bg-emerald-500/25 px-2.5 py-1.5 text-[11px] font-medium text-slate-200 cursor-pointer"
                  >
                    Guardar
                  </button>
                  {#if onVerifyKey}
                    <button
                      type="button"
                      disabled={verifyingProvider === 'custom'}
                      onclick={() => void testKeyInput('custom', 'Compatível com OpenAI', route.baseUrl)}
                      title="Verifica a chave e envia um pedido curto a este modelo"
                      class="rounded-lg bg-white/10 hover:bg-cyan-500/25 disabled:opacity-40 px-2 py-1.5 text-[11px] text-slate-200 cursor-pointer"
                    >
                      {verifyingProvider === 'custom' ? '...' : 'Testar'}
                    </button>
                  {/if}
                </div>
              {/if}
              {#if routeTests[route.provider]}
                {@const test = routeTests[route.provider]}
                <p
                  data-testid="route-test-{route.provider}"
                  class="text-[10px] leading-snug break-words {test.ok ? 'text-emerald-300' : 'text-rose-300'}"
                >
                  {test.text}
                </p>
              {/if}
            </div>
          {/each}
        </div>
      {:else if activeTab === 'kb'}
        <KnowledgeBaseTab settings={draft} onSave={commit} />

      {:else if activeTab === 'voice'}
        <div class="rounded-xl border border-white/10 bg-white/[0.03] p-3 flex items-center justify-between gap-3">
          <div>
            <div class="font-medium text-slate-200">Idioma da chamada</div>
            <div class="text-[11px] text-slate-400">Usado na transcrição.</div>
          </div>
          <DropdownMenu
            value={draft.whisperLanguage}
            align="right"
            options={[
              { id: 'pt', label: 'Português' },
              { id: 'en', label: 'English' },
              { id: 'es', label: 'Español' },
              { id: 'fr', label: 'Français' },
              { id: 'auto', label: 'Detetar' },
            ]}
            onSelect={(id) => commit({ ...draft, whisperLanguage: id })}
          />
        </div>
        <div class="space-y-3 rounded-xl border border-white/10 bg-white/[0.03] p-3.5">
          <div class="space-y-1.5">
            <div class="flex items-center justify-between">
              <div>
                <div class="flex items-center gap-1.5 font-medium">
                  <span>Transcrição</span>
                  <button type="button" onclick={() => toggleInfo('sttEngine')} class="text-slate-400 hover:text-emerald-300 cursor-pointer" title="O que faz?">
                    <Info class="w-3.5 h-3.5" />
                  </button>
                </div>
                <div class="text-[11px] text-slate-400">No teu PC, sem custos, ou num serviço na nuvem</div>
              </div>
              <DropdownMenu
                compact={false}
                align="right"
                value={draft.sttEngine}
                options={[
                  { id: 'local_whisper', label: 'Local, no PC (sem chave)' },
                  { id: 'groq_whisper', label: 'Groq (nuvem)' },
                  { id: 'deepgram', label: 'Deepgram (nuvem)' },
                  { id: 'azure_rest', label: 'Azure Speech (nuvem)' },
                  { id: 'gemini_live', label: 'Gemini Live (nuvem)' },
                ]}
                onSelect={(id) => {
                  const next = clonePlain(draft);
                  next.sttEngine = id as AppSettings['sttEngine'];
                  commit(next);
                }}
              />
            </div>
            {#if openInfoKey === 'sttEngine'}
              <p class="text-[10px] text-emerald-200/90 bg-emerald-500/10 rounded-lg px-2.5 py-1.5">
                Local transcreve no teu PC, sem custos, e o áudio não sai de lá. Nas opções de nuvem, o áudio da chamada é enviado para esse serviço. O Gemini Live usa a chave do Gemini do separador Modelos de IA.
              </p>
            {/if}
          </div>

          <div class="space-y-1.5">
            <div class="flex items-center justify-between">
              <div>
                <div class="flex items-center gap-1.5 font-medium">
                  <span>Fonte de som</span>
                  <button type="button" onclick={() => toggleInfo('audioSource')} class="text-slate-400 hover:text-emerald-300 cursor-pointer" title="O que faz?">
                    <Info class="w-3.5 h-3.5" />
                  </button>
                </div>
                <div class="text-[11px] text-slate-400">Microfone, som do computador ou ambos</div>
              </div>
              <DropdownMenu
                compact={false}
                align="right"
                value={draft.audioSourceMode}
                options={[
                  { id: 'dual', label: 'Ambos (tu e os outros)' },
                  { id: 'loopback', label: 'Só o som do computador' },
                  { id: 'mic', label: 'Só o teu microfone' },
                ]}
                onSelect={(id) => {
                  const next = clonePlain(draft);
                  next.audioSourceMode = id as AppSettings['audioSourceMode'];
                  commit(next);
                }}
              />
            </div>
            {#if openInfoKey === 'audioSource'}
              <p class="text-[10px] text-emerald-200/90 bg-emerald-500/10 rounded-lg px-2.5 py-1.5">
                Para chamadas, usa Ambos. Só o som do computador ouve apenas os outros participantes.
              </p>
            {/if}
          </div>

          <div class="space-y-1.5">
            <div class="flex items-center justify-between gap-4">
              <div>
                <div class="flex items-center gap-1.5 font-medium">
                  <span>Legendas ao vivo</span>
                  <button type="button" onclick={() => toggleInfo('liveCaptions')} class="text-slate-400 hover:text-emerald-300 cursor-pointer" title="O que faz?">
                    <Info class="w-3.5 h-3.5" />
                  </button>
                </div>
                <div class="text-[11px] text-slate-400">Mostra as palavras enquanto são ditas (usa mais CPU)</div>
              </div>
              <input
                type="checkbox"
                checked={draft.liveCaptions}
                onchange={(e) => {
                  const next = clonePlain(draft);
                  next.liveCaptions = e.currentTarget.checked;
                  commit(next);
                }}
                class="accent-emerald-400 cursor-pointer"
              />
            </div>
            {#if openInfoKey === 'liveCaptions'}
              <p class="text-[10px] text-emerald-200/90 bg-emerald-500/10 rounded-lg px-2.5 py-1.5">
                Ligado: a frase é relida enquanto a pessoa fala, para mostrar texto ao vivo. Desligado: a frase só é transcrita nas pausas, o que dá muito menos trabalho ao PC. Aplica-se logo, mesmo durante a chamada.
              </p>
            {/if}
          </div>

          <div class="space-y-1.5">
            <div class="flex items-center justify-between gap-4">
              <div>
                <div class="flex items-center gap-1.5 font-medium">
                  <span>Espera pela pausa ({draft.vadSilenceMs} ms)</span>
                  <button type="button" onclick={() => toggleInfo('vadSilence')} class="text-slate-400 hover:text-emerald-300 cursor-pointer" title="O que faz?">
                    <Info class="w-3.5 h-3.5" />
                  </button>
                </div>
                <div class="text-[11px] text-slate-400">Quanto esperar depois de alguém se calar</div>
              </div>
              <input
                type="range"
                min="300"
                max="3200"
                step="50"
                value={draft.vadSilenceMs}
                oninput={(e) => {
                  draft.vadSilenceMs = Number(e.currentTarget.value);
                }}
                onchange={(e) => {
                  const next = clonePlain(draft);
                  next.vadSilenceMs = Number(e.currentTarget.value);
                  commit(next);
                }}
                class="w-36 accent-emerald-400"
              />
            </div>
            {#if openInfoKey === 'vadSilence'}
              <p class="text-[10px] text-emerald-200/90 bg-emerald-500/10 rounded-lg px-2.5 py-1.5">
                Um valor mais alto evita partir uma pergunta ao meio quando a pessoa faz uma pausa. Um valor mais baixo dá a pergunta por terminada mais cedo.
              </p>
            {/if}
          </div>

          {#if draft.sttEngine === 'deepgram' || draft.sttEngine === 'azure_rest'}
            <div class="pt-2 border-t border-white/10 space-y-2">
              <div class="flex items-center justify-between text-[11px]">
                <span class="font-medium">Chave da transcrição na nuvem ({draft.sttEngine === 'deepgram' ? 'Deepgram' : 'Azure Speech (nuvem)'})</span>
                {#if draft.sttEngine === 'deepgram'}
                  {#if apiKeysConfigured.deepgram}
                    <span class="text-[10px] font-mono text-emerald-300">Chave guardada</span>
                  {/if}
                {:else}
                  <span class="text-[10px] font-mono {apiKeysConfigured.azure_speech && apiKeysConfigured.azure_region ? 'text-emerald-300' : 'text-amber-300'}">
                    {apiKeysConfigured.azure_speech && apiKeysConfigured.azure_region
                      ? 'Chave e região guardadas'
                      : apiKeysConfigured.azure_speech
                        ? 'Chave guardada · falta a região'
                        : apiKeysConfigured.azure_region
                          ? 'Região guardada · falta a chave'
                          : 'Faltam a chave e a região'}
                  </span>
                {/if}
              </div>
              {#if draft.sttEngine === 'deepgram'}
                <div class="flex items-center gap-1.5">
                  <input
                    type="password"
                    value={keyInputs.deepgram ?? ''}
                    oninput={(e) => (keyInputs.deepgram = e.currentTarget.value)}
                    placeholder="Cola a chave do Deepgram"
                    class="flex-1 rounded-lg border border-white/10 bg-black/35 px-2.5 py-1.5 text-[11px] font-mono text-slate-200 outline-none focus:border-emerald-400/50"
                  />
                  <button
                    type="button"
                    onclick={() => saveKeyInput('deepgram', 'Deepgram')}
                    class="rounded-lg bg-white/10 hover:bg-emerald-500/25 px-2.5 py-1.5 text-[11px] font-medium text-slate-200 cursor-pointer"
                  >
                    Guardar
                  </button>
                </div>
              {:else}
                <div class="grid grid-cols-1 sm:grid-cols-2 gap-1.5">
                  <div class="flex items-center gap-1.5">
                    <input
                      type="password"
                      value={keyInputs.azure_speech ?? ''}
                      oninput={(e) => (keyInputs.azure_speech = e.currentTarget.value)}
                      placeholder="Chave do Azure Speech"
                      class="flex-1 rounded-lg border border-white/10 bg-black/35 px-2.5 py-1.5 text-[11px] font-mono text-slate-200 outline-none focus:border-emerald-400/50"
                    />
                    <button
                      type="button"
                      onclick={() => saveKeyInput('azure_speech', 'Azure Speech (nuvem)')}
                      class="rounded-lg bg-white/10 hover:bg-emerald-500/25 px-2.5 py-1.5 text-[11px] font-medium text-slate-200 cursor-pointer"
                    >
                      Guardar
                    </button>
                  </div>
                  <div class="flex items-center gap-1.5">
                    <input
                      type="text"
                      value={keyInputs.azure_region ?? ''}
                      oninput={(e) => (keyInputs.azure_region = e.currentTarget.value)}
                      placeholder="Região (ex.: westeurope)"
                      class="flex-1 rounded-lg border border-white/10 bg-black/35 px-2.5 py-1.5 text-[11px] font-mono text-slate-200 outline-none focus:border-emerald-400/50"
                    />
                    <button
                      type="button"
                      onclick={() => saveKeyInput('azure_region', 'Azure Region')}
                      class="rounded-lg bg-white/10 hover:bg-emerald-500/25 px-2.5 py-1.5 text-[11px] font-medium text-slate-200 cursor-pointer"
                    >
                      Guardar
                    </button>
                  </div>
                </div>
              {/if}
            </div>
          {/if}

          {#if draft.sttEngine === 'gemini_live'}
            <div class="pt-2 border-t border-white/10 space-y-2">
              <div class="flex items-center justify-between text-[11px]">
                <span class="font-medium">Modelo Gemini Live</span>
                <span class="text-[10px] font-mono {apiKeysConfigured.gemini ? 'text-emerald-300' : 'text-amber-300'}">
                  {apiKeysConfigured.gemini ? 'Chave do Gemini guardada' : 'Falta a chave do Gemini (separador Modelos de IA)'}
                </span>
              </div>
              <ModelPicker
                value={draft.geminiLiveModel}
                providerName="Gemini Live Transcribe"
                inputAriaLabel="Modelo Gemini Live"
                placeholder="gemini-3.5-transcribe-live"
                emptyText="Esta chave do Gemini não tem modelos de transcrição ao vivo."
                listSource={`${apiKeysConfigured.gemini}|${(keyInputs.gemini ?? '').trim()}`}
                loadModels={onListLiveModels
                  ? () => onListLiveModels((keyInputs.gemini ?? '').trim() || undefined)
                  : undefined}
                onChange={(model) => {
                  const next = clonePlain(draft);
                  next.geminiLiveModel = model;
                  commit(next);
                }}
              />
              <p class="text-[10px] text-slate-400">
                O teu microfone e o som do computador usam sessões separadas, para distinguir quem fala. As sessões renovam-se sozinhas.
              </p>
            </div>
          {/if}

          <div class="pt-2 border-t border-white/10 space-y-2.5">
            <div class="flex items-center justify-between text-[11px]">
              <span class="font-medium text-emerald-200">Respostas automáticas</span>
              <span class="text-[10px] text-slate-400">Sem carregares em nada</span>
            </div>

            <div class="flex items-center justify-between gap-4">
              <div>
                <div class="flex items-center gap-1.5 font-medium">
                  <span>Responder às perguntas</span>
                  <button type="button" onclick={() => toggleInfo('liveAutoAnswer')} class="text-slate-400 hover:text-emerald-300 cursor-pointer" title="O que faz?">
                    <Info class="w-3.5 h-3.5" />
                  </button>
                </div>
                <div class="text-[11px] text-slate-400">Sugere uma resposta quando outro participante faz uma pergunta</div>
              </div>
              <input
                type="checkbox"
                aria-label="Responder às perguntas"
                checked={draft.liveAutoAnswer}
                onchange={(e) => {
                  const next = clonePlain(draft);
                  next.liveAutoAnswer = e.currentTarget.checked;
                  commit(next);
                }}
                class="accent-emerald-400 cursor-pointer"
              />
            </div>
            {#if openInfoKey === 'liveAutoAnswer'}
              <p class="text-[10px] text-emerald-200/90 bg-emerald-500/10 rounded-lg px-2.5 py-1.5">
                Ignora cumprimentos e palavras soltas, cancela a resposta se a pessoa continuar a falar e tem em conta o que os dois lados disseram.
              </p>
            {/if}

            <div class="flex items-center justify-between gap-4">
              <div>
                <div class="font-medium">Resposta pronta a dizer</div>
                <div class="text-[11px] text-slate-400">Começa por uma frase que podes dizer logo, seguida de pontos curtos</div>
              </div>
              <input
                type="checkbox"
                aria-label="Resposta pronta a dizer"
                checked={draft.liveTeleprompterStyle}
                onchange={(e) => {
                  const next = clonePlain(draft);
                  next.liveTeleprompterStyle = e.currentTarget.checked;
                  commit(next);
                }}
                class="accent-emerald-400 cursor-pointer"
              />
            </div>
          </div>

          <div class="pt-2 border-t border-white/10 space-y-2">
            <div class="flex items-center gap-1.5 font-medium">
              <span>Modelos de transcrição locais</span>
              <button type="button" onclick={() => toggleInfo('whisperModels')} class="text-slate-400 hover:text-emerald-300 cursor-pointer" title="O que faz?">
                <Info class="w-3.5 h-3.5" />
              </button>
            </div>
            {#if openInfoKey === 'whisperModels'}
              <p class="text-[10px] text-emerald-200/90 bg-emerald-500/10 rounded-lg px-2.5 py-1.5">
                Descarregas uma vez e funciona sem internet. Para português, usa o Small (190 MB) ou o Large v3 Turbo (574 MB). O Base só percebe inglês.
              </p>
            {/if}
            {#each whisperModels as model (model.id)}
              <div class="flex items-center justify-between rounded-lg border border-white/10 bg-black/25 px-3 py-2">
                <div>
                  <div class="font-mono text-[11px] text-slate-200">
                    {model.id} <span class="text-slate-400">· ~{model.approxMb} MB</span>
                  </div>
                  <div class="text-[10px] text-slate-400">{model.filename}</div>
                </div>
                <div class="flex items-center gap-2">
                  <button
                    type="button"
                    onclick={() => {
                      const next = clonePlain(draft);
                      next.whisperModel = model.id;
                      commit(next);
                    }}
                    class="rounded px-2 py-1 text-[10px] font-medium cursor-pointer {draft.whisperModel === model.id
                      ? 'bg-emerald-500/25 text-emerald-200'
                      : 'bg-white/10 text-slate-300'}"
                  >
                    {draft.whisperModel === model.id ? 'Em uso' : 'Usar'}
                  </button>
                  {#if model.installed}
                    <span class="text-[10px] font-mono text-emerald-300">Pronto</span>
                  {:else}
                    <button
                      type="button"
                      disabled={Boolean(downloadProgress && !downloadProgress.done && downloadProgress.status === 'downloading')}
                      onclick={() => onDownloadWhisper(model.id)}
                      class="inline-flex items-center gap-1 rounded bg-cyan-500/20 hover:bg-cyan-500/35 disabled:opacity-45 px-2 py-1 text-[10px] font-medium text-cyan-200 cursor-pointer"
                    >
                      <Download class="w-3 h-3" />
                      Descarregar
                    </button>
                  {/if}
                </div>
              </div>
            {/each}

            {#if downloadProgress && (!downloadProgress.done || downloadProgress.status === 'error' || downloadProgress.status === 'cancelled')}
              <div class="rounded-lg border border-white/10 bg-black/30 p-2.5 space-y-2">
                <div class="flex items-center justify-between gap-2 text-[10px] font-mono">
                  <span class={downloadProgress.status === 'error' ? 'text-rose-300' : downloadProgress.status === 'paused' ? 'text-amber-300' : 'text-cyan-300'}>
                    {#if downloadProgress.status === 'error'}
                      A descarga falhou ({downloadProgress.modelId}): {downloadProgress.error ?? 'Erro desconhecido'}
                    {:else if downloadProgress.status === 'cancelled'}
                      Cancelado: {downloadProgress.modelId}
                    {:else if downloadProgress.status === 'paused'}
                      Em pausa {downloadProgress.modelId} · {downloadProgress.percent}%
                    {:else}
                      A descarregar {downloadProgress.modelId}... {downloadProgress.percent}%
                      {#if downloadProgress.totalBytes}
                        ({(downloadProgress.downloadedBytes / 1048576).toFixed(1)} / {(downloadProgress.totalBytes / 1048576).toFixed(1)} MB)
                      {/if}
                    {/if}
                  </span>

                  {#if !downloadProgress.done}
                    <div class="flex items-center gap-1 shrink-0">
                      {#if downloadProgress.status === 'paused'}
                        <button
                          type="button"
                          onclick={() => onResumeDownload?.()}
                          class="inline-flex items-center gap-1 rounded bg-emerald-500/20 hover:bg-emerald-500/35 px-2 py-0.5 text-emerald-200 cursor-pointer"
                        >
                          <Play class="w-3 h-3" /> Continuar
                        </button>
                      {:else}
                        <button
                          type="button"
                          onclick={() => onPauseDownload?.()}
                          class="inline-flex items-center gap-1 rounded bg-amber-500/20 hover:bg-amber-500/35 px-2 py-0.5 text-amber-200 cursor-pointer"
                        >
                          <Pause class="w-3 h-3" /> Pausa
                        </button>
                      {/if}
                      <button
                        type="button"
                        onclick={() => onCancelDownload?.()}
                        class="inline-flex items-center gap-1 rounded bg-rose-500/20 hover:bg-rose-500/35 px-2 py-0.5 text-rose-200 cursor-pointer"
                      >
                        <X class="w-3 h-3" /> Cancelar
                      </button>
                    </div>
                  {/if}
                </div>
                {#if !downloadProgress.done}
                  <div class="h-1.5 w-full rounded-full bg-white/10 overflow-hidden">
                    <div class="h-full {downloadProgress.status === 'paused' ? 'bg-amber-400' : 'bg-cyan-400'} transition-all" style="width: {downloadProgress.percent}%"></div>
                  </div>
                {/if}
              </div>
            {/if}
          </div>
        </div>
      {:else if activeTab === 'skills'}
        <div class="space-y-3 rounded-xl border border-white/10 bg-white/[0.03] p-3.5">
          <div class="flex items-center justify-between">
            <div>
              <div class="flex items-center gap-1.5 font-medium">
                <span>Tipo de resposta</span>
                <button type="button" onclick={() => toggleInfo('defaultSkill')} class="text-slate-400 hover:text-emerald-300 cursor-pointer" title="O que faz?">
                  <Info class="w-3.5 h-3.5" />
                </button>
              </div>
              <div class="text-[11px] text-slate-400">Como o OpenClueless prepara as respostas</div>
            </div>
            <DropdownMenu
              compact={false}
              align="right"
              value={draft.activeSkill}
              options={(codingTools ? BUILTIN_SKILLS : MEETING_SKILLS).map((s) => ({ id: s.id, label: s.name }))}
              onSelect={(id) => {
                const next = clonePlain(draft);
                next.activeSkill = id;
                commit(next);
              }}
            />
          </div>
          {#if openInfoKey === 'defaultSkill'}
            <p class="text-[10px] text-emerald-200/90 bg-emerald-500/10 rounded-lg px-2.5 py-1.5">
              Reunião de trabalho sugere o que dizer com base nos teus documentos. Geral responde a qualquer pergunta. Personalizado usa as tuas instruções.
            </p>
          {/if}

          {#if codingTools}
          <div class="flex items-center justify-between">
            <div>
              <div class="flex items-center gap-1.5 font-medium">
                <span>Preferred Coding Language</span>
                <button type="button" onclick={() => toggleInfo('codingLang')} class="text-slate-400 hover:text-emerald-300 cursor-pointer" title="O que faz?">
                  <Info class="w-3.5 h-3.5" />
                </button>
              </div>
              <div class="text-[11px] text-slate-400">{CODING_LANGUAGES.length} linguagens</div>
            </div>
            <DropdownMenu
              compact={false}
              align="right"
              value={draft.codingLanguage}
              options={CODING_LANGUAGES.map((l) => ({ id: l.id, label: l.label }))}
              onSelect={(id) => {
                const next = clonePlain(draft);
                next.codingLanguage = id;
                commit(next);
              }}
            />
          </div>
          {#if openInfoKey === 'codingLang'}
            <p class="text-[10px] text-emerald-200/90 bg-emerald-500/10 rounded-lg px-2.5 py-1.5">
              Used when writing code solutions unless the question specifically asks for another language.
            </p>
          {/if}

          {/if}
          <div class="space-y-1.5 pt-1">
            <div class="flex items-center justify-between">
              <div class="flex items-center gap-1.5">
                <div>
                  <div class="flex items-center gap-1.5 font-medium">
                    <span>Ler o ecrã no PC</span>
                    <button type="button" onclick={() => toggleInfo('ocrFast')} class="text-slate-400 hover:text-emerald-300 cursor-pointer" title="O que faz?">
                      <Info class="w-3.5 h-3.5" />
                    </button>
                  </div>
                  <div class="text-[11px] text-slate-400">Lê o texto do ecrã localmente em vez de enviar a imagem</div>
                </div>
              </div>
              <input
                type="checkbox"
                checked={draft.ocrPreferTextFastPath}
                onchange={(e) => {
                  const next = clonePlain(draft);
                  next.ocrPreferTextFastPath = e.currentTarget.checked;
                  commit(next);
                }}
                class="accent-emerald-400 cursor-pointer"
              />
            </div>
            {#if openInfoKey === 'ocrFast'}
              <p class="text-[10px] text-emerald-200/90 bg-emerald-500/10 rounded-lg px-2.5 py-1.5">
                O texto é extraído no teu PC e só ele vai para a IA. Desligado, envia sempre a captura completa.
              </p>
            {/if}
          </div>

          {#if codingTools}
          <div class="space-y-1.5 pt-1">
            <div class="flex items-center justify-between">
              <div>
                <div class="flex items-center gap-1.5 font-medium">
                  <span>Auto-Watch Screen Changes</span>
                  <span class="rounded bg-amber-500/20 border border-amber-400/30 px-1.5 py-0.5 text-[9px] font-mono uppercase tracking-wider text-amber-200">
                    Experimental
                  </span>
                  <button type="button" onclick={() => toggleInfo('liveWatch')} class="text-slate-400 hover:text-emerald-300 cursor-pointer" title="How Auto-Watch actually works">
                    <Info class="w-3.5 h-3.5" />
                  </button>
                </div>
                <div class="text-[11px] text-slate-400">Polls screen pixel hashes and auto-solves on visible changes (use Snap/Snip for exact control)</div>
              </div>
              <input
                type="checkbox"
                checked={draft.liveWatchEnabled}
                onchange={(e) => {
                  const next = clonePlain(draft);
                  next.liveWatchEnabled = e.currentTarget.checked;
                  commit(next);
                }}
                class="accent-emerald-400 cursor-pointer"
              />
            </div>
            {#if openInfoKey === 'liveWatch'}
              <p class="text-[10px] text-emerald-200/90 bg-emerald-500/10 rounded-lg px-2.5 py-1.5">
                How it works: every 2.5s it captures your full desktop, computes a fast sampled pixel hash, and triggers OCR/AI whenever pixels differ from the last frame. Can fire when switching tabs or flickering, so manual Snap ({osLabels.snapKey}) or Snip ({osLabels.snipKey}) stays exact.
              </p>
            {/if}
          </div>

          <div class="space-y-1.5 pt-1">
            <div class="flex items-center justify-between gap-4">
              <div>
                <div class="flex items-center gap-1.5 font-medium">
                  <span>Auto-Type Speed ({draft.typerWpm} WPM)</span>
                  <button type="button" onclick={() => toggleInfo('typerWpm')} class="text-slate-400 hover:text-emerald-300 cursor-pointer" title="O que faz?">
                    <Info class="w-3.5 h-3.5" />
                  </button>
                </div>
                <div class="text-[11px] text-slate-400">How fast Play/Pause types code into your editor</div>
              </div>
              <input
                type="range"
                min="40"
                max="180"
                step="4"
                value={draft.typerWpm}
                oninput={(e) => {
                  const next = clonePlain(draft);
                  next.typerWpm = Number(e.currentTarget.value);
                  commit(next);
                }}
                class="w-36 accent-emerald-400"
              />
            </div>
            {#if openInfoKey === 'typerWpm'}
              <p class="text-[10px] text-emerald-200/90 bg-emerald-500/10 rounded-lg px-2.5 py-1.5">
                Controls typing speed when you click the Keyboard/Type button. Slower speeds look more natural in live editors.
              </p>
            {/if}
          </div>

          <div class="space-y-1.5 pt-1">
            <div class="flex items-center justify-between gap-4">
              <div>
                <div class="flex items-center gap-1.5 font-medium">
                  <span>Auto-Type Countdown ({draft.typerDelaySecs === 0 ? 'Imediata' : `${draft.typerDelaySecs}s`})</span>
                  <button type="button" onclick={() => toggleInfo('typerDelay')} class="text-slate-400 hover:text-emerald-300 cursor-pointer" title="O que faz?">
                    <Info class="w-3.5 h-3.5" />
                  </button>
                </div>
                <div class="text-[11px] text-slate-400">Live countdown before typing starts so you can click your editor</div>
              </div>
              <input
                type="range"
                min="0"
                max="15"
                step="1"
                value={draft.typerDelaySecs}
                oninput={(e) => {
                  const next = clonePlain(draft);
                  next.typerDelaySecs = Number(e.currentTarget.value);
                  commit(next);
                }}
                class="w-36 accent-emerald-400"
              />
            </div>
            {#if openInfoKey === 'typerDelay'}
              <p class="text-[10px] text-emerald-200/90 bg-emerald-500/10 rounded-lg px-2.5 py-1.5">
                Shows a live countdown in the Answer Deck after clicking Type (default 5 seconds). Set to 0s to begin typing immediately.
              </p>
            {/if}
          </div>

          <div class="space-y-1.5 pt-1">
            <div class="flex items-center justify-between">
              <div>
                <div class="flex items-center gap-1.5 font-medium">
                  <span>Match Code Editor Auto-Indent</span>
                  <button type="button" onclick={() => toggleInfo('trimIndent')} class="text-slate-400 hover:text-emerald-300 cursor-pointer" title="O que faz?">
                    <Info class="w-3.5 h-3.5" />
                  </button>
                </div>
                <div class="text-[11px] text-slate-400">Prevents double spaces when auto-typing into IDEs</div>
              </div>
              <input
                type="checkbox"
                checked={draft.typerTrimIndent}
                onchange={(e) => {
                  const next = clonePlain(draft);
                  next.typerTrimIndent = e.currentTarget.checked;
                  commit(next);
                }}
                class="accent-emerald-400 cursor-pointer"
              />
            </div>
            {#if openInfoKey === 'trimIndent'}
              <p class="text-[10px] text-emerald-200/90 bg-emerald-500/10 rounded-lg px-2.5 py-1.5">
                VS Code, LeetCode, and online editors auto-indent after Enter. When ON, OpenCluely clears the editor's guessed indent on each newline and types the snippet's exact spaces so Python dedents and brace languages stay aligned.
              </p>
            {/if}
          </div>

          <div class="space-y-1.5 pt-1">
            <div class="flex items-center justify-between">
              <div>
                <div class="flex items-center gap-1.5 font-medium">
                  <span>Tap-to-Type Mode</span>
                  <button type="button" onclick={() => toggleInfo('tapType')} class="text-slate-400 hover:text-emerald-300 cursor-pointer" title="How Tap-to-Type actually works">
                    <Info class="w-3.5 h-3.5" />
                  </button>
                </div>
                <div class="text-[11px] text-slate-400">Adds a Tap checkbox to code snippets so any key you type outputs the next snippet character</div>
              </div>
              <input
                type="checkbox"
                checked={draft.typerTapEnabled}
                onchange={(e) => {
                  const next = clonePlain(draft);
                  next.typerTapEnabled = e.currentTarget.checked;
                  commit(next);
                }}
                class="accent-emerald-400 cursor-pointer"
              />
            </div>
            {#if openInfoKey === 'tapType'}
              <p class="text-[10px] text-emerald-200/90 bg-emerald-500/10 rounded-lg px-2.5 py-1.5">
                How it works: when enabled and ticked on a snippet in the Code Sidebar, OpenCluely installs a temporary {osLabels.isMac ? 'CGEventTap keyboard hook' : 'low-level keyboard hook'} that intercepts printable keys (ignoring system modifier chords) and types one character of the selected snippet per tap, matching your exact hand pace and pausing whenever you stop. Press Esc or untick the snippet box to stop anytime.
              </p>
            {/if}
          </div>

          {/if}
          <div class="pt-3 border-t border-white/10 space-y-2.5">
            <div class="flex items-center justify-between gap-2">
              <div class="flex items-center gap-1.5 font-medium">
                <span>Sobre ti (opcional)</span>
                <button type="button" onclick={() => toggleInfo('profile')} class="text-slate-400 hover:text-emerald-300 cursor-pointer" title="O que faz?">
                  <Info class="w-3.5 h-3.5" />
                </button>
              </div>
              <div class="flex items-center gap-1.5">
                <input
                  bind:this={resumeFileInput}
                  type="file"
                  accept=".pdf,.docx,.doc,.txt,.md,.markdown"
                  onchange={handleResumeFilePick}
                  class="hidden"
                />
                <button
                  type="button"
                  onclick={() => resumeFileInput?.click()}
                  class="inline-flex items-center gap-1 rounded-lg bg-white/10 hover:bg-emerald-500/20 px-2.5 py-1 text-[10px] font-medium text-emerald-200 cursor-pointer"
                >
                  <Upload class="w-3 h-3" /> Anexar ficheiro
                </button>
              </div>
            </div>
            {#if openInfoKey === 'profile'}
              <p class="text-[10px] text-emerald-200/90 bg-emerald-500/10 rounded-lg px-2.5 py-1.5">
                Guardado no teu PC. Ajuda a IA a responder como tu, com a tua função e os teus projetos. Este texto segue com cada pedido ao fornecedor de IA escolhido.
              </p>
            {/if}
            {#if profileDraft.resumeFileName}
              <div class="flex items-center justify-between rounded-lg border border-emerald-400/25 bg-emerald-500/10 px-2.5 py-1 text-[10px] text-emerald-200">
                <span class="inline-flex items-center gap-1.5 truncate">
                  <FileText class="w-3 h-3 shrink-0" />
                  <span class="truncate">{profileDraft.resumeFileName}</span>
                </span>
                <button
                  type="button"
                  onclick={() => {
                    const next: CandidateProfile = {
                      ...clonePlain(profileDraft),
                      resumeFileName: '',
                      resumeSummary: '',
                    };
                    profileDraft = next;
                    onSaveProfile(next);
                  }}
                  class="text-slate-300 hover:text-rose-200 ml-2 cursor-pointer"
                  title="Remover ficheiro"
                >
                  <X class="w-3 h-3" />
                </button>
              </div>
            {/if}
            <input
              type="text"
              aria-label="Função"
              bind:value={profileDraft.targetRole}
              placeholder="A tua função (ex.: Consultor SAP Basis)"
              class="w-full rounded-lg border border-white/10 bg-black/35 px-2.5 py-1.5 text-[11px] text-slate-100 outline-none focus:border-emerald-400/50"
            />
            <textarea
              rows="3"
              aria-label="Sobre ti"
              bind:value={profileDraft.resumeSummary}
              placeholder="Experiência, projetos e áreas em que trabalhas..."
              class="w-full rounded-lg border border-white/10 bg-black/35 px-2.5 py-1.5 text-[11px] text-slate-100 outline-none focus:border-emerald-400/50 resize-none"
            ></textarea>
            {#if codingTools}
            <textarea
              rows="3"
              aria-label="Job Description"
              bind:value={profileDraft.jobDescription}
              placeholder="Paste target job description / requirements (stored strictly locally)..."
              class="w-full rounded-lg border border-white/10 bg-black/35 px-2.5 py-1.5 text-[11px] text-slate-100 outline-none focus:border-emerald-400/50 resize-none"
            ></textarea>
            {/if}

            <!-- Up to 2 Additional Context Documents (Full JD, Project Architecture, Company Notes) -->
            <div class="pt-1 space-y-2">
              <div class="flex items-center justify-between">
                <span class="text-[11px] font-medium text-slate-300">Documentos de contexto (até 2)</span>
                {#if (profileDraft.extraDocs?.length ?? 0) < 2}
                  <button
                    type="button"
                    onclick={addExtraDocSlot}
                    class="rounded-lg bg-white/10 hover:bg-cyan-500/20 px-2 py-0.5 text-[10px] font-medium text-cyan-200 cursor-pointer"
                  >
                    + Documento
                  </button>
                {/if}
              </div>
              {#each profileDraft.extraDocs ?? [] as doc, docIdx (doc.id)}
                <div class="rounded-lg border border-white/10 bg-black/25 p-2.5 space-y-1.5">
                  <div class="flex items-center gap-1.5">
                    <input
                      type="text"
                      aria-label={`Nome do documento ${docIdx + 1}`}
                      bind:value={doc.label}
                      placeholder="Nome (ex.: Arquitetura do projeto)"
                      class="flex-1 rounded border border-white/10 bg-black/40 px-2 py-1 text-[11px] text-slate-100 outline-none focus:border-emerald-400/50"
                    />
                    <input
                      bind:this={extraFileInputs[docIdx]}
                      type="file"
                      accept=".pdf,.docx,.doc,.txt,.md,.markdown"
                      onchange={(e) => void handleExtraDocFilePick(docIdx, e)}
                      class="hidden"
                    />
                    <button
                      type="button"
                      onclick={() => extraFileInputs[docIdx]?.click()}
                      class="inline-flex items-center gap-1 rounded bg-white/10 hover:bg-emerald-500/20 px-2 py-1 text-[10px] text-emerald-200 cursor-pointer"
                    >
                      <Upload class="w-3 h-3" /> Ficheiro
                    </button>
                    <button
                      type="button"
                      onclick={() => removeExtraDocSlot(docIdx)}
                      class="rounded p-1 text-slate-400 hover:text-rose-300 hover:bg-rose-500/15 cursor-pointer"
                      title="Remover documento"
                    >
                      <Trash2 class="w-3.5 h-3.5" />
                    </button>
                  </div>
                  {#if doc.fileName}
                    <div class="text-[10px] text-cyan-300/90 font-mono truncate">Anexado: {doc.fileName}</div>
                  {/if}
                  <textarea
                    rows="2"
                    aria-label={`Documento ${docIdx + 1}`}
                    bind:value={doc.content}
                    placeholder="Texto do documento ou notas para a IA..."
                    class="w-full rounded border border-white/10 bg-black/40 px-2 py-1 text-[11px] text-slate-200 outline-none focus:border-emerald-400/50 resize-none"
                  ></textarea>
                </div>
              {/each}
            </div>

            {#if profileDraft.distilledBrief}
              <div class="rounded-lg border border-emerald-400/25 bg-emerald-500/[0.06] p-2.5 space-y-1">
                <div class="flex items-center justify-between text-[10px]">
                  <span class="font-medium text-emerald-200">Resumo para a IA</span>
                  <button
                    type="button"
                    onclick={() => {
                      const next: CandidateProfile = { ...clonePlain(profileDraft), distilledBrief: '' };
                      profileDraft = next;
                      onSaveProfile(next);
                    }}
                    class="text-slate-400 hover:text-rose-300 cursor-pointer"
                  >
                    Limpar
                  </button>
                </div>
                <textarea
                  rows="3"
                  aria-label="Resumo para a IA"
                  bind:value={profileDraft.distilledBrief}
                  class="w-full rounded border border-white/10 bg-black/40 px-2 py-1 text-[11px] text-slate-200 outline-none focus:border-emerald-400/50 resize-none"
                ></textarea>
              </div>
            {/if}

            <div class="flex flex-wrap items-center gap-2">
              <button
                type="button"
                onclick={() => {
                  onSaveProfile(clonePlain(profileDraft));
                  setProfileNotice('Perfil guardado');
                }}
                class="rounded-lg bg-emerald-500/20 hover:bg-emerald-500/35 px-3 py-1 text-[11px] font-medium text-emerald-200 cursor-pointer"
              >
                Guardar perfil
              </button>
              {#if onDistillProfile}
                <button
                  type="button"
                  disabled={distillingProfile}
                  onclick={() => void handleDistillProfile()}
                  class="inline-flex items-center gap-1 rounded-lg bg-cyan-500/20 hover:bg-cyan-500/30 disabled:opacity-45 px-2.5 py-1 text-[11px] font-medium text-cyan-200 cursor-pointer"
                  title="Resume o teu perfil e os documentos, para respostas mais rápidas"
                >
                  <Sparkles class="w-3 h-3" />
                  <span>{distillingProfile ? 'A resumir...' : 'Resumir com IA'}</span>
                </button>
              {/if}
              {#if profileStatus}
                <span class="text-[11px] {profileStatusError ? 'text-rose-300' : 'text-emerald-300'}">{profileStatus}</span>
              {/if}
            </div>
          </div>
        </div>
      {:else if activeTab === 'stealth'}
        <div class="space-y-3">
          <div class="rounded-xl border border-white/10 bg-white/[0.03] p-3.5 space-y-3">
            <div class="space-y-1.5">
              <div class="flex items-center justify-between">
                <div>
                  <div class="flex items-center gap-1.5 font-medium">
                    <span>Esconder da partilha de ecrã</span>
                    <button type="button" onclick={() => toggleInfo('hideShare')} class="text-slate-400 hover:text-emerald-300 cursor-pointer" title="O que faz?">
                      <Info class="w-3.5 h-3.5" />
                    </button>
                  </div>
                  <div class="text-[11px] text-slate-400">Teams, Zoom, Meet, Discord e OBS. Testa antes de uma reunião</div>
                </div>
                <input
                  type="checkbox"
                  checked={draft.stealth.excludeFromCapture}
                  onchange={(e) => {
                    const next = clonePlain(draft);
                    next.stealth.excludeFromCapture = e.currentTarget.checked;
                    commit(next);
                  }}
                  class="accent-emerald-400 cursor-pointer"
                />
              </div>
              {#if openInfoKey === 'hideShare'}
                <p class="text-[10px] text-emerald-200/90 bg-emerald-500/10 rounded-lg px-2.5 py-1.5">
                  Tu vês a janela no monitor, e quem vê a partilha ou a gravação vê só o que está por trás. Depende da versão do Windows e da aplicação de chamada.
                </p>
              {/if}
            </div>

            <div class="flex items-center justify-between gap-3">
              <div>
                <div class="font-medium">Guardar o histórico das conversas</div>
                <div class="text-[11px] text-slate-400">
                  Fica cifrado neste PC. Ao desligar, o que está guardado é apagado e as conversas duram só até fechares a app.
                </div>
              </div>
              <input
                type="checkbox"
                aria-label="Guardar o histórico das conversas"
                checked={draft.saveHistory}
                onchange={(e) => {
                  const next = clonePlain(draft);
                  next.saveHistory = e.currentTarget.checked;
                  commit(next);
                }}
                class="accent-emerald-400 cursor-pointer"
              />
            </div>

            <div class="space-y-1.5">
              <div class="flex items-center justify-between">
                <div>
                  <div class="flex items-center gap-1.5 font-medium">
                    <span>Fundo opaco</span>
                    <button type="button" onclick={() => toggleInfo('solidMode')} class="text-slate-400 hover:text-emerald-300 cursor-pointer" title="O que faz?">
                      <Info class="w-3.5 h-3.5" />
                    </button>
                  </div>
                  <div class="text-[11px] text-slate-400">Desliga a transparência, para maior compatibilidade</div>
                </div>
                <input
                  type="checkbox"
                  checked={draft.stealth.opaqueMode}
                  onchange={(e) => {
                    const next = clonePlain(draft);
                    next.stealth.opaqueMode = e.currentTarget.checked;
                    commit(next);
                  }}
                  class="accent-emerald-400 cursor-pointer"
                />
              </div>
              {#if openInfoKey === 'solidMode'}
                <p class="text-[10px] text-emerald-200/90 bg-emerald-500/10 rounded-lg px-2.5 py-1.5">
                  Troca o efeito de vidro por um painel escuro. A janela continua escondida da partilha.
                </p>
              {/if}
            </div>

            <div class="space-y-1.5">
              <div class="flex items-center justify-between">
                <div>
                  <div class="flex items-center gap-1.5 font-medium">
                    <span>Não roubar o foco do teclado</span>
                    <button type="button" onclick={() => toggleInfo('keepFocus')} class="text-slate-400 hover:text-emerald-300 cursor-pointer" title="O que faz?">
                      <Info class="w-3.5 h-3.5" />
                    </button>
                  </div>
                  <div class="text-[11px] text-slate-400">Podes continuar a escrever no Teams depois de carregares na barra</div>
                </div>
                <input
                  type="checkbox"
                  checked={draft.stealth.nonActivating}
                  onchange={(e) => {
                    const next = clonePlain(draft);
                    next.stealth.nonActivating = e.currentTarget.checked;
                    commit(next);
                  }}
                  class="accent-emerald-400 cursor-pointer"
                />
              </div>
              {#if openInfoKey === 'keepFocus'}
                <p class="text-[10px] text-emerald-200/90 bg-emerald-500/10 rounded-lg px-2.5 py-1.5">
                  A janela onde estás a trabalhar continua ativa quando usas os botões da barra.
                </p>
              {/if}
            </div>

            <div class="space-y-1.5">
              <div class="flex items-center justify-between">
                <div>
                  <div class="flex items-center gap-1.5 font-medium">
                    <span>Clicar através da janela</span>
                    <button type="button" onclick={() => toggleInfo('clickThrough')} class="text-slate-400 hover:text-emerald-300 cursor-pointer" title="O que faz?">
                      <Info class="w-3.5 h-3.5" />
                    </button>
                  </div>
                  <div class="text-[11px] text-slate-400">Os cliques passam para o que está por trás</div>
                </div>
                <input
                  type="checkbox"
                  checked={draft.stealth.clickThrough}
                  onchange={(e) => {
                    const next = clonePlain(draft);
                    next.stealth.clickThrough = e.currentTarget.checked;
                    commit(next);
                  }}
                  class="accent-amber-400 cursor-pointer"
                />
              </div>
              {#if openInfoKey === 'clickThrough'}
                <p class="text-[10px] text-emerald-200/90 bg-emerald-500/10 rounded-lg px-2.5 py-1.5">
                  Deixa-te clicar no que está por trás do OpenClueless sem o mover. Carrega em {osLabels.clickThroughKey} para voltar ao normal. As Definições continuam clicáveis.
                </p>
              {/if}
            </div>

            {#if !draft.stealth.opaqueMode}
              <div class="flex items-center justify-between gap-4">
                <div class="flex items-center gap-1.5">
                  <Eye class="w-3.5 h-3.5 text-slate-400" />
                  <span class="font-medium">Opacidade da janela ({Math.round(draft.stealth.opacity * 100)}%)</span>
                  <button type="button" onclick={() => toggleInfo('opacity')} class="text-slate-400 hover:text-emerald-300 cursor-pointer" title="O que faz?">
                    <Info class="w-3.5 h-3.5" />
                  </button>
                </div>
                <input
                  type="range"
                  min="0.35"
                  max="0.98"
                  step="0.03"
                  value={draft.stealth.opacity}
                  oninput={(e) => {
                    const next = clonePlain(draft);
                    next.stealth.opacity = Number(e.currentTarget.value);
                    commit(next);
                  }}
                  class="w-36 accent-emerald-400"
                />
              </div>
              {#if openInfoKey === 'opacity'}
                <p class="text-[10px] text-emerald-200/90 bg-emerald-500/10 rounded-lg px-2.5 py-1.5">
                  Mais baixa deixa ver o que está por trás. Mais alta torna as respostas mais fáceis de ler.
                </p>
              {/if}
            {/if}
          </div>

          <div class="rounded-xl border border-white/10 bg-white/[0.03] p-3">
            <div class="text-[11px] font-semibold uppercase tracking-wider text-slate-400 mb-2">
              Atalhos
            </div>
            <div class="grid grid-cols-2 gap-x-4 gap-y-1.5 text-[11px]">
              {#each osShortcuts as sc (sc.keys)}
                <div class="flex items-center justify-between">
                  <span class="text-slate-300">{sc.action}</span>
                  <kbd class="font-mono text-[10px] px-1.5 py-0.5 rounded bg-white/10 text-emerald-200">{sc.keys}</kbd>
                </div>
              {/each}
            </div>
          </div>
        </div>
      {:else if activeTab === 'logs'}
        <div class="space-y-3">
          <div class="rounded-xl border border-white/10 bg-white/[0.03] p-3.5 space-y-2">
            <div class="text-[11px] font-semibold uppercase tracking-wider text-emerald-300">
              Como começar
            </div>
            <ol class="list-decimal list-inside space-y-1 text-[11px] text-slate-300 leading-relaxed">
              <li>Em <strong class="text-white">Modelos de IA</strong>, cola a chave e carrega em <strong class="text-white">Testar</strong>. Para ficar tudo no PC, usa o modo 100% local.</li>
              <li>Em <strong class="text-white">Áudio</strong>, descarrega um modelo de transcrição.</li>
              <li>Em <strong class="text-white">Documentos</strong>, junta os teus ficheiros antes da chamada.</li>
              <li>Na chamada, carrega em <kbd class="font-mono">{osLabels.micKey}</kbd> para começar a ouvir. As respostas aparecem sozinhas.</li>
              <li>Podes perguntar sobre o ecrã com <kbd class="font-mono">{osLabels.snapKey}</kbd> ou sobre uma área com <kbd class="font-mono">{osLabels.snipKey}</kbd>.</li>
            </ol>
          </div>

          <div class="rounded-xl border border-white/10 bg-white/[0.03] p-3.5 flex items-center justify-between gap-3 flex-wrap">
            <div>
              <div class="text-xs font-medium text-slate-100">Assistente inicial e definições</div>
              <div class="text-[11px] text-slate-400">Repete o assistente ou repõe as definições originais.</div>
            </div>
            <div class="flex items-center gap-2">
              {#if onRestartOnboarding}
                <button
                  type="button"
                  onclick={() => onRestartOnboarding?.()}
                  class="inline-flex items-center gap-1.5 rounded-lg bg-emerald-500/20 hover:bg-emerald-500/30 border border-emerald-400/30 px-2.5 py-1.5 text-[11px] font-medium text-emerald-100 cursor-pointer"
                >
                  <Sparkles class="w-3.5 h-3.5" />
                  Repetir assistente
                </button>
              {/if}
              {#if onResetDefaults}
                <HoverLabelButton label="Repor tudo" confirmLabel="Carrega outra vez para repor" onclick={handleResetDefaults}>
                  {#snippet icon()}<RotateCcw class="w-3.5 h-3.5 shrink-0" />{/snippet}
                </HoverLabelButton>
              {/if}
            </div>
          </div>

          <div class="rounded-xl border border-white/10 bg-white/[0.03] p-3.5 space-y-2.5">
            <div class="flex items-center justify-between gap-2 flex-wrap">
              <div class="text-[11px] font-semibold uppercase tracking-wider text-slate-300">
                Registo de diagnóstico ({filteredLogs.length})
              </div>
              <div class="flex items-center gap-1">
                {#each ['ALL', 'ERROR', 'WARN', 'INFO'] as lvl (lvl)}
                  <button
                    type="button"
                    onclick={() => (logFilter = lvl as typeof logFilter)}
                    class="rounded px-2 py-0.5 text-[10px] font-mono cursor-pointer {logFilter === lvl
                      ? 'bg-emerald-500/25 text-emerald-200'
                      : 'bg-white/5 text-slate-400 hover:text-slate-200'}"
                  >
                    {lvl}
                  </button>
                {/each}
                <button
                  type="button"
                  onclick={() => onRefreshLogs?.()}
                  class="rounded p-1 bg-white/5 hover:bg-white/15 text-slate-300 cursor-pointer"
                  title="Atualizar registo"
                >
                  <RefreshCw class="w-3 h-3" />
                </button>
                <button
                  type="button"
                  onclick={() => {
                    const dump = filteredLogs
                      .map((l) => `[${new Date(l.timestampMs).toISOString()}] [${l.level}] [${l.source}] ${l.message}`)
                      .join('\n');
                    onCopyText?.(dump || 'Sem registos');
                  }}
                  class="rounded px-2 py-0.5 text-[10px] bg-white/5 hover:bg-white/15 text-slate-300 cursor-pointer"
                >
                  Copiar
                </button>
                <button
                  type="button"
                  onclick={() => onClearLogs?.()}
                  class="rounded p-1 bg-rose-500/15 hover:bg-rose-500/30 text-rose-300 cursor-pointer"
                  title="Limpar registo"
                >
                  <Trash2 class="w-3 h-3" />
                </button>
              </div>
            </div>

            <div class="max-h-52 overflow-y-auto hud-scroll rounded-lg border border-white/10 bg-black/45 p-2 font-mono text-[10px] space-y-1 select-text">
              {#if filteredLogs.length === 0}
                <div class="text-slate-500 py-4 text-center">Sem registos com este filtro.</div>
              {:else}
                {#each filteredLogs.slice().reverse() as log (log.id)}
                  <div class="leading-snug break-all">
                    <span class="text-slate-500">{new Date(log.timestampMs).toLocaleTimeString()}</span>
                    <span class="mx-1 {log.level === 'ERROR' ? 'text-rose-400' : log.level === 'WARN' ? 'text-amber-300' : 'text-emerald-300'}">[{log.level}]</span>
                    <span class="text-slate-400">{log.source}:</span>
                    <span class="text-slate-200 ml-1">{log.message}</span>
                  </div>
                {/each}
              {/if}
            </div>
          </div>
        </div>
      {:else}
        <div class="space-y-3.5">
          <div class="rounded-2xl border border-emerald-400/20 bg-gradient-to-br from-emerald-500/12 via-white/[0.02] to-cyan-500/10 p-4 space-y-3">
            <div class="flex items-center gap-3">
              <div class="h-10 w-10 rounded-xl bg-violet-500/20 border border-violet-400/35 flex items-center justify-center shrink-0">
                <Ghost class="w-5 h-5 text-violet-300" />
              </div>
              <div>
                <div class="flex items-center gap-2">
                  <h2 class="text-sm font-semibold text-white">OpenClueless</h2>
                  <span class="text-[10px] font-mono px-2 py-0.5 rounded-full bg-emerald-500/20 text-emerald-200">
                    v{updateState?.currentVersion ?? packageVersion}
                  </span>
                  <span class="text-[10px] font-mono px-2 py-0.5 rounded-full bg-white/10 text-slate-300">
                    {osLabels.osBadge}
                  </span>
                </div>
                <p class="text-[11px] text-slate-300 mt-0.5">Apoio em reuniões de trabalho, com base nos teus documentos.</p>
              </div>
            </div>
            <p class="text-[11px] text-slate-300">{privacy.detail}</p>
          </div>

          {#if onCheckForUpdate}
          <!-- Software Updates -->
          <div class="rounded-xl border border-white/10 bg-white/[0.03] p-4 space-y-2.5">
            <div class="flex items-center justify-between gap-2 flex-wrap">
              <div>
                <div class="text-xs font-semibold text-white">Atualizações</div>
                <div class="text-[11px] text-slate-400">
                  {#if updateState?.status === 'available'}
                    A versão <span class="font-mono text-emerald-300">v{updateState.availableVersion}</span> está pronta a instalar.
                  {:else if updateState?.status === 'downloading'}
                    A descarregar <span class="font-mono text-emerald-300">v{updateState.availableVersion}</span> ({updateState.percent}% · {(updateState.downloadedBytes / (1024 * 1024)).toFixed(1)}{updateState.totalBytes ? ` / ${(updateState.totalBytes / (1024 * 1024)).toFixed(1)}` : ''} MB)
                  {:else if updateState?.status === 'installing'}
                    A instalar <span class="font-mono text-emerald-300">v{updateState.availableVersion}</span> e a reiniciar...
                  {:else if updateState?.status === 'up_to_date'}
                    Tens a versão mais recente (<span class="font-mono text-slate-200">v{updateState.currentVersion}</span>).
                  {:else if updateState?.status === 'checking'}
                    A procurar uma versão mais recente...
                  {:else if updateState?.status === 'error'}
                    <span class="text-rose-300">{updateState.error}</span>
                  {:else}
                    Versão instalada: <span class="font-mono text-slate-200">v{updateState?.currentVersion ?? packageVersion}</span>.
                  {/if}
                </div>
              </div>

              <div class="flex items-center gap-2 shrink-0">
                {#if updateState?.status === 'available' && onInstallUpdate}
                  <button
                    type="button"
                    onclick={() => onInstallUpdate?.()}
                    class="inline-flex items-center gap-1.5 rounded-lg bg-emerald-500/20 hover:bg-emerald-500/30 border border-emerald-400/35 px-3 py-1.5 text-[11px] font-medium text-emerald-100 cursor-pointer"
                  >
                    <Download class="w-3.5 h-3.5 text-emerald-300" />
                    Instalar v{updateState.availableVersion} e reiniciar
                  </button>
                {:else if updateState?.status === 'downloading' && updateState.canCancel && onCancelUpdate}
                  <button
                    type="button"
                    onclick={() => onCancelUpdate?.()}
                    class="inline-flex items-center gap-1.5 rounded-lg bg-rose-500/20 hover:bg-rose-500/30 border border-rose-400/30 px-3 py-1.5 text-[11px] font-medium text-rose-200 cursor-pointer"
                  >
                    <X class="w-3.5 h-3.5" />
                    Cancelar
                  </button>
                {/if}
                {#if onCheckForUpdate}
                  <button
                    type="button"
                    disabled={updateState?.status === 'checking' || updateState?.status === 'downloading' || updateState?.status === 'installing'}
                    onclick={() => onCheckForUpdate?.()}
                    class="inline-flex items-center gap-1.5 rounded-lg bg-white/10 hover:bg-white/20 disabled:opacity-50 px-3 py-1.5 text-[11px] font-medium text-slate-100 cursor-pointer disabled:cursor-not-allowed"
                  >
                    <RefreshCw class="w-3.5 h-3.5 {updateState?.status === 'checking' ? 'animate-spin' : ''}" />
                    {updateState?.status === 'checking' ? 'A verificar...' : 'Procurar atualizações'}
                  </button>
                {/if}
              </div>
            </div>

            {#if updateState?.status === 'downloading'}
              <div class="h-1.5 w-full rounded-full bg-white/10 overflow-hidden">
                <div
                  class="h-full bg-emerald-400 transition-all duration-150"
                  style="width: {updateState.percent}%"
                ></div>
              </div>
            {/if}

            {#if updateState?.status === 'available' && updateState.releaseNotes}
              <div class="rounded-lg border border-white/10 bg-black/30 p-2.5 text-[11px] text-slate-300 whitespace-pre-wrap max-h-28 overflow-y-auto">
                {updateState.releaseNotes}
              </div>
            {/if}
          </div>
          {/if}

          <div class="rounded-xl border border-white/10 bg-white/[0.03] p-4 space-y-2.5">
            <div class="text-xs font-semibold text-white">Créditos</div>
            <p class="text-[11px] text-slate-300 leading-relaxed">
              Baseado no OpenCluely, de TechyCSR, com licença MIT. O OpenClueless é uma versão independente.
            </p>
            <button
              type="button"
              onclick={() => onOpenUrl?.('https://github.com/TechyCSR/OpenCluely')}
              class="rounded-lg bg-white/10 hover:bg-white/20 px-3 py-1.5 text-[11px] font-medium text-slate-100 cursor-pointer"
            >
              Projeto original
            </button>
          </div>

          {#if osLabels.isMac}
            <div class="rounded-xl border border-white/10 bg-white/[0.03] p-3.5 space-y-2 text-[11px] text-slate-400">
              <div class="flex items-center justify-between">
                <div class="text-[10px] font-semibold uppercase tracking-wider text-slate-300">macOS Permissions & Notes</div>
                {#if onRefreshMacosPermissions}
                  <button type="button" onclick={() => onRefreshMacosPermissions?.()} class="text-[10px] text-cyan-300 hover:underline cursor-pointer">
                    Atualizar
                  </button>
                {/if}
              </div>
              {#if macosPermissions}
                <div class="flex flex-wrap gap-2 text-[10px]">
                  <button
                    type="button"
                    onclick={() => onRequestMacosPermission?.('screen')}
                    class="rounded-lg border border-white/10 bg-black/30 px-2.5 py-1 hover:border-cyan-400/40 cursor-pointer"
                  >
                    Screen Recording: <span class={macosPermissions.screenRecording ? 'text-emerald-300' : 'text-amber-300'}>{macosPermissions.screenRecording ? 'Permitido' : 'Permitir'}</span>
                  </button>
                  <button
                    type="button"
                    onclick={() => onRequestMacosPermission?.('microphone')}
                    class="rounded-lg border border-white/10 bg-black/30 px-2.5 py-1 hover:border-cyan-400/40 cursor-pointer"
                  >
                    Microphone: <span class={macosPermissions.microphone === 'granted' ? 'text-emerald-300' : 'text-amber-300'}>{macosPermissions.microphone === 'granted' ? 'Permitido' : macosPermissions.microphone}</span>
                  </button>
                  <button
                    type="button"
                    onclick={() => onRequestMacosPermission?.('accessibility')}
                    class="rounded-lg border border-white/10 bg-black/30 px-2.5 py-1 hover:border-cyan-400/40 cursor-pointer"
                  >
                    Accessibility (Auto-Type): <span class={macosPermissions.accessibility ? 'text-emerald-300' : 'text-amber-300'}>{macosPermissions.accessibility ? 'Permitido' : 'Permitir'}</span>
                  </button>
                </div>
              {/if}
              <p>
                <strong class="text-slate-200">Accessibility Fallback:</strong> If Accessibility is not enabled for Auto-Type, OpenCluely copies your snippet automatically so you can press <kbd class="font-mono text-slate-200">Cmd+V</kbd>.
              </p>
              <p>
                <strong class="text-slate-200">Gatekeeper on Direct Builds:</strong> If an unsigned <code class="font-mono">.dmg</code> build shows a Gatekeeper warning, right-click Open or run <code class="font-mono text-slate-200">xattr -cr /Applications/OpenCluely.app</code>.
              </p>
            </div>
          {:else}
            <!-- Windows Compatibility Notes -->
            <div class="rounded-xl border border-white/10 bg-white/[0.03] p-3.5 space-y-1.5 text-[11px] text-slate-400">
              <div class="text-[10px] font-semibold uppercase tracking-wider text-slate-300">Notas sobre o Windows</div>
              <p>
                O instalador não é assinado. Na primeira instalação, o SmartScreen pode pedir <em>Mais informações → Executar mesmo assim</em>.
              </p>
            </div>
          {/if}
        </div>
      {/if}
    </div>

    <!-- Footer -->
    <div class="px-4 py-2 border-t border-white/10 bg-black/25 flex items-center justify-between text-[10px] text-slate-500 shrink-0">
      <span title={privacy.detail} class={privacy.local ? 'text-emerald-300' : ''}>OpenClueless · {privacy.label}</span>
    </div>
  </div>
</div>
