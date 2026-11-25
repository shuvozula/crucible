import React, { useState, useEffect } from 'react';
import { api } from '../services/api';
import DataPage from './DataPage';

const BOMManagement: React.FC = () => {
  const [items, setItems] = useState<Record<string, unknown>[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    api.mboms.getAll()
      .then((data) => { setItems(Array.isArray(data) ? data : []); setLoading(false); })
      .catch((err) => { setError(err.message); setLoading(false); });
  }, []);

  const columns = items.length > 0 ? Object.keys(items[0]) : [];

  return (
    <DataPage
      title="BOM Management"
      addButtonLabel="New BOM"
      onAddClick={() => alert('Create BOM')}
      loading={loading}
      error={error}
      emptyMessage="No BOM records found. Click 'New BOM' to add one."
      columns={columns}
      items={items}
    />
  );
};

export default BOMManagement;
