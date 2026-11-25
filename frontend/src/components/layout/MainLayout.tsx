import React from 'react';
import Header from './Header';
import Sidebar from './Sidebar';

interface MainLayoutProps {
  children: React.ReactNode;
  activeModule?: string;
  onNavigate?: (moduleId: string) => void;
}

const MainLayout: React.FC<MainLayoutProps> = ({
  children,
  activeModule = 'home',
  onNavigate = () => {},
}) => {
  return (
    <div className="flex flex-col h-screen bg-[#09090b] overflow-hidden">
      {/* Top Header */}
      <Header />

      {/* Body: sidebar (part of flex) | content (fills rest) */}
      <div className="flex flex-1" style={{ height: 'calc(100vh - 56px)' }}>
        <Sidebar
          activeModule={activeModule}
          onNavigate={onNavigate}
          isLanding={activeModule === 'home'}
        />
        <main className="flex-1 overflow-auto bg-[#18181b]">
          <div className="h-full">{children}</div>
        </main>
      </div>

      <footer className="text-center text-[10px] text-[#71717a] pb-3">
        <span className="bg-gradient-to-r from-violet-400 to-fuchsia-400 bg-clip-text text-transparent">Crucible</span>MES &copy; 2026
      </footer>
    </div>
  );
};

export default MainLayout;
