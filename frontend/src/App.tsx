import React, { useState, useEffect } from 'react';
import MainLayout from './components/layout/MainLayout';
import Home from './pages/Home';
import Assets from './pages/Assets';
import BOMManagement from './pages/BOMManagement';
import NonConformances from './pages/NonConformances';
import WorkOrders from './pages/WorkOrders';
import PurchaseOrders from './pages/PurchaseOrders';
import ProductionRuns from './pages/ProductionRuns';
import TestData from './pages/TestData';
import WorkInstructions from './pages/WorkInstructions';
import UserManagement from './pages/UserManagement';
import { moduleNavigator } from './services/api';

const MODULES: Array<{ id: string; label: string; icon: string }> = [
  { id: 'assets', label: 'Assets', icon: '🏭' },
  { id: 'bom', label: 'BOM Management', icon: '📋' },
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
      case 'assets': return <Assets />;
      case 'bom': return <BOMManagement />;
      case 'non-conformances': return <NonConformances />;
      case 'work-orders': return <WorkOrders />;
      case 'purchase-orders': return <PurchaseOrders />;
      case 'production-runs': return <ProductionRuns />;
      case 'test-data': return <TestData />;
      case 'work-instructions': return <WorkInstructions />;
      case 'user-management': return <UserManagement />;
      default: return <Home />;
    }
  };

  // Home renders as full landing page (no sidebar)
  if (activePage === 'home') return <>{renderPage()}</>;

  // All other pages get sidebar layout
  return (
    <MainLayout
      activeModule={activePage}
      onNavigate={handleNavigate}
      moduleCount={MODULES.length}
    >
      {renderPage()}
    </MainLayout>
  );
};

export default App;
