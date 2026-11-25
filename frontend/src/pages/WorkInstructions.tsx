import React, { useState, useEffect } from 'react';
import { api } from '../services/api';
import DataPage from './DataPage';

const WorkInstructions: React.FC = () => {
  const [items, setItems] = useState<Record<string, unknown>[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    api.workInstructions.getAll()
      .then((data) => { setItems(Array.isArray(data) ? data : []); setLoading(false); })
      .catch((err) => { setError(err.message); setLoading(false); });
  }, []);

  const columns = items.length > 0 ? Object.keys(items[0]) : [];

  return (
    <DataPage
      title="Work Instructions"
      addButtonLabel="New Instruction"
      onAddClick={() => alert('Create work instruction')}
      loading={loading}
      error={error}
      emptyMessage="No work instructions found. Click 'New Instruction' to create one."
      columns={columns}
      items={items}
    />
  );
};

export default WorkInstructions;
