import { PROVIDER_PRESETS } from './catalog';
import { clonePlain } from './clone';
import type { AppSettings, LlmProviderId, ProviderRoute } from './types';

export interface PrivacyStatus {
  /** True only when neither audio nor text leaves this computer. */
  local: boolean;
  label: string;
  detail: string;
}

function isLoopback(url: string | undefined): boolean {
  try {
    const host = new URL(url ?? '').hostname;
    return host === 'localhost' || host === '[::1]' || /^127\.\d+\.\d+\.\d+$/.test(host);
  } catch {
    return false;
  }
}

function presetOf(id: LlmProviderId) {
  return PROVIDER_PRESETS.find((p) => p.id === id);
}

function runsHere(route: ProviderRoute): boolean {
  if (route.provider !== 'ollama' && route.provider !== 'custom') return false;
  // Ollama also offers cloud models, which leave the computer through a local address.
  if (/[:-]cloud$/i.test(route.model.trim())) return false;
  return isLoopback(route.baseUrl ?? presetOf(route.provider)?.defaultBaseUrl);
}

/** Says where audio and text go with these settings. */
export function describePrivacy(settings: AppSettings): PrivacyStatus {
  const routes = settings.routes.filter((r) => r.enabled);
  const localAudio = settings.sttEngine === 'local_whisper';
  const cloud = routes.filter((r) => !runsHere(r)).map((r) => presetOf(r.provider)?.name ?? r.provider);
  const localSearch = settings.kbEmbedBackend !== 'ollama' || isLoopback(settings.kbOllamaUrl);

  if (localAudio && routes.length > 0 && cloud.length === 0 && localSearch) {
    return {
      local: true,
      label: '100% local e privado',
      detail: 'O áudio, os documentos e as respostas ficam neste PC.',
    };
  }
  const textGoesTo = [...cloud, ...(localSearch ? [] : ['um Ollama noutra máquina'])].join(', ');
  const audio = localAudio ? 'O áudio fica neste PC.' : 'O áudio é enviado para o serviço de transcrição escolhido.';
  const text = textGoesTo
    ? ` O texto da conversa e os excertos dos documentos vão para: ${textGoesTo}.`
    : routes.length === 0
      ? ' Ainda não há nenhuma IA ativa.'
      : '';
  return {
    local: false,
    label: localAudio ? 'Áudio local, respostas na nuvem' : 'Usa serviços na nuvem',
    detail: audio + text,
  };
}

/** Keeps audio, search and answers on this computer. */
export function localMode(settings: AppSettings): AppSettings {
  const next = clonePlain(settings);
  const preset = presetOf('ollama')!;
  next.sttEngine = 'local_whisper';
  next.routes = next.routes.map((r) => {
    if (r.provider !== 'ollama') return { ...r, enabled: false };
    const here = runsHere(r);
    return {
      ...r,
      enabled: true,
      model: here ? r.model : preset.defaultModel,
      baseUrl: here ? r.baseUrl : preset.defaultBaseUrl,
    };
  });
  if (!isLoopback(next.kbOllamaUrl)) next.kbOllamaUrl = preset.defaultBaseUrl!;
  return next;
}

/** Back to Claude for the answers. Transcription stays as it is. */
export function cloudMode(settings: AppSettings): AppSettings {
  const next = clonePlain(settings);
  next.routes = next.routes.map((r) => ({ ...r, enabled: r.provider === 'anthropic' }));
  return next;
}
