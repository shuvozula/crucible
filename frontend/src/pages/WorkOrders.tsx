import React, { useState, useEffect } from 'react';
import { api } from '../services/api';
import DataPage from './DataPage';

const WorkOrders: React.FC = () => {
  const [items, setItems] = useState<Record<string, unknown>[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    api.workOrders.getAll()
      .then((data) => { setItems(Array.isArray(data) ? data : []); setLoading(false); })
      .catch((err) => { setError(err.message); setLoading(false); });
  }, []);

  const columns = items.length > 0 ? Object.keys(items[0]) : [];

  return (
    <DataPage
      title="Work Orders"
      addButtonLabel="New Order"
      onAddClick={() => alert('Create work order')}
      loading={loading}
      error={error}
      emptyMessage="No work orders found. Click 'New Order' to create one."
      columns={columns}
      items={items}
    />
  );
};

export default WorkOrders;
