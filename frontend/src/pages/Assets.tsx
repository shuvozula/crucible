import React, { useState, useEffect } from 'react';
import { api } from '../services/api';
import './SharedPages.css';

const Assets: React.FC = () => {
  const [items, setItems] = useState<Record<string, unknown>[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    api.assets.getAll()
      .then((data) => { setItems(Array.isArray(data) ? data : []); setLoading(false); })
      .catch((err) => { setError(err.message); setLoading(false); });
  }, []);

  const columns = items.length > 0 ? Object.keys(items[0]) : [];

  return (
    <div className="page">
      <div className="page__header">
        <h2>Assets</h2>
        <button className="btn-primary" onClick={() => alert('Create asset')}>+ New Asset</button>
      </div>

      {loading && <div className="page__empty"><div className="spinner" /></div>}
      {error && <p className="page__error">Error: {error}</p>}
      {!loading && items.length === 0 && <p className="page__empty">No assets found. Click "New Asset" to add one.</p>}

      {!loading && items.length > 0 && (
        <div className="page__table-wrapper">
          <table className="page__table">
            <thead>
              <tr>{columns.map((col) => <th key={col}>{col.replace(/_/g, ' ')}</th>)}</tr>
            </thead>
            <tbody>
              {items.map((item, idx) => (
                <tr key={(item.id as number) ?? idx}>
                  {columns.map((col) => (
                    <td key={col}>
                      {col === 'status' ? (
                        <span className={`badge badge-${String(item[col]) === 'active' ? 'success' : 'info'}`}>{String(item[col] ?? '—')}</span>
                      ) : col === 'id' ? null : (
                        <span>{String(item[col] ?? '—')}</span>
                      )}
                    </td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
};

export default Assets;
