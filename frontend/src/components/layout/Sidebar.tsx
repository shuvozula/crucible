import React from 'react';
import './Sidebar.css';
import { moduleNavigator } from '../../services/api';

export interface MESModule {
  id: string;
  label: string;
  icon: string;
}

const MODULES: MESModule[] = [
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

interface SidebarProps {
  activeModule: string;
  onNavigate: (moduleId: string) => void;
  moduleCount?: number;
  isLanding?: boolean;
}

const Sidebar: React.FC<SidebarProps> = ({ activeModule, onNavigate, moduleCount = 9, isLanding = false }) => {
  const goTo = (moduleId: string) => {
    onNavigate(moduleId);
    moduleNavigator.navigate(moduleId);
  };

  if (isLanding) return null;

  return (
    <aside className="sidebar">
      <nav className="sidebar__nav">
        {MODULES.map((mod) => (
          <button
            key={mod.id}
            className={`sidebar__item${activeModule === mod.id ? ' sidebar__item--active' : ''}`}
            onClick={() => goTo(mod.id)}
            title={mod.label}
          >
            <span className="sidebar__icon">{mod.icon}</span>
            <span className="sidebar__label">{mod.label}</span>
          </button>
        ))}
      </nav>

      {/* Module count indicator */}
      <div className="sidebar__module-count">
        <span className="sidebar__count-num">{moduleCount}</span>
        <span className="sidebar__count-label">modules active</span>
      </div>

      <div className="sidebar__footer">
        <div className="sidebar__status">
          <span className="sidebar__dot sidebar__dot--green" />
          <span className="text-xs text-secondary">System Online</span>
        </div>
      </div>
    </aside>
  );
};

export default Sidebar;
