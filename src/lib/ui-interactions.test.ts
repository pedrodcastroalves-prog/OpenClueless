// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { describe, expect, it, vi } from 'vitest';
import { defaultSettings } from '../stores/app.svelte';
import AnswerDeck from '../windows/AnswerDeck.svelte';
import CommandPill from '../windows/CommandPill.svelte';
import Onboarding from '../windows/Onboarding.svelte';
import SettingsDrawer from '../windows/SettingsDrawer.svelte';

// The pill tests drive the code-language controls, which only the coding profiles show.
const codingSettings = () => ({ ...structuredClone(defaultSettings), activeSkill: 'dsa' });

describe('DropdownMenu & CommandPill interactive flow', () => {
  it('can reopen dropdowns and pick options after auto-collapse signal', () => {
    const target = document.createElement('div');
    document.body.appendChild(target);

    const onSelectSkill = vi.fn();
    const onPopoverStateChange = vi.fn();
    const instance = mount(CommandPill, {
      target,
      props: {
        codingTools: true,
        settings: codingSettings(),
        stealth: {
          captureExcluded: true,
          nonActivating: true,
          layeredStripped: true,
          summary: 'ok',
        },
        listening: false,
        answerOpen: false,
        collapsePopoversTick: 1,
        onSnap: vi.fn(),
        onSnip: vi.fn(),
        onToggleMic: vi.fn(),
        onCycleAudioMode: vi.fn(),
        onSelectSkill,
        onSelectLanguage: vi.fn(),
        onToggleAnswer: vi.fn(),
        onToggleClickThrough: vi.fn(),
        onOpenSettings: vi.fn(),
        onHideAll: vi.fn(),
        onPopoverStateChange,
      },
    });
    flushSync();

    const getSkillTrigger = () =>
      Array.from(target.querySelectorAll('button')).find((b) =>
        b.textContent?.includes('DSA')
      ) as HTMLButtonElement;

    // 1. Open skill dropdown and pick an option even when collapsePopoversTick > 0!
    getSkillTrigger().click();
    flushSync();
    expect(target.querySelector('[role="listbox"]')).not.toBeNull();

    const sysDesignOpt = Array.from(target.querySelectorAll('[role="option"]')).find((b) =>
      b.textContent?.includes('System Design')
    ) as HTMLButtonElement;
    sysDesignOpt.click();
    flushSync();
    expect(onSelectSkill).toHaveBeenCalledWith('system_design');
    expect(target.querySelector('[role="listbox"]')).toBeNull();

    // 2. Reopening dropdown immediately afterwards MUST keep it open!
    getSkillTrigger().click();
    flushSync();
    expect(target.querySelector('[role="listbox"]')).not.toBeNull();

    unmount(instance);
    target.remove();
  });

  it('includes Pseudo Code in the language dropdown and selects pseudocode', () => {
    const target = document.createElement('div');
    document.body.appendChild(target);

    const onSelectLanguage = vi.fn();
    const instance = mount(CommandPill, {
      target,
      props: {
        codingTools: true,
        settings: codingSettings(),
        stealth: {
          captureExcluded: true,
          nonActivating: true,
          layeredStripped: true,
          summary: 'ok',
        },
        listening: false,
        answerOpen: false,
        collapsePopoversTick: 0,
        onSnap: vi.fn(),
        onSnip: vi.fn(),
        onToggleMic: vi.fn(),
        onCycleAudioMode: vi.fn(),
        onSelectSkill: vi.fn(),
        onSelectLanguage,
        onToggleAnswer: vi.fn(),
        onToggleClickThrough: vi.fn(),
        onOpenSettings: vi.fn(),
        onHideAll: vi.fn(),
        onPopoverStateChange: vi.fn(),
      },
    });
    flushSync();

    const langTrigger = Array.from(target.querySelectorAll('button')).find((b) =>
      b.textContent?.includes('C++')
    ) as HTMLButtonElement;
    langTrigger.click();
    flushSync();

    const pseudoOpt = Array.from(target.querySelectorAll('[role="option"]')).find((b) =>
      b.textContent?.includes('Pseudo Code')
    ) as HTMLButtonElement;
    expect(pseudoOpt).toBeTruthy();
    pseudoOpt.click();
    flushSync();

    expect(onSelectLanguage).toHaveBeenCalledWith('pseudocode');

    unmount(instance);
    target.remove();
  });
});

describe('SettingsDrawer tabs & API key UI', () => {
  it('switches across all settings tabs and saves API keys', () => {
    const target = document.createElement('div');
    document.body.appendChild(target);

    const onSaveKey = vi.fn();
    const instance = mount(SettingsDrawer, {
      target,
      props: {
        codingTools: true,
        settings: codingSettings(),
        stealth: {
          captureExcluded: true,
          nonActivating: true,
          layeredStripped: true,
          summary: 'ok',
        },
        apiKeysConfigured: {},
        whisperModels: [],
        downloadProgress: null,
        profile: { resumeSummary: '', targetRole: '', jobDescription: '' },
        onSave: vi.fn(),
        onSaveKey,
        onDownloadWhisper: vi.fn(),
        onSaveProfile: vi.fn(),
        onClose: vi.fn(),
        onQuit: vi.fn(),
      },
    });
    flushSync();

    const findTab = (label: string) =>
      Array.from(target.querySelectorAll('button')).find((b) =>
        b.textContent?.includes(label)
      ) as HTMLButtonElement;

    findTab('Áudio').click();
    flushSync();
    expect(target.textContent).toContain('Transcrição');

    findTab('Perfil').click();
    flushSync();
    expect(target.textContent).toContain('Sobre ti (opcional)');

    findTab('Privacidade').click();
    flushSync();
    expect(target.textContent).toContain('Atalhos');

    findTab('Modelos de IA').click();
    flushSync();
    expect(target.textContent).toContain('Google Gemini');
    expect(target.textContent).toContain('OpenAI');
    expect(target.textContent).toContain('Anthropic Claude');

    const claudeInput = target.querySelector('input[type="password"]') as HTMLInputElement;
    claudeInput.value = 'test-claude-key';
    claudeInput.dispatchEvent(new Event('input', { bubbles: true }));
    const saveBtn = Array.from(target.querySelectorAll('button')).find(
      (b) => b.textContent?.trim() === 'Guardar'
    ) as HTMLButtonElement;
    saveBtn.click();
    flushSync();
    expect(onSaveKey).toHaveBeenCalledWith('anthropic', 'test-claude-key');

    unmount(instance);
    target.remove();
  });
});

