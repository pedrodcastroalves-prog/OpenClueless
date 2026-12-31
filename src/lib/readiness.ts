import type { AppSettings, LlmProviderId, WhisperModelSpec } from './types';

export interface FeatureReadiness {
  ready: boolean;
  shortReason: string;
  message: string;
  needsSettings: boolean;
}

const PROVIDER_LABELS: Record<LlmProviderId, string> = {
  gemini: 'Gemini',
  groq: 'Groq',
  openrouter: 'OpenRouter',
  openai: 'OpenAI',
  anthropic: 'Anthropic',
  ollama: 'Ollama',
  custom: 'Pessoal',
};

const READY_STATUS: FeatureReadiness = {
  ready: true,
  shortReason: '',
  message: '',
  needsSettings: false,
};

/** Checks whether the active speech-to-text engine has its local model or API key ready. */
export function checkVoiceReadiness(
  settings: AppSettings,
  apiKeysConfigured: Record<string, boolean>,
  whisperModels: WhisperModelSpec[]
): FeatureReadiness {
  switch (settings.sttEngine) {
    case 'local_whisper': {
      if (whisperModels.length > 0) {
        const spec = whisperModels.find((m) => m.id === settings.whisperModel);
        if (!spec?.installed) {
          return {
            ready: false,
            shortReason: 'Falta o modelo de voz',
            message: `Falta descarregar o modelo de voz (${settings.whisperModel}). Vai a Definições > Áudio.`,
            needsSettings: true,
          };
        }
      }
      return READY_STATUS;
    }
    case 'groq_whisper':
      if (!apiKeysConfigured.groq) {
        return {
          ready: false,
          shortReason: 'Falta a chave do Groq',
          message: 'Falta a chave do Groq para a voz. Junta-a em Definições > Modelos de IA, ou usa a transcrição local.',
          needsSettings: true,
        };
      }
      return READY_STATUS;
    case 'deepgram':
      if (!apiKeysConfigured.deepgram) {
        return {
          ready: false,
          shortReason: 'Falta a chave do Deepgram',
          message: 'Falta a chave do Deepgram. Junta-a em Definições > Áudio.',
          needsSettings: true,
        };
      }
      return READY_STATUS;
    case 'azure_rest':
      if (!apiKeysConfigured.azure_speech) {
        return {
          ready: false,
          shortReason: 'Falta a chave do Azure Speech',
          message: 'Falta a chave do Azure Speech. Junta-a em Definições > Áudio.',
          needsSettings: true,
        };
      }
      if (!apiKeysConfigured.azure_region) {
        return {
          ready: false,
          shortReason: 'Falta a região do Azure',
          message: 'Falta a região do Azure Speech (ex.: westeurope). Junta-a em Definições > Áudio.',
          needsSettings: true,
        };
      }
      return READY_STATUS;
    case 'gemini_live':
      if (!apiKeysConfigured.gemini) {
        return {
          ready: false,
          shortReason: 'Falta a chave do Gemini',
          message:
            'O Gemini Live usa a chave do Gemini. Junta-a em Definições > Modelos de IA, ou usa a transcrição local.',
          needsSettings: true,
        };
      }
      return READY_STATUS;
  }
}

const AI_KEY_PROVIDERS: LlmProviderId[] = [
  'gemini',
  'groq',
  'openrouter',
  'openai',
  'anthropic',
];

/** Checks whether ANY AI provider key is configured or Ollama/custom endpoint is active. */
export function checkAiReadiness(
  settings: AppSettings,
  apiKeysConfigured: Record<string, boolean>
): FeatureReadiness {
  if (AI_KEY_PROVIDERS.some((p) => Boolean(apiKeysConfigured[p]))) {
    return READY_STATUS;
  }

  const enabled = settings.routes.filter((r) => r.enabled);
  const candidates = enabled.length > 0 ? enabled : settings.routes;
  if (candidates.length === 0) {
    return {
      ready: false,
      shortReason: 'Nenhuma IA ativa',
      message: 'Nenhuma IA ativa. Escolhe uma em Definições > Modelos de IA.',
      needsSettings: true,
    };
  }

  const hasLocalRoute = enabled.some((route) => {
    if (route.provider === 'ollama') return true;
    if (route.provider === 'custom') {
      const base = route.baseUrl?.trim() ?? '';
      return base.length > 0 && base !== 'https://api.example.com/v1';
    }
    return false;
  });

  if (hasLocalRoute) return READY_STATUS;

  const primary = PROVIDER_LABELS[candidates[0].provider] ?? candidates[0].provider;
  return {
    ready: false,
    shortReason: `Falta a chave da API (${primary})`,
    message: `Falta a chave da API (${primary}). Junta-a em Definições > Modelos de IA, ou usa o Ollama.`,
    needsSettings: true,
  };
}

/** Returns true when an error message refers to missing Settings credentials or models. */
export function errorNeedsSettingsAction(err: string): boolean {
  const lower = err.toLowerCase();
  return (
    lower.includes('settings') ||
    lower.includes('definições') ||
    lower.includes('falta ') ||
    lower.includes('api key') ||
    lower.includes('chave da api') ||
    lower.includes('not downloaded') ||
    lower.includes('ainda não foi transferido') ||
    lower.includes('not set') ||
    lower.includes('nenhuma ia respondeu') ||
    lower.includes('401') ||
    lower.includes('403')
  );
}
