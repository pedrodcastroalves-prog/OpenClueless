import type { CodingLanguageMeta, LlmProviderId, SkillMeta } from './types';

export const CODING_LANGUAGES: readonly CodingLanguageMeta[] = [
  { id: 'cpp', label: 'C++', shortLabel: 'C++', shikiLang: 'cpp' },
  { id: 'python', label: 'Python', shortLabel: 'Py', shikiLang: 'python' },
  { id: 'java', label: 'Java', shortLabel: 'Java', shikiLang: 'java' },
  { id: 'javascript', label: 'JavaScript', shortLabel: 'JS', shikiLang: 'javascript' },
  { id: 'typescript', label: 'TypeScript', shortLabel: 'TS', shikiLang: 'typescript' },
  { id: 'c', label: 'C', shortLabel: 'C', shikiLang: 'c' },
  { id: 'go', label: 'Go', shortLabel: 'Go', shikiLang: 'go' },
  { id: 'rust', label: 'Rust', shortLabel: 'Rust', shikiLang: 'rust' },
  { id: 'csharp', label: 'C#', shortLabel: 'C#', shikiLang: 'csharp' },
  { id: 'kotlin', label: 'Kotlin', shortLabel: 'Kt', shikiLang: 'kotlin' },
  { id: 'swift', label: 'Swift', shortLabel: 'Swift', shikiLang: 'swift' },
  { id: 'php', label: 'PHP', shortLabel: 'PHP', shikiLang: 'php' },
  { id: 'ruby', label: 'Ruby', shortLabel: 'Rb', shikiLang: 'ruby' },
  { id: 'bash', label: 'Bash', shortLabel: 'Sh', shikiLang: 'bash' },
  { id: 'pseudocode', label: 'Pseudo Code', shortLabel: 'Pseudo', shikiLang: 'text' },
];

export const BUILTIN_SKILLS: readonly SkillMeta[] = [
  {
    id: 'meeting',
    name: 'Reunião de trabalho',
    shortLabel: 'Reunião',
    description: 'Sugere o que dizer, com base nos teus documentos.',
    requiresCodeLanguage: false,
  },
  {
    id: 'dsa',
    name: 'DSA & Coding',
    shortLabel: 'DSA',
    description: 'Optimal algorithms, clean code, and Big-O complexity.',
    requiresCodeLanguage: true,
  },
  {
    id: 'system_design',
    name: 'System Design',
    shortLabel: 'Sys',
    description: 'Scalable architecture, bottlenecks, storage, and trade-offs.',
  },
  {
    id: 'sql',
    name: 'SQL & Data',
    shortLabel: 'SQL',
    description: 'Production queries, window functions, and schema indexing.',
  },
  {
    id: 'mcq',
    name: 'Quiz / MCQ',
    shortLabel: 'MCQ',
    description: 'Fastest accurate option selection with brief verification.',
    requiresCodeLanguage: false,
  },
  {
    id: 'behavioral',
    name: 'Behavioral (STAR)',
    shortLabel: 'STAR',
    description: 'Concise Situation-Task-Action-Result answers grounded in resume/JD.',
    requiresCodeLanguage: false,
  },
  {
    id: 'webdev',
    name: 'Web Dev & Debug',
    shortLabel: 'Web',
    description: 'Frontend/backend bugs, APIs, React/Svelte, CSS, and SQL fixes.',
    requiresCodeLanguage: true,
  },
  {
    id: 'general',
    name: 'Geral',
    shortLabel: 'Geral',
    description: 'Responde a qualquer pergunta, sem formato fixo.',
  },
  {
    id: 'custom',
    name: 'Personalizado',
    shortLabel: 'Pessoal',
    description: 'Usa as tuas próprias instruções.',
  },
];

/** What the toolbar and Settings offer. The other skills stay for saved chats. */
export const MEETING_SKILLS: readonly SkillMeta[] = BUILTIN_SKILLS.filter((s) =>
  ['meeting', 'general', 'custom'].includes(s.id)
);

export interface ProviderPresetMeta {
  id: LlmProviderId;
  name: string;
  defaultModel: string;
  requiresKey: boolean;
  defaultBaseUrl?: string;
  hint: string;
}

export const PROVIDER_PRESETS: readonly ProviderPresetMeta[] = [
  {
    id: 'anthropic',
    name: 'Anthropic Claude',
    defaultModel: 'claude-haiku-5-5',
    requiresKey: true,
    hint: 'Haiku 5.5 para responder depressa, Sonnet 5.6 para perguntas difíceis.',
  },
  {
    id: 'gemini',
    name: 'Google Gemini',
    defaultModel: 'gemini-3.8-flash',
    requiresKey: true,
    hint: 'Chave do Google AI Studio.',
  },
  {
    id: 'groq',
    name: 'Groq',
    defaultModel: 'openai/gpt-oss-120b',
    requiresKey: true,
    hint: 'Respostas muito rápidas. Também transcreve.',
  },
  {
    id: 'openrouter',
    name: 'OpenRouter',
    defaultModel: 'openrouter/auto',
    requiresKey: true,
    hint: 'Vários modelos com uma só chave.',
  },
  {
    id: 'openai',
    name: 'OpenAI',
    defaultModel: 'gpt-4.1-mini',
    requiresKey: true,
    hint: 'Chave da OpenAI.',
  },
  {
    id: 'ollama',
    name: 'Ollama (Local)',
    defaultModel: 'gemma3:4b',
    requiresKey: false,
    defaultBaseUrl: 'http://127.0.0.1:11434',
    hint: 'Corre no teu PC, sem chave. Nada sai da máquina.',
  },
  {
    id: 'custom',
    name: 'Compatível com OpenAI',
    defaultModel: 'llama-3.3-70b-instruct',
    requiresKey: false,
    defaultBaseUrl: 'http://127.0.0.1:1234/v1',
    hint: 'LM Studio, vLLM ou outro serviço compatível.',
  },
];

export interface ShortcutMeta {
  keys: string;
  action: string;
}

export const GLOBAL_SHORTCUTS: readonly ShortcutMeta[] = [
  { keys: 'Ctrl+Shift+S', action: 'Perguntar sobre o ecrã' },
  { keys: 'Ctrl+Shift+A', action: 'Perguntar sobre uma área' },
  { keys: 'Ctrl+Shift+V', action: 'Esconder ou mostrar' },
  { keys: 'Alt+A', action: 'Clicar através da janela' },
  { keys: 'Alt+R', action: 'Começar ou parar de ouvir' },
  { keys: 'Ctrl+Shift+C', action: 'Abrir as respostas' },
  { keys: 'Ctrl+,', action: 'Abrir ou fechar as definições' },
  { keys: 'Ctrl+Alt+Q', action: 'Esconder tudo e limpar' },
  { keys: 'Esc', action: 'Cancelar o recorte' },
];

export function findSkill(skillId: string): SkillMeta {
  return BUILTIN_SKILLS.find((s) => s.id === skillId) ?? BUILTIN_SKILLS[0];
}

export function findLanguage(languageId: string): CodingLanguageMeta {
  return CODING_LANGUAGES.find((l) => l.id === languageId) ?? CODING_LANGUAGES[0];
}
