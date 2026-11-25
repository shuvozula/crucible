import React, { useState, useEffect } from 'react';
import { api } from '../services/api';
import DataPage from './DataPage';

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
    <DataPage
      title="Assets"
      addButtonLabel="New Asset"
      onAddClick={() => alert('Create asset')}
      loading={loading}
      error={error}
      emptyMessage="No assets found. Click 'New Asset' to add one."
      columns={columns}
      items={items}
    />
  );
};

export default Assets;