describe('Onboarding Step 2 API key setup', () => {
  it('allows selecting provider and saving API key directly in onboarding', () => {
    const target = document.createElement('div');
    document.body.appendChild(target);

    const onSaveKey = vi.fn();
    const onOpenUrl = vi.fn();
    const instance = mount(Onboarding, {
      target,
      props: {
        settings: codingSettings(),
        stealth: {
          captureExcluded: true,
          nonActivating: true,
          layeredStripped: true,
          summary: 'ok',
        },
        apiKeysConfigured: {},
        onSaveKey,
        onOpenUrl,
        onFinish: vi.fn(),
      },
    });
    flushSync();

    expect(target.textContent).toContain('OpenClueless');
    expect(target.querySelector('.opaque-mode')).not.toBeNull();
    expect(target.textContent).toContain('A preparar o OpenClueless');
    const skipBtn = Array.from(target.querySelectorAll('button')).find((b) =>
      b.textContent?.includes('Saltar')
    ) as HTMLButtonElement;
    skipBtn.click();
    flushSync();
    expect(target.textContent).toContain('Fora da partilha de ecrã');
    expect(target.textContent).toContain('Áudio no teu PC');
    expect(target.textContent).toContain('Janela discreta');
    expect(target.textContent).toContain('Os teus documentos');

    const continueBtn = Array.from(target.querySelectorAll('button')).find((b) =>
      b.textContent?.includes('Continuar')
    ) as HTMLButtonElement;
    continueBtn.click();
    flushSync();

    expect(target.textContent).toContain('Chave da API (Anthropic Claude)');
    const keyInput = target.querySelector('input[type="password"]') as HTMLInputElement;
    keyInput.value = 'sk-ant-demo-test-key';
    keyInput.dispatchEvent(new Event('input', { bubbles: true }));
    flushSync();

    const saveKeyBtn = Array.from(target.querySelectorAll('button')).find((b) =>
      b.textContent?.includes('Guardar')
    ) as HTMLButtonElement;
    saveKeyBtn.click();
    flushSync();

    expect(onSaveKey).toHaveBeenCalledWith('anthropic', 'sk-ant-demo-test-key');

    unmount(instance);
    target.remove();
  });
});

describe('AnswerDeck auto-type Play/Pause/End & Pill settings click', () => {
  it('renders Pause/Play/End buttons during auto-type and dispatches callbacks', () => {
    const target = document.createElement('div');
    document.body.appendChild(target);

    const onPauseAutoType = vi.fn();
    const onStopAutoType = vi.fn();
    const instance = mount(AnswerDeck, {
      target,
      props: {
        codingTools: true,
        settings: codingSettings(),
        entries: [
          {
            id: '1',
            prompt: 'solve',
            source: 'screen',
            skillId: 'dsa',
            content: '```cpp\nint x = 1;\n```',
            streaming: false,
            createdAt: Date.now(),
          },
        ],
        activeIndex: 0,
        liveTranscript: null,
        typerStatus: { state: 'typing', typedChars: 4, totalChars: 10 },
        onChangeIndex: vi.fn(),
        onSubmitFollowUp: vi.fn(),
        onSolveTranscript: vi.fn(),
        onCopyText: vi.fn(),
        onAutoTypeText: vi.fn(),
        onPauseAutoType,
        onResumeAutoType: vi.fn(),
        onStopAutoType,
        onClearHistory: vi.fn(),
        onClose: vi.fn(),
        onInputFocusChange: vi.fn(),
      },
    });
    flushSync();

    expect(target.textContent).toContain('4/10');
    const pauseBtn = target.querySelector('button[title="Pause auto-typing"]') as HTMLButtonElement;
    const stopBtn = target.querySelector('button[title="End auto-typing (Esc)"]') as HTMLButtonElement;
    expect(pauseBtn).not.toBeNull();
    expect(stopBtn).not.toBeNull();
    pauseBtn.click();
    stopBtn.click();
    expect(onPauseAutoType).toHaveBeenCalledTimes(1);
    expect(onStopAutoType).toHaveBeenCalledTimes(1);

    unmount(instance);
    target.remove();

    // Verify Play (Resume) button when paused
    const pausedTarget = document.createElement('div');
    document.body.appendChild(pausedTarget);
    const onResumeAutoType = vi.fn();
    const pausedInstance = mount(AnswerDeck, {
      target: pausedTarget,
      props: {
        settings: codingSettings(),
        entries: [],
        activeIndex: 0,
        liveTranscript: null,
        typerStatus: { state: 'paused', typedChars: 4, totalChars: 10 },
        onChangeIndex: vi.fn(),
        onSubmitFollowUp: vi.fn(),
        onSolveTranscript: vi.fn(),
        onCopyText: vi.fn(),
        onAutoTypeText: vi.fn(),
        onPauseAutoType: vi.fn(),
        onResumeAutoType,
        onStopAutoType: vi.fn(),
        onClearHistory: vi.fn(),
        onClose: vi.fn(),
        onInputFocusChange: vi.fn(),
      },
    });
    flushSync();

    expect(pausedTarget.textContent).toContain('Em pausa');
    const playBtn = pausedTarget.querySelector('button[title="Resume auto-typing (Play)"]') as HTMLButtonElement;
    expect(playBtn).not.toBeNull();
    playBtn.click();
    expect(onResumeAutoType).toHaveBeenCalledTimes(1);

    unmount(pausedInstance);
    pausedTarget.remove();
  });

  it('triggers Settings and Snip buttons cleanly and collapses open menus', () => {
    const target = document.createElement('div');
    document.body.appendChild(target);

    const onOpenSettings = vi.fn();
    const onSnip = vi.fn();
    const onPopoverStateChange = vi.fn();
    const instance = mount(CommandPill, {
      target,
      props: {
        codingTools: true,
        settings: codingSettings(),
        stealth: {
          captureExcluded: true,
          nonActivating: true,
          layeredStripped: true,
          summary: 'ok',
        },
        listening: false,
        answerOpen: false,
        collapsePopoversTick: 0,
        onSnap: vi.fn(),
        onSnip,
        onToggleMic: vi.fn(),
        onCycleAudioMode: vi.fn(),
        onSelectSkill: vi.fn(),
        onSelectLanguage: vi.fn(),
        onToggleAnswer: vi.fn(),
        onToggleClickThrough: vi.fn(),
        onOpenSettings,
        onHideAll: vi.fn(),
        onPopoverStateChange,
      },
    });
    flushSync();

    const skillBtn = Array.from(target.querySelectorAll('button')).find((b) =>
      b.textContent?.includes('DSA')
    ) as HTMLButtonElement;
    skillBtn.click();
    flushSync();
    expect(target.querySelector('[role="listbox"]')).not.toBeNull();

    const settingsBtn = Array.from(target.querySelectorAll('button')).find((b) =>
      b.title.includes('Definições')
    ) as HTMLButtonElement;
    settingsBtn.click();
    flushSync();
    expect(onOpenSettings).toHaveBeenCalledTimes(1);
    expect(target.querySelector('[role="listbox"]')).toBeNull();

    const snipBtn = Array.from(target.querySelectorAll('button')).find((b) =>
      b.title.includes('Perguntar sobre uma área')
    ) as HTMLButtonElement;
    snipBtn.click();
    flushSync();
    expect(onSnip).toHaveBeenCalledTimes(1);

    unmount(instance);
    target.remove();
  });
});

