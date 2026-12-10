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
  // overflow-clip (not hidden): hidden boxes stay programmatically scrollable, and a stray scroll walk can offset the shell and clip the header
  return (
    <div className="flex flex-col h-screen bg-[#09090b] overflow-clip">
      {/* Top Header */}
      <Header />

      {/* Body: sidebar (part of flex) | content (fills rest) */}
      <div className="flex flex-1" style={{ height: 'calc(100vh - 64px)' }}>
        <Sidebar
          activeModule={activeModule}
          onNavigate={onNavigate}
          isLanding={activeModule === 'home'}
        />
        <main className="flex-1 overflow-auto bg-[#18181b]">
          {children}
        </main>
      </div>

      <footer className="text-center text-[10px] text-[#71717a] pb-3">
        CrucibleOS &copy; 2026
      </footer>
    </div>
  );
};

export default MainLayout;
