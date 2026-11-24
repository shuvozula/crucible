import React from 'react';
import Header from './Header';
import Sidebar from './Sidebar';
import './MainLayout.css';

interface MainLayoutProps {
  children: React.ReactNode;
  activeModule?: string;
  onNavigate?: (moduleId: string) => void;
  moduleCount?: number;
}

const MainLayout: React.FC<MainLayoutProps> = ({
  children,
  activeModule = 'home',
  onNavigate = () => {},
  moduleCount = 9,
}) => {
  return (
    <div className="main-layout">
      {/* Top Header */}
      <Header />

      {/* Body: sidebar (overlay) | content (full width) */}
      <div className="main-layout__body">
        <Sidebar
          activeModule={activeModule}
          onNavigate={onNavigate}
          moduleCount={moduleCount}
          isLanding={activeModule === 'home'}
        />
        <main className="main-layout__content">
          <div className="main-layout__inner">{children}</div>
        </main>
      </div>
    </div>
  );
};

export default MainLayout;
