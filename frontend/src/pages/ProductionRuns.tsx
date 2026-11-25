import React, { useState, useEffect } from 'react';
import { api } from '../services/api';
import DataPage from './DataPage';

const ProductionRuns: React.FC = () => {
  const [items, setItems] = useState<Record<string, unknown>[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    api.productionRuns.getAll()
      .then((data) => { setItems(Array.isArray(data) ? data : []); setLoading(false); })
      .catch((err) => { setError(err.message); setLoading(false); });
  }, []);

  const columns = items.length > 0 ? Object.keys(items[0]) : [];

  return (
    <DataPage
      title="Production Runs"
      addButtonLabel="New Run"
      onAddClick={() => alert('Create production run')}
      loading={loading}
      error={error}
      emptyMessage="No production runs found. Click 'New Run' to create one."
      columns={columns}
      items={items}
    />
  );
};

export default ProductionRuns;
