import React from 'react';
import './Home.css';
import { moduleNavigator } from '../services/api';
import CrucibleLogo from '../components/CrucibleLogo';

const MODULES = [
  { id: 'assets', label: 'Assets', icon: '🏭', desc: 'Equipment & assets' },
  { id: 'bom', label: 'BOM Mgmt', icon: '📋', desc: 'Bill of materials' },
  { id: 'non-conformances', label: 'Non Conformances', icon: '⚠️', desc: 'Quality deviations' },
  { id: 'work-orders', label: 'Work Orders', icon: '📝', desc: 'Production orders' },
  { id: 'purchase-orders', label: 'Purchase Orders', icon: '🛒', desc: 'Procurement' },
  { id: 'production-runs', label: 'Production Runs', icon: '⚙️', desc: 'Active runs' },
  { id: 'test-data', label: 'Test Data', icon: '🧪', desc: 'Testing & validation' },
  { id: 'work-instructions', label: 'Work Instructions', icon: '📖', desc: 'SOPs' },
  { id: 'user-management', label: 'User Mgmt', icon: '👥', desc: 'Users & roles' },
];

const MODULE_STAT_DATA: Record<string, { statLabel: string; statValue: string }> = {
  'work-orders': { statLabel: 'Active Work Orders', statValue: '12' },
  'assets': { statLabel: 'Total Assets', statValue: '47' },
  'non-conformances': { statLabel: 'Open Non-Conformances', statValue: '3' },
  'test-data': { statLabel: 'Quality Pass Rate', statValue: '98.5%' },
};

const Home: React.FC = () => {
  const handleModuleClick = (moduleId: string) => {
    moduleNavigator.navigate(moduleId);
  };

  return (
    <div className="home-page fade-in">
      {/* Subtle background */}
      <div className="home-page__bg" />

      {/* Stats — TOP row: status bar links to modules */}
      <div className="home-page__stats">
        <button className="home-page__stat-card" onClick={() => handleModuleClick('work-orders')}>
          <span className="home-page__stat-number">12</span>
          <span className="home-page__stat-label">Active Work Orders</span>
        </button>
        <button className="home-page__stat-card" onClick={() => handleModuleClick('assets')}>
          <span className="home-page__stat-number">47</span>
          <span className="home-page__stat-label">Total Assets</span>
        </button>
        <button className="home-page__stat-card" onClick={() => handleModuleClick('non-conformances')}>
          <span className="home-page__stat-number">3</span>
          <span className="home-page__stat-label">Open Non-Conformances</span>
        </button>
        <button className="home-page__stat-card" onClick={() => handleModuleClick('test-data')}>
          <span className="home-page__stat-number">98.5%</span>
          <span className="home-page__stat-label">Quality Pass Rate</span>
        </button>
      </div>

      {/* Logo + Cards section */}
      <div className="home-page__content-section">
        <div className="home-page__logo-section">
          <CrucibleLogo size={180} className="home-page__logo-svg" />
          <h1 className="home-page__title">Crucible <span className="home-page__title--accent">MES</span></h1>
          <p className="home-page__subtitle">Select a module from the cards below</p>
        </div>

        {/* Module Cards */}
        <div className="home-page__grid">
          {MODULES.map((mod) => (
            <button
              key={mod.id}
              className="home-page__card"
              onClick={() => handleModuleClick(mod.id)}
            >
              <span className="home-page__icon">{mod.icon}</span>
              <h3>{mod.label}</h3>
              <p>{mod.desc}</p>
            </button>
          ))}
        </div>
      </div>

      <p className="home-page__footer-tag">Manufacturing Execution System</p>
    </div>
  );
};

export default Home;
