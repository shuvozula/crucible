import { useState } from 'react';
import type { ReactNode } from 'react';
import type { DialogConfig, DialogStoreState } from './types';

// Module-level state — the single source of truth for the dialog.
// This allows openDialog to be called from anywhere without a React Context.

let currentResolve: ((value: string | void) => void) | null = null;
let currentReject: (() => void) | null = null;

function useDialogStore() {
  const [state, setState] = useState<DialogStoreState>({
    isOpen: false,
    type: 'alert',
    title: '',
    message: '',
  });

  function openDialog(config: DialogConfig): Promise<string | void> {
    // Reset resolve/reject for the new dialog
    let resolve: (value: string | void) => void;
    let reject: () => void;

    const promise = new Promise<string | void>((res, rej) => {
      resolve = res;
      reject = rej;
    });

    currentResolve = resolve!;
    currentReject = reject!;

    setState({
      isOpen: true,
      type: config.type,
      title: config.title,
      message: config.message,
      infoMessage: config.infoMessage,
      confirmLabel: config.confirmLabel,
      cancelLabel: config.cancelLabel,
      confirmVariant: config.confirmVariant ?? 'violet',
      icon: config.icon ?? 'info',
      initialInputValue: config.initialInputValue,
      inputPlaceholder: config.inputPlaceholder,
      children: config.children,
    });

    return promise;
  }

  function confirm(): void {
    const value = (state.type === 'prompt') ? (state.initialInputValue ?? '') : undefined;
    currentResolve?.(value);
    close();
  }

  function cancel(): void {
    currentReject?.();
    close();
  }

  function close(): void {
    currentResolve = null;
    currentReject = null;
    setState({
      isOpen: false,
      type: 'alert',
      title: '',
      message: '',
    });
  }

  // For prompt type: track input value changes
  function setInputValue(value: string): void {
    setState((prev) => ({ ...prev, initialInputValue: value }));
  }

  function setInputError(error: string | undefined): void {
    setState((prev) => ({ ...prev, inputError: error }));
  }

  function renderContent(): ReactNode {
    if (state.type === 'custom' && state.children) {
      return state.children;
    }
    return null;
  }

  return {
    state,
    openDialog,
    confirm,
    cancel,
    close,
    setInputValue,
    setInputError,
    renderContent,
  };
}

export { useDialogStore };
