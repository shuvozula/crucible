import React, { useEffect, useRef, useState } from 'react';
import type { DialogStoreState, ConfirmVariant, IconType } from './types';

interface DialogProps {
  state: DialogStoreState;
  onConfirm: () => void;
  onCancel: () => void;
  onInputChange?: (value: string) => void;
  onInputError?: (error: string | undefined) => void;
  renderContent?: () => React.ReactNode;
}

function Dialog({ state, onConfirm, onCancel, onInputChange, onInputError, renderContent }: DialogProps) {
  const inputRef = useRef<HTMLInputElement>(null);
  const confirmBtnRef = useRef<HTMLButtonElement>(null);
  const [inputVal, setInputVal] = useState(state.initialInputValue ?? '');
  const [inputErr, setInputErr] = useState<string | undefined>();

  // Auto-focus: confirm button for alert, input for prompt
  useEffect(() => {
    setInputVal(state.initialInputValue ?? '');
    setInputErr(state.inputError);
    if (state.isOpen) {
      if (state.type === 'prompt') {
        // Focus input after animation
        const timer = setTimeout(() => inputRef.current?.focus(), 100);
        return () => clearTimeout(timer);
      } else {
        confirmBtnRef.current?.focus();
      }
    }
  }, [state.isOpen, state.type, state.initialInputValue, state.inputError]);

  // Keyboard handling
  useEffect(() => {
    if (!state.isOpen) return;
    const handleKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        e.preventDefault();
        onCancel();
      }
      if (e.key === 'Enter' && state.type !== 'prompt') {
        e.preventDefault();
        onConfirm();
      }
      if (e.key === 'Enter' && state.type === 'prompt') {
        e.preventDefault();
        const trimmed = inputVal.trim();
        if (trimmed.length > 0 || state.type === 'prompt') {
          onInputChange?.(trimmed);
          // Small validation: empty input for prompt
          if (state.type === 'prompt' && trimmed.length === 0) {
            setInputErr('Name cannot be empty');
            onInputError?.('Name cannot be empty');
          } else {
            setInputErr(undefined);
            onInputError?.(undefined);
            onConfirm();
          }
        }
      }
    };
    window.addEventListener('keydown', handleKey);
    return () => window.removeEventListener('keydown', handleKey);
  }, [state.isOpen, state.type, inputVal, onConfirm, onCancel, onInputChange, onInputError]);

  if (!state.isOpen) return null;

  const iconMap: Record<IconType, React.ReactNode> = {
    info: (
      <svg className="w-5 h-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
        <circle cx="12" cy="12" r="10" />
        <path d="M12 16v-4" />
        <path d="M12 8h.01" />
      </svg>
    ),
    warning: (
      <svg className="w-5 h-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
        <path d="mverM10.29 3.86L1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z" />
        <line x1="12" y1="9" x2="12" y2="13" />
        <line x1="12" y1="17" x2="12.01" y2="17" />
      </svg>
    ),
    error: (
      <svg className="w-5 h-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
        <circle cx="12" cy="12" r="10" />
        <line x1="15" y1="9" x2="9" y2="15" />
        <line x1="9" y1="9" x2="15" y2="15" />
      </svg>
    ),
    success: (
      <svg className="w-5 h-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
        <path d="M22 11.08V12a10 10 0 1 1-5.93-9.14" />
        <polyline points="22 4 12 14.01 9 11.01" />
      </svg>
    ),
    none: null,
  };

  const iconColorMap: Record<IconType, string> = {
    info: 'text-sky-400',
    warning: 'text-[#f59e0b]',
    error: 'text-[#f87171]',
    success: 'text-[#34d399]',
    none: 'text-[#a1a1aa]',
  };

  const variantBtnMap: Record<ConfirmVariant, string> = {
    violet: 'bg-violet-600 hover:bg-violet-700 text-white',
    red: 'bg-[#ef4444]/90 hover:bg-[#ef4444] text-white',
    default: 'bg-[#3f3f46] hover:bg-[#52525b] text-[#fafafa]',
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center p-4" role="dialog" aria-modal="true">
      {/* Backdrop */}
      <div
        className="absolute inset-0 bg-black/60 backdrop-blur-sm transition-opacity duration-200"
        onClick={onCancel}
        aria-hidden="true"
      />

      {/* Card */}
      <div className="relative bg-[#27272a] border border-[#3f3f46] rounded-xl shadow-[0_20px_60px_rgba(0,0,0,0.5)] max-w-md w-full p-6 transform transition-all duration-200 scale-100 opacity-100">
        {/* Icon + Title */}
        <div className="flex items-start gap-3 mb-4">
          {state.icon !== 'none' && (
            <div className={`mt-0.5 shrink-0 ${iconColorMap[state.icon]}`}>
              {iconMap[state.icon]}
            </div>
          )}
          <div>
            <h3 className="text-base font-semibold text-[#fafafa]">{state.title}</h3>
          </div>
        </div>

        {/* Message */}
        <div className="text-sm text-[#a1a1aa] mb-4 leading-relaxed">
          {state.message}
        </div>

        {/* Info message (optional contextual detail) */}
        {state.infoMessage && (
          <div className="p-3 border-l-2 border-[#f59e0b] bg-[rgba(245,158,11,0.06)] text-[#a1a1aa] rounded-r-lg text-xs mb-4">
            {state.infoMessage}
          </div>
        )}

        {/* Prompt input */}
        {state.type === 'prompt' && (
          <input
            ref={inputRef}
            type="text"
            value={inputVal}
            onChange={(e) => {
              setInputVal(e.target.value);
              if (e.target.value.trim().length > 0) {
                setInputErr(undefined);
                onInputError?.(undefined);
              }
            }}
            placeholder={state.inputPlaceholder}
            className={`w-full px-3 py-2 bg-[#18181b] border rounded-md text-[#fafafa] text-sm focus:outline-none focus:ring-2 focus:ring-violet-500 focus:border-transparent placeholder:text-[#71717a] ${
              inputErr ? 'border-[#ef4444]/50' : 'border-[#3f3f46]'
            }`}
          />
        )}

        {/* Custom content */}
        {state.type === 'custom' && renderContent?.()}

        {/* Error message for prompt */}
        {inputErr && (
          <p className="text-xs text-[#f87171] mt-1">{inputErr}</p>
        )}

        {/* Buttons */}
        <div className="flex items-center justify-end gap-3 mt-5">
          <button
            ref={confirmBtnRef}
            onClick={onCancel}
            className="px-4 py-2 text-sm font-medium text-[#a1a1aa] hover:text-[#fafafa] hover:bg-[#3f3f46]/50 rounded-md transition-colors duration-150"
          >
            {state.cancelLabel ?? 'Cancel'}
          </button>
          <button
            onClick={onConfirm}
            className={`px-4 py-2 text-sm font-medium rounded-md transition-colors duration-150 ${variantBtnMap[state.confirmVariant ?? 'violet']}`}
          >
            {state.confirmLabel ?? 'Confirm'}
          </button>
        </div>
      </div>
    </div>
  );
}

export default Dialog;
