import React, { useState, useEffect } from 'react';
import {
  Typography,
  Grid,
  Card,
  CardContent,
  CardHeader,
  CircularProgress,
  Alert
} from '@mui/material';
import { ProductionData, QualityData, MaintenanceData } from '../types';

const Dashboard: React.FC = () => {
  const [productionData, setProductionData] = useState<ProductionData[]>([]);
  const [qualityData, setQualityData] = useState<QualityData[]>([]);
  const [maintenanceData, setMaintenanceData] = useState<MaintenanceData[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    // Simulate API call to backend
    const fetchData = async () => {
      try {
        // In a real app, this would be an actual API call
        // const response = await axios.get('/api/production');
        setLoading(false);

        // Mock data for demonstration
        setProductionData([
          {
            id: '1',
            timestamp: new Date(),
            product_type: 'Widget A',
            quantity: 100,
            status: 'running'
          }
        ]);

        setQualityData([
          {
            id: '1',
            timestamp: new Date(),
            product_type: 'Widget A',
            defect_rate: 0.02,
            pass_rate: 0.98
          }
        ]);

        setMaintenanceData([
          {
            id: '1',
            equipment_id: 'EQ-001',
            last_maintenance: new Date(),
            next_maintenance: new Date(Date.now() + 30 * 24 * 60 * 60 * 1000),
            status: 'scheduled'
          }
        ]);
      } catch (err) {
        setError('Failed to fetch data');
        setLoading(false);
      }
    };

    fetchData();
  }, []);

  if (loading) {
    return (
      <div style={{ display: 'flex', justifyContent: 'center', alignItems: 'center', height: '100vh' }}>
        <CircularProgress />
      </div>
    );
  }

  if (error) {
    return (
      <Alert severity="error">
        {error}
      </Alert>
    );
  }

  return (
    <div>
      <Typography variant="h4" gutterBottom>
        Manufacturing Dashboard
      </Typography>

      <Grid container spacing={3}>
        <Grid item xs={12} md={4}>
          <Card>
            <CardHeader title="Production Status" />
            <CardContent>
              {productionData.map(item => (
                <div key={item.id}>
                  <Typography variant="subtitle1">
                    {item.product_type}: {item.quantity} units
                  </Typography>
                  <Typography variant="body2" color="textSecondary">
                    Status: {item.status}
                  </Typography>
                </div>
              ))}
            </CardContent>
          </Card>
        </Grid>

        <Grid item xs={12} md={4}>
          <Card>
            <CardHeader title="Quality Control" />
            <CardContent>
              {qualityData.map(item => (
                <div key={item.id}>
                  <Typography variant="subtitle1">
                    {item.product_type}
                  </Typography>
                  <Typography variant="body2" color="textSecondary">
                    Defect Rate: {(item.defect_rate * 100).toFixed(2)}%
                  </Typography>
                  <Typography variant="body2" color="textSecondary">
                    Pass Rate: {(item.pass_rate * 100).toFixed(2)}%
                  </Typography>
                </div>
              ))}
            </CardContent>
          </Card>
        </Grid>

        <Grid item xs={12} md={4}>
          <Card>
            <CardHeader title="Maintenance Schedule" />
            <CardContent>
              {maintenanceData.map(item => (
                <div key={item.id}>
                  <Typography variant="subtitle1">
                    {item.equipment_id}
                  </Typography>
                  <Typography variant="body2" color="textSecondary">
                    Status: {item.status}
                  </Typography>
                </div>
              ))}
            </CardContent>
          </Card>
        </Grid>
      </Grid>
    </div>
  );
};

export default Dashboard;