import React, { useState, useEffect } from 'react';
import { DialogProvider } from './components/dialog';
import MainLayout from './components/layout/MainLayout';
import Home from './pages/Home';
import Assets from './pages/Assets';
import BOMManagement from './pages/BOMManagement';
import Inventory from './pages/Inventory';
import Cages from './pages/Cages';
import WorkCenters from './pages/WorkCenters';
import WorkOrders from './pages/WorkOrders';
import WorkInstruction from './pages/WorkInstruction';
import PurchaseOrders from './pages/PurchaseOrders';
import Development from './pages/Development';
import ProductionRuns from './pages/ProductionRuns';
import TestData from './pages/TestData';
import UOMManagement from './pages/UOMManagement';
import UserManagement from './pages/UserManagement';
import AssetGenealogy from './pages/AssetGenealogy';
import Settings from './pages/Settings';
import Tools from './pages/Tools';
import Equipment from './pages/Equipment';
import { moduleNavigator } from './services/api';

const MODULES: Array<{ id: string; label: string; icon: string }> = [
  { id: 'asset', label: 'Assets', icon: '🏭' },
  { id: 'bom', label: 'BOM Management', icon: '📋' },
  { id: 'unit-of-measures', label: 'Units of Measure', icon: '📏' },
  { id: 'non-conformances', label: 'Non Conformances', icon: '⚠️' },
  { id: 'work-orders', label: 'Work Orders', icon: '📝' },
  { id: 'purchase-orders', label: 'Purchase Orders', icon: '🛒' },
  { id: 'production-runs', label: 'Production Runs', icon: '⚙️' },
  { id: 'test-data', label: 'Test Data', icon: '🧪' },
  { id: 'work-instructions', label: 'Work Instructions', icon: '📖' },
  { id: 'user-management', label: 'User Management', icon: '👥' },
];

const App: React.FC = () => {
  const [activePage, setActivePage] = useState<string>(moduleNavigator.getCurrentModule());

  // Cross-component navigation via moduleNavigator
  useEffect(() => {
    const unsubscribe = moduleNavigator.subscribe(setActivePage);

    const handlePopState = () => {
      setActivePage(moduleNavigator.getCurrentModule());
    };
    window.addEventListener('popstate', handlePopState);

    return () => {
      unsubscribe();
      window.removeEventListener('popstate', handlePopState);
    };
  }, []);

  const handleNavigate = (mod: string) => {
    setActivePage(mod);
  };

  const renderPage = () => {
    switch (activePage) {
      case 'home': return <Home />;
      case 'asset': return <Assets />;
      case 'asset-genealogy': return <AssetGenealogy />;
      case 'bom': return <BOMManagement />;
      case 'inventory': return <Inventory />;
      case 'cages': return <Cages />;
      case 'work-centers': return <WorkCenters />;
      case 'work-orders': return <WorkOrders />;
      case 'work-instructions': return <WorkInstruction />;
      case 'purchase-orders': return <PurchaseOrders />;
      case 'development': return <Development />;
      case 'production-runs': return <ProductionRuns />;
      case 'test-data': return <TestData />;
      case 'unit-of-measures': return <UOMManagement />;
      case 'user-management': return <UserManagement />;
      case 'settings': return <Settings />;
      case 'tools': return <Tools />;
      case 'equipment': return <Equipment />;
      default: return <Home />;
    }
  };

  const content = activePage === 'home' ? <>{renderPage()}</> : (
    <MainLayout
      activeModule={activePage}
      onNavigate={handleNavigate}
    >
      <div key={activePage}>{renderPage()}</div>
    </MainLayout>
  );

  return <DialogProvider>{content}</DialogProvider>;
};

export default App;