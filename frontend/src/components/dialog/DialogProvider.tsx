import React, { createContext, useContext, useCallback, type ReactNode } from 'react';
import { useDialogStore } from './DialogStore';
import Dialog from './Dialog';
import type { DialogConfig, AlertConfig } from './types';

// Context that consumer components use to trigger dialogs.
const DialogContext = createContext<{
  openDialog: (config: DialogConfig) => Promise<string | void>;
  confirm: (config: AlertConfig) => Promise<void>;
  cancel: () => void;
} | null>(null);

export function DialogProvider({ children }: { children: ReactNode }) {
  const store = useDialogStore();

  // Wrap openDialog in useCallback so the reference is stable.
  const openDialog = useCallback((config: DialogConfig) => {
    return store.openDialog(config);
  }, [store.openDialog]);

  // Shorthand for alert-style dialogs (returns void since alerts have no input value).
  const confirm = useCallback((config: AlertConfig) => {
    return openDialog({ ...config, type: 'alert' }) as Promise<void>;
  }, [openDialog]);

  const handleConfirm = useCallback(() => {
    store.confirm();
  }, [store.confirm]);

  const handleCancel = useCallback(() => {
    store.cancel();
  }, [store.cancel]);

  return (
    <DialogContext.Provider value={{ openDialog, confirm, cancel: store.close }}>
      {children}
      <Dialog
        state={store.state}
        onConfirm={handleConfirm}
        onCancel={handleCancel}
        onInputChange={store.setInputValue}
        onInputError={store.setInputError}
        renderContent={store.renderContent}
      />
    </DialogContext.Provider>
  );
}

export function useDialog() {
  const ctx = useContext(DialogContext);
  if (!ctx) {
    throw new Error('useDialog must be used within a DialogProvider');
  }
  return ctx;
}
