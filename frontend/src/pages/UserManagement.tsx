import React, { useState, useEffect } from 'react';
import { api } from '../services/api';
import DataPage from './DataPage';

const UserManagement: React.FC = () => {
  const [items, setItems] = useState<Record<string, unknown>[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    api.users.getAll()
      .then((data) => { setItems(Array.isArray(data) ? data : []); setLoading(false); })
      .catch((err) => { setError(err.message); setLoading(false); });
  }, []);

  const columns = items.length > 0 ? Object.keys(items[0]) : [];

  return (
    <DataPage
      title="User Management"
      addButtonLabel="New User"
      onAddClick={() => alert('Create user')}
      loading={loading}
      error={error}
      emptyMessage="No users found. Click 'New User' to add one."
      columns={columns}
      items={items}
    />
  );
};

export default UserManagement;
