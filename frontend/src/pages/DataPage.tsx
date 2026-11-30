import React from 'react';
import { CATEGORY_MAP } from '../constants/categoryMap';

interface DataPageProps {
  title: string;
  addButtonLabel: string;
  onAddClick: () => void;
  onRowClick?: (item: Record<string, unknown>) => void;
  loading: boolean;
  error: string | null;
  emptyMessage: string;
  columns: string[];
  items: Record<string, unknown>[];
  renderCell?: (col: string, item: Record<string, unknown>) => unknown;
  headerAction?: React.ReactNode;
  feedbackMessage?: string | null;
  infoMessage?: string;
  infoMessageType?: 'default' | 'blue' | 'green';
  onRowAction?: (item: Record<string, unknown>) => React.ReactNode;
}

const DataPage: React.FC<DataPageProps> = ({
  title,
  addButtonLabel,
  onAddClick,
  onRowClick,
  loading,
  error,
  emptyMessage,
  columns,
  items,
  renderCell,
  headerAction,
  feedbackMessage,
  infoMessage,
  infoMessageType = 'default',
  onRowAction,
}) => {
  const renderBadge = (status: string) => {
    const isSuccess = status === 'active' || status === 'completed' || status === 'approved';
    const isWarning = status === 'pending' || status === 'in-progress';
    const isError = status === 'error' || status === 'failed' || status === 'reject';

    if (isSuccess) {
      return <span className="inline-flex items-center px-2 py-0.5 rounded-full text-xs font-semibold text-[#34d399] bg-[rgba(16,185,129,0.15)]">{status}</span>;
    }
    if (isWarning) {
      return <span className="inline-flex items-center px-2 py-0.5 rounded-full text-xs font-semibold text-[#fbbf24] bg-[rgba(245,158,11,0.15)]">{status}</span>;
    }
    if (isError) {
      return <span className="inline-flex items-center px-2 py-0.5 rounded-full text-xs font-semibold text-[#f87171] bg-[rgba(239,68,68,0.15)]">{status}</span>;
    }
    return <span className="inline-flex items-center px-2 py-0.5 rounded-full text-xs font-semibold text-[#60a5fa] bg-[rgba(59,130,246,0.15)]">{status}</span>;
  };

  const categoryColors = CATEGORY_MAP;

  const renderCategoryBadge = (key: string) => {
    const c = categoryColors[key];
    if (!c) return <span>{key}</span>;
    return (
      <span className="inline-flex items-center px-2 py-0.5 rounded-full text-xs font-semibold" style={{ color: c.text, backgroundColor: c.bg }}>
        {c.label}
      </span>
    );
  };

  const defaultRenderCell = (col: string, item: Record<string, unknown>) => {
    const value = item[col];
    if (col === 'id') return null;
    const strVal = String(value ?? '—');
    if (col === 'status' || col === 'Status') {
      return renderBadge(strVal);
    }
    if (col === 'category' || col === 'Category') {
      return renderCategoryBadge(strVal);
    }
    return <span>{strVal}</span>;
  };

  const cellRenderer = (col: string, item: Record<string, unknown>) => {
    const result = renderCell?.(col, item);
    // Sentinel from a consumer: delegate to defaultRenderCell
    if (typeof result === 'object' && result !== null && (result as any).__delegate) {
      return defaultRenderCell(col, item);
    }
    return result as React.ReactNode;
  };

  return (
    <div className="p-6 bg-[#18181b]">
      {/* Header */}
      <div className="flex items-center justify-between mb-4">
        <h2 className="text-xl font-semibold text-[#e4e4e7]">{title}</h2>
        <div className="flex items-center gap-2">
          {headerAction}
          <button
            className="inline-flex items-center gap-2 px-4 py-2 bg-violet-600 text-white rounded-md text-sm font-medium hover:bg-violet-700 hover:shadow-md hover:-translate-y-0.5 transition-all duration-200"
            onClick={onAddClick}
          >
            + {addButtonLabel}
          </button>
        </div>
      </div>

      {/* Row-click error feedback */}
      {feedbackMessage && (
        <div className="p-4 border border-[#ef4444]/30 bg-[rgba(239,68,68,0.05)] text-[#f87171] rounded-lg text-sm mt-4 mb-4">
          {feedbackMessage}
        </div>
      )}

      {/* Info box */}
      {infoMessage && (
        <div className={`p-4 border-l-2 ${
          infoMessageType === 'blue'
            ? 'border-violet-500 bg-violet-500/5 text-[#a1a1aa]'
            : infoMessageType === 'green'
            ? 'border-[#10b981] bg-[rgba(16,185,129,0.06)] text-[#a1a1aa]'
            : 'border-[#f59e0b] bg-[rgba(245,158,11,0.06)] text-[#a1a1aa]'
        } rounded-lg text-sm mt-4 mb-4`}>
          {infoMessage}
        </div>
      )}

      {/* Loading */}
      {loading && (
        <div className="flex justify-center py-12">
          <div className="w-8 h-8 border-2 border-[#334155] border-t-violet-500 rounded-full animate-spin" />
        </div>
      )}

      {/* Error */}
      {error && (
        <p className="p-4 border border-[#ef4444]/30 bg-[rgba(239,68,68,0.05)] text-[#f87171] rounded-lg text-sm">
          Error: {error}
        </p>
      )}

      {/* Empty */}
      {!loading && !error && items.length === 0 && (
        <p className="text-[#71717a] py-12 text-center">{emptyMessage}</p>
      )}

      {/* Table */}
      {!loading && items.length > 0 && (
        <div className="overflow-auto">
          <table className="w-full border-collapse">
            <thead>
              <tr>
                {columns.map((col) => (
                  <th key={col} className="text-left text-xs font-semibold text-[#a1a1aa] uppercase tracking-wider border-b border-[#27272a] py-3 px-4">
                    {col.replace(/_/g, ' ')}
                  </th>
                ))}
                {onRowAction && (
                  <th className="text-xs font-semibold text-[#a1a1aa] uppercase tracking-wider border-b border-[#27272a] py-3 px-2 w-10" />
                )}
              </tr>
            </thead>
            <tbody>
              {items.map((item, idx) => (
                <tr key={(item.id as number) ?? idx} onClick={() => onRowClick?.(item)} className="group cursor-pointer hover:bg-[#27272a] transition-colors duration-150">
                  {columns.map((col) => (
                    <td key={col} className="py-3 px-4 text-sm text-[#e4e4e7]">
                      {cellRenderer(col, item)}
                    </td>
                  ))}
                  {onRowAction && (
                    <td className="py-3 px-2 text-sm text-[#e4e4e7] w-10 text-right">
                      {onRowAction(item)}
                    </td>
                  )}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
};

export default DataPage;
