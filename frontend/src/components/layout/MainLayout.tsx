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

      {/* Body: sidebar (part of flex) | content (fills rest). min-h-0 is the
          load-bearing piece: a flex item's default min-height:auto inflates it
          to its content, so without it a tall page (99-row table) stretches the
          body past the viewport, overflow-clip hides the excess and main's
          overflow-auto never engages. With it, flex-1 = exactly 100vh - chrome
          and every page scrolls inside main. */}
      <div className="flex flex-1 min-h-0">
        <Sidebar
          activeModule={activeModule}
          onNavigate={onNavigate}
          isLanding={activeModule === 'home'}
        />
        <main className="flex-1 overflow-auto bg-[#18181b]">
          {children}
        </main>
      </div>

      {/* h-[27px]: fixed height (border-box) so full-height pages can build
          their viewport calc from constructed chrome (64 header + 27 footer)
          instead of inferring the footer from inherited line-height. */}
      <footer className="h-[27px] text-center text-[10px] text-[#71717a] pb-3">
        CrucibleOS &copy; 2026
      </footer>
    </div>
  );
};

export default MainLayout;
