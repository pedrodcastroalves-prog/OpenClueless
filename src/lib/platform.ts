import type { ShortcutMeta } from './catalog';

export interface MacosPermissionsStatus {
  screenRecording: boolean;
  accessibility: boolean;
  microphone: 'granted' | 'denied' | 'not_determined' | string;
}

export interface OsLabels {
  os: string;
  isMac: boolean;
  osBadge: string;
  credStore: string;
  ocrEngineName: string;
  pasteShortcut: string;
  snapKey: string;
  snipKey: string;
  hideKey: string;
  clickThroughKey: string;
  micKey: string;
  chatKey: string;
  settingsKey: string;
  panicKey: string;
}

export function getOsLabels(os?: string | null): OsLabels {
  const normalized = (os ?? 'windows').toLowerCase();
  const isMac = normalized === 'macos' || normalized === 'darwin';
  if (isMac) {
    return {
      os: 'macos',
      isMac: true,
      osBadge: 'macOS',
      credStore: 'macOS Keychain',
      ocrEngineName: 'Apple Vision OCR',
      pasteShortcut: 'Cmd+V',
      snapKey: 'Ctrl+Shift+S',
      snipKey: 'Ctrl+Shift+A',
      hideKey: 'Ctrl+Shift+V',
      clickThroughKey: 'Ctrl+Option+A',
      micKey: 'Ctrl+Option+R',
      chatKey: 'Ctrl+Shift+C',
      settingsKey: 'Ctrl+,',
      panicKey: 'Ctrl+Option+Q',
    };
  }

  return {
    os: 'windows',
    isMac: false,
    osBadge: 'Windows x64',
    credStore: 'Windows Credential Manager',
    ocrEngineName: 'Windows OCR',
    pasteShortcut: 'Ctrl+V',
    snapKey: 'Ctrl+Shift+S',
    snipKey: 'Ctrl+Shift+A',
    hideKey: 'Ctrl+Shift+V',
    clickThroughKey: 'Alt+A',
    micKey: 'Alt+R',
    chatKey: 'Ctrl+Shift+C',
    settingsKey: 'Ctrl+,',
    panicKey: 'Ctrl+Alt+Q',
  };
}

export function getGlobalShortcutsForOs(os?: string | null): readonly ShortcutMeta[] {
  const labels = getOsLabels(os);
  return [
    { keys: labels.snapKey, action: 'Perguntar sobre o ecrã' },
    { keys: labels.snipKey, action: 'Perguntar sobre uma área' },
    { keys: labels.hideKey, action: 'Esconder ou mostrar' },
    { keys: labels.clickThroughKey, action: 'Clicar através da janela' },
    { keys: labels.micKey, action: 'Começar ou parar de ouvir' },
    { keys: labels.chatKey, action: 'Abrir as respostas' },
    { keys: labels.settingsKey, action: 'Abrir ou fechar as definições' },
    { keys: labels.panicKey, action: 'Esconder tudo e limpar' },
    { keys: 'Esc', action: 'Cancelar o recorte' },
  ];
}
