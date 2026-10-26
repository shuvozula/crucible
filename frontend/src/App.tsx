import React from 'react';
import { BrowserRouter as Router, Routes, Route } from 'react-router-dom';
import { ThemeProvider, createTheme } from '@mui/material/styles';
import CssBaseline from '@mui/material/CssBaseline';
import Dashboard from './pages/Dashboard.tsx';
import ProductionMonitor from './pages/ProductionMonitor.tsx';
import QualityControl from './pages/QualityControl.tsx';
import Maintenance from './pages/Maintenance.tsx';

const theme = createTheme({
  palette: {
    primary: {
      main: '#1976d2',
    },
    secondary: {
      main: '#dc004e',
    },
  },
});

function App() {
  return (
    <ThemeProvider theme={theme}>
      <CssBaseline />
      <Router>
        <div className="App">
          <Routes>
            <Route path="/" element={<Dashboard />} />
            <Route path="/production" element={<ProductionMonitor />} />
            <Route path="/quality" element={<QualityControl />} />
            <Route path="/maintenance" element={<Maintenance />} />
          </Routes>
        </div>
      </Router>
    </ThemeProvider>
  );
}

export default App;