describe('Single-session AnswerDeck, Voice Input, Guide & Logs, and Whisper controls', () => {
  it('renders single-session multi-source turns, loading state, voice button, and New Session', () => {
    const target = document.createElement('div');
    document.body.appendChild(target);

    const onToggleMic = vi.fn();
    const onClearHistory = vi.fn();
    const onOpenUrl = vi.fn();
    const onCopyText = vi.fn();
    const onAutoTypeText = vi.fn();
    const onSelectSession = vi.fn();
    const onCreateSession = vi.fn();
    const onDeleteSession = vi.fn();
    const sessionEntries = [
      {
        id: 't1',
        prompt: 'Screen problem',
        source: 'screen' as const,
        skillId: 'dsa',
        content: 'Use two pointers.\n\n```python\ndef two_sum(nums, target):\n    return [0, 1]\n```',
        streaming: false,
        createdAt: Date.now() - 1000,
      },
      {
        id: 't2',
        prompt: 'Capturing selected region and analyzing...',
        source: 'snip' as const,
        skillId: 'dsa',
        content: '',
        streaming: true,
        createdAt: Date.now(),
      },
    ];
    const instance = mount(AnswerDeck, {
      target,
      props: {
        codingTools: true,
        settings: codingSettings(),
        sessions: [
          { id: 'c1', title: 'Conversa 1', createdAt: 1, updatedAt: 1, entries: [] },
          { id: 'c2', title: 'Chat 2', createdAt: 2, updatedAt: 2, entries: sessionEntries },
        ],
        activeSessionId: 'c2',
        entries: sessionEntries,
        activeIndex: 1,
        liveTranscript: null,
        listening: false,
        onSelectSession,
        onCreateSession,
        onDeleteSession,
        onChangeIndex: vi.fn(),
        onSubmitFollowUp: vi.fn(),
        onSolveTranscript: vi.fn(),
        onToggleMic,
        onOpenUrl,
        onCopyText,
        onAutoTypeText,
        onClearHistory,
        onClose: vi.fn(),
        onInputFocusChange: vi.fn(),
      },
    });
    flushSync();

    expect(target.textContent).toContain('Use two pointers.');
    expect(target.textContent).toContain('Recorte');
    expect(target.textContent).toContain('A preparar a resposta...');
    expect(target.textContent).toContain('Código');
    expect(target.textContent).toContain('def two_sum');
    expect(target.querySelector('.prose-hud')?.textContent).not.toContain('def two_sum');
    expect(target.textContent).toContain('2/2 · Chat 2');

    const prevChatBtn = target.querySelector('button[title="Conversa anterior"]') as HTMLButtonElement;
    prevChatBtn.click();
    expect(onSelectSession).toHaveBeenCalledWith('c1');

    const micBtn = target.querySelector('button[title*="Ouvir a chamada"]') as HTMLButtonElement;
    micBtn.click();
    expect(onToggleMic).toHaveBeenCalledTimes(1);

    const sidebarCopyBtn = Array.from(target.querySelectorAll('aside button')).find((b) =>
      b.textContent?.trim() === 'Copiar'
    ) as HTMLButtonElement;
    sidebarCopyBtn.click();
    expect(onCopyText).toHaveBeenCalledWith('def two_sum(nums, target):\n    return [0, 1]');

    const sidebarTypeBtn = Array.from(target.querySelectorAll('aside button')).find((b) =>
      b.textContent?.trim() === 'Type'
    ) as HTMLButtonElement;
    sidebarTypeBtn.click();
    expect(onAutoTypeText).toHaveBeenCalledWith('def two_sum(nums, target):\n    return [0, 1]');

    const toggleCodeBtn = Array.from(target.querySelectorAll('button')).find((b) =>
      b.textContent?.includes('Código (1)')
    ) as HTMLButtonElement;
    toggleCodeBtn.click();
    flushSync();
    expect(target.querySelector('aside')).toBeNull();
    expect(target.querySelector('.prose-hud')?.textContent).toContain('def two_sum');
    toggleCodeBtn.click();
    flushSync();
    expect(target.querySelector('aside')).not.toBeNull();
    expect(target.querySelector('.prose-hud')?.textContent).not.toContain('def two_sum');

    const newChatBtn = Array.from(target.querySelectorAll('button')).find((b) =>
      b.textContent?.includes('Nova conversa')
    ) as HTMLButtonElement;
    newChatBtn.click();
    expect(onCreateSession).toHaveBeenCalledTimes(1);

    const deleteChatBtn = target.querySelector('button[title="Apagar esta conversa"]') as HTMLButtonElement;
    deleteChatBtn.click();
    expect(onDeleteSession).toHaveBeenCalledWith('c2');

    // The original author is credited in Settings > Sobre, not in every window.
    expect(target.textContent).not.toContain('@TechyCSR');

    unmount(instance);
    target.remove();
  });

  it('opens Guide & Logs tab and exposes Pause/Cancel on Whisper download', () => {
    const target = document.createElement('div');
    document.body.appendChild(target);

    const onPauseDownload = vi.fn();
    const onCancelDownload = vi.fn();
    const onRefreshLogs = vi.fn();
    const onOpenUrl = vi.fn();
    const onResetDefaults = vi.fn();
    const onRestartOnboarding = vi.fn();
    const instance = mount(SettingsDrawer, {
      target,
      props: {
        codingTools: true,
        settings: codingSettings(),
        stealth: {
          captureExcluded: true,
          nonActivating: true,
          layeredStripped: true,
          summary: 'ok',
        },
        apiKeysConfigured: {},
        whisperModels: [],
        downloadProgress: {
          modelId: 'small.q5_0',
          downloadedBytes: 5_242_880,
          totalBytes: 10_485_760,
          percent: 50,
          done: false,
          status: 'downloading',
          error: null,
        },
        profile: { resumeSummary: '', targetRole: '', jobDescription: '' },
        logs: [
          { id: 1, timestampMs: 1700000000000, level: 'ERROR', source: 'ai::router', message: 'test err' },
        ],
        onSave: vi.fn(),
        onSaveKey: vi.fn(),
        onDownloadWhisper: vi.fn(),
        onPauseDownload,
        onResumeDownload: vi.fn(),
        onCancelDownload,
        onRefreshLogs,
        onClearLogs: vi.fn(),
        onCopyText: vi.fn(),
        onOpenUrl,
        onSaveProfile: vi.fn(),
        onResetDefaults,
        onRestartOnboarding,
        onClose: vi.fn(),
        onQuit: vi.fn(),
      },
    });
    flushSync();

    expect(target.querySelector('button[title="Start from the Onboarding setup screen"]')).toBeNull();
    const resetBtn = target.querySelector('button[aria-label="Repor definições"]') as HTMLButtonElement;
    expect(resetBtn.dataset.expanded).toBe('false');
    resetBtn.dispatchEvent(new MouseEvent('mouseenter'));
    flushSync();
    expect(resetBtn.dataset.expanded).toBe('true');
    expect(target.querySelector('button[aria-label="Sair do OpenClueless"]')).not.toBeNull();
    resetBtn.click();
    flushSync();
    expect(onResetDefaults).not.toHaveBeenCalled();
    expect(resetBtn.textContent).toContain('Carrega outra vez para repor');
    const now = vi.spyOn(Date, 'now').mockReturnValue(Date.now() + 1000);
    resetBtn.click();
    now.mockRestore();
    flushSync();
    expect(onResetDefaults).toHaveBeenCalledTimes(1);
    expect(target.textContent).toContain('Definições repostas');

    const voiceTab = Array.from(target.querySelectorAll('button')).find((b) =>
      b.textContent?.includes('Áudio')
    ) as HTMLButtonElement;
    voiceTab.click();
    flushSync();

    const infoBtn = target.querySelector('button[title="O que faz?"]') as HTMLButtonElement;
    expect(infoBtn).not.toBeNull();
    infoBtn.click();
    flushSync();
    expect(target.textContent).toContain('o áudio não sai de lá');

    const pauseBtn = Array.from(target.querySelectorAll('button')).find((b) =>
      b.textContent?.includes('Pausa')
    ) as HTMLButtonElement;
    const cancelBtn = Array.from(target.querySelectorAll('button')).find((b) =>
      b.textContent?.includes('Cancelar')
    ) as HTMLButtonElement;
    pauseBtn.click();
    cancelBtn.click();
    expect(onPauseDownload).toHaveBeenCalledTimes(1);
    expect(onCancelDownload).toHaveBeenCalledTimes(1);

    const logsTab = Array.from(target.querySelectorAll('button')).find((b) =>
      b.textContent?.includes('Guia e registos')
    ) as HTMLButtonElement;
    logsTab.click();
    flushSync();
    expect(onRefreshLogs).toHaveBeenCalledTimes(1);
    expect(target.textContent).toContain('Como começar');
    expect(target.textContent).toContain('test err');

    const onboardingBtn = Array.from(target.querySelectorAll('button')).find((b) =>
      b.textContent?.includes('Repetir assistente')
    ) as HTMLButtonElement;
    onboardingBtn.click();
    expect(onRestartOnboarding).toHaveBeenCalledTimes(1);

    const aboutTab = Array.from(target.querySelectorAll('button')).find((b) =>
      b.textContent?.trim() === 'Sobre'
    ) as HTMLButtonElement;
    aboutTab.click();
    flushSync();
    expect(target.textContent).toContain('OpenClueless');
    const creditBtn = Array.from(target.querySelectorAll('button')).find((b) =>
      b.textContent?.includes('Projeto original')
    ) as HTMLButtonElement;
    creditBtn.click();
    expect(onOpenUrl).toHaveBeenCalledWith('https://github.com/TechyCSR/OpenCluely');

    unmount(instance);
    target.remove();
  });

  it('closes first DropdownMenu when clicking sibling menu and prevents Escape from closing Settings', () => {
    const target = document.createElement('div');
    document.body.appendChild(target);

    const onClose = vi.fn();
    const pillInstance = mount(CommandPill, {
      target,
      props: {
        codingTools: true,
        settings: codingSettings(),
        stealth: {
          captureExcluded: true,
          nonActivating: true,
          layeredStripped: true,
          summary: 'ok',
        },
        listening: false,
        answerOpen: false,
        onSnap: vi.fn(),
        onSnip: vi.fn(),
        onToggleMic: vi.fn(),
        onCycleAudioMode: vi.fn(),
        onSelectSkill: vi.fn(),
        onSelectLanguage: vi.fn(),
        onToggleAnswer: vi.fn(),
        onToggleClickThrough: vi.fn(),
        onOpenSettings: vi.fn(),
        onHideAll: vi.fn(),
        onPopoverStateChange: vi.fn(),
      },
    });
    flushSync();

    const skillBtn = Array.from(target.querySelectorAll('button')).find((b) => b.textContent?.includes('DSA')) as HTMLButtonElement;
    const langBtn = Array.from(target.querySelectorAll('button')).find((b) => b.textContent?.includes('C++')) as HTMLButtonElement;
    skillBtn.click();
    flushSync();
    expect(target.querySelectorAll('[role="listbox"]')).toHaveLength(1);

    // Clicking sibling Language button must dismiss Skill dropdown first (pointerdown reaches document).
    langBtn.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true }));
    langBtn.click();
    flushSync();
    expect(target.querySelectorAll('[role="listbox"]')).toHaveLength(1);

    unmount(pillInstance);
    target.innerHTML = '';

    const settingsInstance = mount(SettingsDrawer, {
      target,
      props: {
        codingTools: true,
        settings: codingSettings(),
        stealth: {
          captureExcluded: true,
          nonActivating: true,
          layeredStripped: true,
          summary: 'ok',
        },
        apiKeysConfigured: {},
        whisperModels: [],
        downloadProgress: null,
        profile: { resumeSummary: '', targetRole: '', jobDescription: '' },
        onSave: vi.fn(),
        onSaveKey: vi.fn(),
        onDownloadWhisper: vi.fn(),
        onSaveProfile: vi.fn(),
        onClose,
        onQuit: vi.fn(),
      },
    });
    flushSync();

    const voiceTab = Array.from(target.querySelectorAll('button')).find((b) =>
      b.textContent?.includes('Áudio')
    ) as HTMLButtonElement;
    voiceTab.click();
    flushSync();

    const engineBtn = Array.from(target.querySelectorAll('button')).find((b) =>
      b.textContent?.includes('Local, no PC')
    ) as HTMLButtonElement;
    engineBtn.click();
    flushSync();
    expect(target.querySelector('[role="listbox"]')).not.toBeNull();

    document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
    flushSync();
    expect(target.querySelector('[role="listbox"]')).toBeNull();
    expect(onClose).not.toHaveBeenCalled();

    unmount(settingsInstance);
    target.remove();
  });

  it('marks blocked mic/snap/snip controls aria-disabled and renders Set in Settings alert banner', () => {
    const target = document.createElement('div');
    document.body.appendChild(target);

    const onToggleMic = vi.fn();
    const onOpenSettings = vi.fn();
    const onDismissFeedback = vi.fn();
    const instance = mount(CommandPill, {
      target,
      props: {
        codingTools: true,
        settings: codingSettings(),
        stealth: {
          captureExcluded: true,
          nonActivating: true,
          layeredStripped: true,
          summary: 'ok',
        },
        listening: false,
        answerOpen: false,
        voiceBlockedReason: 'Voice model (small.q5_0) not downloaded. Open Settings -> Audio & Whisper.',
        aiBlockedReason: 'AI API key not set (Gemini). Open Settings -> AI Models.',
        dropFeedback: 'Voice model (small.q5_0) not downloaded. Open Settings -> Audio & Whisper.',
        onSnap: vi.fn(),
        onSnip: vi.fn(),
        onToggleMic,
        onCycleAudioMode: vi.fn(),
        onSelectSkill: vi.fn(),
        onSelectLanguage: vi.fn(),
        onToggleAnswer: vi.fn(),
        onToggleClickThrough: vi.fn(),
        onOpenSettings,
        onHideAll: vi.fn(),
        onPopoverStateChange: vi.fn(),
        onDismissFeedback,
      },
    });
    flushSync();

    const snapBtn = target.querySelector('button[title*="AI API key not set"]') as HTMLButtonElement;
    const micBtn = target.querySelector('button[title*="Voice model (small.q5_0) not downloaded"]') as HTMLButtonElement;
    expect(snapBtn.getAttribute('aria-disabled')).toBe('true');
    expect(micBtn.getAttribute('aria-disabled')).toBe('true');

    micBtn.click();
    expect(onToggleMic).toHaveBeenCalledTimes(1);

    const alert = target.querySelector('[role="alert"]') as HTMLElement;
    expect(alert.textContent).toContain('Voice model (small.q5_0) not downloaded');

    const settingsBtn = Array.from(alert.querySelectorAll('button')).find((b) =>
      b.textContent?.includes('Abrir definições')
    ) as HTMLButtonElement;
    settingsBtn.click();
    expect(onDismissFeedback).toHaveBeenCalledTimes(1);
    expect(onOpenSettings).toHaveBeenCalledTimes(1);

    unmount(instance);
    target.remove();
  });

  it('shows live auto-type countdown in AnswerDeck and customizable delay slider in SettingsDrawer', () => {
    const target = document.createElement('div');
    document.body.appendChild(target);

    const onResumeAutoType = vi.fn();
    const onStopAutoType = vi.fn();
    const deck = mount(AnswerDeck, {
      target,
      props: {
        codingTools: true,
        settings: codingSettings(),
        entries: [],
        activeIndex: 0,
        liveTranscript: null,
        typerStatus: { state: 'countdown', typedChars: 0, totalChars: 42, remainingSecs: 5 },
        onChangeIndex: vi.fn(),
        onSubmitFollowUp: vi.fn(),
        onSolveTranscript: vi.fn(),
        onCopyText: vi.fn(),
        onAutoTypeText: vi.fn(),
        onResumeAutoType,
        onStopAutoType,
        onClearHistory: vi.fn(),
        onClose: vi.fn(),
        onInputFocusChange: vi.fn(),
      },
    });
    flushSync();

    expect(target.textContent).toContain('Starting in 5s');
    const skipBtn = target.querySelector('button[title="Start typing immediately"]') as HTMLButtonElement;
    skipBtn.click();
    expect(onResumeAutoType).toHaveBeenCalledTimes(1);

    const stopBtn = target.querySelector('button[title="End auto-typing (Esc)"]') as HTMLButtonElement;
    stopBtn.click();
    expect(onStopAutoType).toHaveBeenCalledTimes(1);

    unmount(deck);
    target.innerHTML = '';

    const onSave = vi.fn();
    const settingsUi = mount(SettingsDrawer, {
      target,
      props: {
        codingTools: true,
        settings: codingSettings(),
        stealth: {
          captureExcluded: true,
          nonActivating: true,
          layeredStripped: true,
          summary: 'ok',
        },
        apiKeysConfigured: {},
        whisperModels: [],
        downloadProgress: null,
        profile: { resumeSummary: '', targetRole: '', jobDescription: '' },
        onSave,
        onSaveKey: vi.fn(),
        onDownloadWhisper: vi.fn(),
        onSaveProfile: vi.fn(),
        onClose: vi.fn(),
        onQuit: vi.fn(),
      },
    });
    flushSync();

    const skillsTab = Array.from(target.querySelectorAll('button')).find((b) =>
      b.textContent?.includes('Perfil')
    ) as HTMLButtonElement;
    skillsTab.click();
    flushSync();

    expect(target.textContent).toContain('Auto-Type Countdown (5s)');

    unmount(settingsUi);
    target.remove();
  });

  it('keeps Experimental badge only on Auto-Watch and toggles Tap-to-Type snippet checkbox without badge', () => {
    const target = document.createElement('div');
    document.body.appendChild(target);

    const settingsUi = mount(SettingsDrawer, {
      target,
      props: {
        codingTools: true,
        settings: codingSettings(),
        stealth: {
          captureExcluded: true,
          nonActivating: true,
          layeredStripped: true,
          summary: 'ok',
        },
        apiKeysConfigured: {},
        whisperModels: [],
        downloadProgress: null,
        profile: { resumeSummary: '', targetRole: '', jobDescription: '' },
        onSave: vi.fn(),
        onSaveKey: vi.fn(),
        onDownloadWhisper: vi.fn(),
        onSaveProfile: vi.fn(),
        onClose: vi.fn(),
        onQuit: vi.fn(),
      },
    });
    flushSync();

    const skillsTab = Array.from(target.querySelectorAll('button')).find((b) =>
      b.textContent?.includes('Perfil')
    ) as HTMLButtonElement;
    skillsTab.click();
    flushSync();

    expect(target.textContent).toContain('Auto-Watch Screen Changes');
    expect(target.textContent).toContain('Tap-to-Type Mode');
    const expBadges = Array.from(target.querySelectorAll('span')).filter(
      (el) => el.textContent?.trim() === 'Experimental'
    );
    expect(expBadges).toHaveLength(1);
    const tapHeading = Array.from(target.querySelectorAll('span')).find(
      (el) => el.textContent?.trim() === 'Tap-to-Type Mode'
    );
    expect(tapHeading?.parentElement?.textContent).not.toContain('Experimental');

    unmount(settingsUi);
    target.innerHTML = '';

    const snippetCode = 'def solve():\n    return 42';
    const entries = [
      {
        id: '1',
        prompt: 'solve',
        source: 'screen' as const,
        skillId: 'dsa' as const,
        content: `\`\`\`python\n${snippetCode}\n\`\`\``,
        streaming: false,
        createdAt: Date.now(),
      },
    ];

    const hiddenDeck = mount(AnswerDeck, {
      target,
      props: {
        codingTools: true,
        settings: { ...codingSettings(), typerTapEnabled: false },
        entries,
        activeIndex: 0,
        liveTranscript: null,
        typerStatus: { state: 'idle', typedChars: 0, totalChars: 0 },
        onChangeIndex: vi.fn(),
        onSubmitFollowUp: vi.fn(),
        onSolveTranscript: vi.fn(),
        onCopyText: vi.fn(),
        onAutoTypeText: vi.fn(),
        onStartTapType: vi.fn(),
        onStopAutoType: vi.fn(),
        onClearHistory: vi.fn(),
        onClose: vi.fn(),
        onInputFocusChange: vi.fn(),
      },
    });
    flushSync();
    expect(target.querySelector('label[title*="Tap-to-Type"]')).toBeNull();
    unmount(hiddenDeck);
    target.innerHTML = '';

    const onStartTapType = vi.fn();
    const onStopAutoType = vi.fn();
    const enabledDeck = mount(AnswerDeck, {
      target,
      props: {
        codingTools: true,
        settings: { ...codingSettings(), typerTapEnabled: true },
        entries,
        activeIndex: 0,
        liveTranscript: null,
        typerStatus: { state: 'idle', typedChars: 0, totalChars: 0 },
        onChangeIndex: vi.fn(),
        onSubmitFollowUp: vi.fn(),
        onSolveTranscript: vi.fn(),
        onCopyText: vi.fn(),
        onAutoTypeText: vi.fn(),
        onStartTapType,
        onStopAutoType,
        onClearHistory: vi.fn(),
        onClose: vi.fn(),
        onInputFocusChange: vi.fn(),
      },
    });
    flushSync();

    const tapCheckbox = target.querySelector(
      'label[title*="Tap-to-Type"] input[type="checkbox"]'
    ) as HTMLInputElement;
    expect(tapCheckbox).not.toBeNull();
    expect(tapCheckbox.checked).toBe(false);
    tapCheckbox.click();
    flushSync();
    expect(onStartTapType).toHaveBeenCalledWith(snippetCode);

    unmount(enabledDeck);
    target.innerHTML = '';

    const activeTapDeck = mount(AnswerDeck, {
      target,
      props: {
        codingTools: true,
        settings: { ...codingSettings(), typerTapEnabled: true },
        entries,
        activeIndex: 0,
        liveTranscript: null,
        typerStatus: { state: 'tap', typedChars: 3, totalChars: 20 },
        onChangeIndex: vi.fn(),
        onSubmitFollowUp: vi.fn(),
        onSolveTranscript: vi.fn(),
        onCopyText: vi.fn(),
        onAutoTypeText: vi.fn(),
        onStartTapType,
        onStopAutoType,
        onClearHistory: vi.fn(),
        onClose: vi.fn(),
        onInputFocusChange: vi.fn(),
      },
    });
    flushSync();

    expect(target.textContent).toContain('Tap 3/20');
    const activeCheckbox = target.querySelector(
      'label[title*="Tap-to-Type"] input[type="checkbox"]'
    ) as HTMLInputElement;
    expect(activeCheckbox.checked).toBe(true);
    activeCheckbox.click();
    flushSync();
    expect(onStopAutoType).toHaveBeenCalledTimes(1);

    unmount(activeTapDeck);
    target.remove();
  });

  it('surfaces update indicator in CommandPill, Settings header, and About section', () => {
    const target = document.createElement('div');
    document.body.appendChild(target);

    const onOpenUpdateSettings = vi.fn();
    const pill = mount(CommandPill, {
      target,
      props: {
        codingTools: true,
        settings: codingSettings(),
        stealth: {
          captureExcluded: true,
          nonActivating: true,
          layeredStripped: true,
          summary: 'ok',
        },
        listening: false,
        answerOpen: false,
        updateState: {
          currentVersion: '2.0.3',
          status: 'available',
          availableVersion: '2.0.4',
          releaseNotes: 'Auto-updater improvements',
          downloadedBytes: 0,
          totalBytes: null,
          percent: 0,
          canCancel: false,
        },
        onSnap: vi.fn(),
        onSnip: vi.fn(),
        onToggleMic: vi.fn(),
        onCycleAudioMode: vi.fn(),
        onSelectSkill: vi.fn(),
        onSelectLanguage: vi.fn(),
        onToggleAnswer: vi.fn(),
        onToggleClickThrough: vi.fn(),
        onOpenSettings: vi.fn(),
        onOpenUpdateSettings,
        onHideAll: vi.fn(),
        onPopoverStateChange: vi.fn(),
      },
    });
    flushSync();

    const pillUpdateBtn = target.querySelector(
      'button[title*="Nova versão v2.0.4 disponível"]'
    ) as HTMLButtonElement | null;
    expect(pillUpdateBtn).not.toBeNull();
    pillUpdateBtn!.click();
    expect(onOpenUpdateSettings).toHaveBeenCalledTimes(1);

    unmount(pill);
    target.innerHTML = '';

    const onCheckForUpdate = vi.fn();
    const onInstallUpdate = vi.fn();
    const onCancelUpdate = vi.fn();
    const settingsInstance = mount(SettingsDrawer, {
      target,
      props: {
        codingTools: true,
        settings: codingSettings(),
        stealth: {
          captureExcluded: true,
          nonActivating: true,
          layeredStripped: true,
          summary: 'ok',
        },
        apiKeysConfigured: {},
        whisperModels: [],
        downloadProgress: null,
        profile: { resumeSummary: '', targetRole: '', jobDescription: '' },
        updateState: {
          currentVersion: '2.0.3',
          status: 'available',
          availableVersion: '2.0.4',
          releaseNotes: 'Auto-updater improvements',
          downloadedBytes: 0,
          totalBytes: null,
          percent: 0,
          canCancel: false,
        },
        requestedTab: { tab: 'about', tick: 1 },
        onSave: vi.fn(),
        onSaveKey: vi.fn(),
        onDownloadWhisper: vi.fn(),
        onSaveProfile: vi.fn(),
        onCheckForUpdate,
        onInstallUpdate,
        onCancelUpdate,
        onClose: vi.fn(),
        onQuit: vi.fn(),
      },
    });
    flushSync();

    const headerInstall = target.querySelector(
      'button[title*="Nova versão"]'
    ) as HTMLButtonElement | null;
    expect(headerInstall).not.toBeNull();
    expect(headerInstall!.textContent).toContain('Instalar v2.0.4');
    headerInstall!.click();
    expect(onInstallUpdate).toHaveBeenCalledTimes(1);

    expect(target.textContent).toContain('Atualizações');
    expect(target.textContent).toContain('Auto-updater improvements');
    const checkBtn = Array.from(target.querySelectorAll('button')).find((b) =>
      b.textContent?.includes('Procurar atualizações')
    ) as HTMLButtonElement | undefined;
    expect(checkBtn).toBeDefined();
    checkBtn!.click();
    expect(onCheckForUpdate).toHaveBeenCalledTimes(1);

    unmount(settingsInstance);
    target.innerHTML = '';

    const downloadingSettings = mount(SettingsDrawer, {
      target,
      props: {
        codingTools: true,
        settings: codingSettings(),
        stealth: {
          captureExcluded: true,
          nonActivating: true,
          layeredStripped: true,
          summary: 'ok',
        },
        apiKeysConfigured: {},
        whisperModels: [],
        downloadProgress: null,
        profile: { resumeSummary: '', targetRole: '', jobDescription: '' },
        updateState: {
          currentVersion: '2.0.3',
          status: 'downloading',
          availableVersion: '2.0.4',
          downloadedBytes: 5 * 1024 * 1024,
          totalBytes: 10 * 1024 * 1024,
          percent: 50,
          canCancel: true,
        },
        requestedTab: { tab: 'about', tick: 2 },
        onSave: vi.fn(),
        onSaveKey: vi.fn(),
        onDownloadWhisper: vi.fn(),
        onSaveProfile: vi.fn(),
        onCheckForUpdate,
        onInstallUpdate,
        onCancelUpdate,
        onClose: vi.fn(),
        onQuit: vi.fn(),
      },
    });
    flushSync();

    expect(target.textContent).toContain('A atualizar 50%');
    const cancelBtn = Array.from(target.querySelectorAll('button')).find((b) =>
      b.textContent?.includes('Cancelar')
    ) as HTMLButtonElement | undefined;
    expect(cancelBtn).toBeDefined();
    cancelBtn!.click();
    expect(onCancelUpdate).toHaveBeenCalledTimes(1);

    unmount(downloadingSettings);
    target.innerHTML = '';

    const idleSettings = mount(SettingsDrawer, {
      target,
      props: {
        codingTools: true,
        settings: codingSettings(),
        stealth: {
          captureExcluded: true,
          nonActivating: true,
          layeredStripped: true,
          summary: 'ok',
        },
        apiKeysConfigured: {},
        whisperModels: [],
        downloadProgress: null,
        profile: { resumeSummary: '', targetRole: '', jobDescription: '' },
        updateState: {
          currentVersion: '2.0.3',
          status: 'idle',
          downloadedBytes: 0,
          totalBytes: null,
          percent: 0,
          canCancel: false,
        },
        onSave: vi.fn(),
        onSaveKey: vi.fn(),
        onDownloadWhisper: vi.fn(),
        onSaveProfile: vi.fn(),
        onCheckForUpdate,
        onInstallUpdate,
        onCancelUpdate,
        onClose: vi.fn(),
        onQuit: vi.fn(),
      },
    });
    flushSync();

    const headerCheckBtn = target.querySelector(
      'button[title="Check for the latest OpenCluely version"]'
    ) as HTMLButtonElement | null;
    expect(headerCheckBtn).not.toBeNull();
    expect(headerCheckBtn!.textContent).toContain('Procurar atualizações');
    headerCheckBtn!.click();
    expect(onCheckForUpdate).toHaveBeenCalledTimes(2);

    unmount(idleSettings);
    target.remove();
  });
});

