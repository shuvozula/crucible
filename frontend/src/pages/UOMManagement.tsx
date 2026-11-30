import React, { useState, useEffect } from 'react';
import { api } from '../services/api';
import DataPage from './DataPage';

const UOMManagement: React.FC = () => {
  const [items, setItems] = useState<Record<string, unknown>[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    api.unitOfMeasures.getAll()
      .then((data) => { setItems(Array.isArray(data) ? data : []); setLoading(false); })
      .catch((err) => { setError(err.message); setLoading(false); });
  }, []);

  const columns = items.length > 0
    ? Object.keys(items[0]).filter(k => k !== 'created_at' && k !== 'updated_at' && k !== 'id')
    : [];

  const renderCell = (col: string, item: Record<string, unknown>): React.ReactNode => {
    const value = (item as any)[col];
    return <span>{String(value ?? '—')}</span>;
  };

  return (
    <DataPage
      title="Units of Measure"
      addButtonLabel=""
      onAddClick={() => {}}
      loading={loading}
      error={error}
      emptyMessage="No units of measure found."
      columns={columns}
      items={items}
      renderCell={renderCell}
    />
  );
};

export default UOMManagement;
