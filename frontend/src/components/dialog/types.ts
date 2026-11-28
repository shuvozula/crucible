import type { ReactNode } from 'react';

export type DialogType = 'alert' | 'prompt' | 'custom';
export type ConfirmVariant = 'violet' | 'red' | 'default';
export type IconType = 'info' | 'warning' | 'error' | 'success' | 'none';

export interface DialogStoreState {
  isOpen: boolean;
  type: DialogType;
  title: string;
  message: ReactNode;
  infoMessage?: ReactNode;
  confirmLabel?: string;
  cancelLabel?: string;
  confirmVariant?: ConfirmVariant;
  icon?: IconType;
  initialInputValue?: string;
  inputPlaceholder?: string;
  inputError?: string;
  children?: ReactNode;
  // For async resolution
  _resolve?: (value: string | void) => void;
  _reject?: () => void;
}

export interface DialogConfig {
  type: DialogType;
  title: string;
  message: ReactNode;
  infoMessage?: ReactNode;
  confirmLabel?: string;
  cancelLabel?: string;
  confirmVariant?: ConfirmVariant;
  icon?: IconType;
  // Prompt-specific
  initialInputValue?: string;
  inputPlaceholder?: string;
  // Custom type
  children?: ReactNode;
}

export type AlertConfig = Omit<DialogConfig, 'type'> & { type?: 'alert' };
export type PromptConfig = Omit<DialogConfig, 'type'> & { type: 'prompt' } & { inputPlaceholder: string };
