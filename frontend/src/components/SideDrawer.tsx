import React, { useEffect } from 'react';
import { X } from 'lucide-react';

/**
 * The house detail-drawer chrome — backdrop, fixed right sidebar, header with
 * title + close, scrollable body, optional footer slot. Shared by the asset
 * detail panel and the work-order drawer so both look identical; Escape and
 * backdrop click close it.
 */
interface SideDrawerProps {
  title: string;
  onClose: () => void;
  children: React.ReactNode;
  footer?: React.ReactNode;
}

const SideDrawer: React.FC<SideDrawerProps> = ({ title, onClose, children, footer }) => {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [onClose]);

  return (
    <>
      <div className="fixed inset-0 z-40 bg-black/50" onClick={onClose} />
      <aside className="fixed inset-y-0 right-0 z-50 flex w-[28rem] flex-col border-l border-[#3f3f46] bg-[#18181b] shadow-2xl">
        <div className="flex items-center justify-between border-b border-[#27272a] px-4 py-3">
          <span className="text-sm font-semibold text-[#fafafa]">{title}</span>
          <button
            type="button"
            onClick={onClose}
            className="text-[#a1a1aa] transition-colors hover:text-[#fafafa]"
            aria-label="Close details"
          >
            <X size={16} />
          </button>
        </div>
        <div className="flex-1 overflow-y-auto p-4">{children}</div>
        {footer && <div className="border-t border-[#27272a] p-4">{footer}</div>}
      </aside>
    </>
  );
};

/** One label/value row inside a drawer body — the AssetBoard panel's field. */
export const PanelField: React.FC<{ label: string; children: React.ReactNode }> = ({ label, children }) => (
  <div className="flex flex-col gap-1">
    <span className="text-[11px] font-semibold uppercase tracking-wide text-[#71717a]">{label}</span>
    <span className="text-sm text-[#e4e4e7]">{children}</span>
  </div>
);

export default SideDrawer;