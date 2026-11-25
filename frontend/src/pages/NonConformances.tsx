import React, { useState, useEffect } from 'react';
import { api } from '../services/api';
import DataPage from './DataPage';

const NonConformances: React.FC = () => {
  const [items, setItems] = useState<Record<string, unknown>[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    api.qualityRecords.getAll()
      .then((data) => { setItems(Array.isArray(data) ? data : []); setLoading(false); })
      .catch((err) => { setError(err.message); setLoading(false); });
  }, []);

  const columns = items.length > 0 ? Object.keys(items[0]) : [];

  return (
    <DataPage
      title="Non Conformances"
      addButtonLabel="Report NC"
      onAddClick={() => alert('Report non-conformance')}
      loading={loading}
      error={error}
      emptyMessage="No non-conformance records found."
      columns={columns}
      items={items}
    />
  );
};

export default NonConformances;