describe('AnswerDeck cut answers', () => {
  it('keeps the streamed text visible above the error', () => {
    const target = document.createElement('div');
    document.body.appendChild(target);
    const instance = mount(AnswerDeck, {
      target,
      props: {
        codingTools: true,
        settings: codingSettings(),
        entries: [
          {
            id: 'cut-1',
            prompt: 'Design a rate limiter',
            source: 'chat',
            skillId: 'general',
            content: 'Use a token bucket per client key.',
            streaming: false,
            error: 'SSE stream error: connection reset',
            createdAt: Date.now(),
          },
          {
            id: 'failed-2',
            prompt: 'Explain sharding',
            source: 'chat',
            skillId: 'general',
            content: '',
            streaming: false,
            error: 'All AI routes failed: gemini: HTTP 429',
            createdAt: Date.now(),
          },
        ],
        activeIndex: 0,
        liveTranscript: null,
        onChangeIndex: vi.fn(),
        onSubmitFollowUp: vi.fn(),
        onSolveTranscript: vi.fn(),
        onCopyText: vi.fn(),
        onAutoTypeText: vi.fn(),
        onClearHistory: vi.fn(),
        onClose: vi.fn(),
        onInputFocusChange: vi.fn(),
      },
    });
    flushSync();

    const text = target.textContent ?? '';
    expect(text).toContain('Use a token bucket per client key.');
    expect(text).toContain('SSE stream error: connection reset');
    expect(text.indexOf('Use a token bucket')).toBeLessThan(text.indexOf('SSE stream error'));
    expect(text).toContain('All AI routes failed: gemini: HTTP 429');
    expect(text).not.toContain('Analyzing context');

    unmount(instance);
    target.remove();
  });
});
