import React, { useState } from 'react';
import { Factory, ListTree, ChartNetwork, AlertTriangle, ClipboardList, ShoppingCart, Settings as SettingsIcon, TestTube, BookOpen, Users, Ruler, Pin, PinOff } from 'lucide-react';
import { moduleNavigator } from '../../services/api';

export interface MESModule {
  id: string;
  label: string;
  icon: string;
}

const MODULES: Array<{ id: string; label: string; icon: JSX.Element }> = [
  { id: 'asset', label: 'Assets', icon: <Factory className="w-5 h-5" /> },
  { id: 'bom', label: 'BOM', icon: <ListTree className="w-5 h-5" /> },
  { id: 'unit-of-measures', label: 'Units of Measure', icon: <Ruler className="w-5 h-5" /> },
  { id: 'non-conformances', label: 'Quality', icon: <AlertTriangle className="w-5 h-5" /> },
  { id: 'work-orders', label: 'Work Orders', icon: <ClipboardList className="w-5 h-5" /> },
  { id: 'purchase-orders', label: 'Purchase', icon: <ShoppingCart className="w-5 h-5" /> },
  { id: 'production-runs', label: 'Production', icon: <SettingsIcon className="w-5 h-5" /> },
  { id: 'test-data', label: 'Test Data', icon: <TestTube className="w-5 h-5" /> },
  { id: 'work-instructions', label: 'Instructions', icon: <BookOpen className="w-5 h-5" /> },
  { id: 'user-management', label: 'Users', icon: <Users className="w-5 h-5" /> },
];

interface SidebarProps {
  activeModule: string;
  onNavigate: (moduleId: string) => void;
  isLanding?: boolean;
}

const Sidebar: React.FC<SidebarProps> = ({ activeModule, onNavigate, isLanding = false }) => {
  const [pinned, setPinned] = useState(() => localStorage.getItem('sidebar-pinned') !== 'false');

  const togglePin = () => {
    const next = !pinned;
    setPinned(next);
    localStorage.setItem('sidebar-pinned', String(next));
  };

  const goTo = (moduleId: string) => {
    onNavigate(moduleId);
    moduleNavigator.navigate(moduleId);
  };

  if (isLanding) return null;

  return (
    <aside className={`group ${pinned ? 'w-60' : 'w-16 hover:w-60'} glass flex flex-col items-center py-4 transition-all duration-300 shrink-0`}>
      <button
        type="button"
        onClick={togglePin}
        aria-label={pinned ? 'Unpin menu' : 'Pin menu'}
        aria-pressed={pinned}
        title={pinned ? 'Unpin menu' : 'Pin menu'}
        className="self-end mr-3 mt-1 flex w-10 h-10 items-center justify-center rounded-lg text-[#3f3f46] hover:bg-violet-600/10 hover:text-violet-400 cursor-pointer transition-all duration-200 focus-visible:outline focus-visible:outline-2 focus-visible:outline-[#38bdf8]"
      >
        {pinned ? <Pin className="w-4 h-4" /> : <PinOff className="w-4 h-4" />}
      </button>
      <nav className="flex flex-col items-center w-full">
        {MODULES.map((mod) => (
          <React.Fragment key={mod.id}>
            <button
              className={`w-[calc(100%-8px)] mx-auto flex items-center gap-3 min-h-[64px] py-3 px-4 text-[#71717a] hover:bg-violet-600/10 hover:text-violet-400 cursor-pointer transition-all duration-200 rounded-lg text-left ${
                activeModule === mod.id ? 'bg-violet-600/20 text-violet-400 shadow-[0_0_12px_rgba(139,92,246,0.15)]' : ''
              }`}
              onClick={() => goTo(mod.id)}
            >
              <span className="w-5 h-5 shrink-0 flex items-center justify-center">{mod.icon}</span>
              <span className={`text-base font-semibold text-[#a1a1aa] whitespace-nowrap transition-all duration-300 delay-150 ${pinned ? 'opacity-100' : 'w-0 overflow-hidden opacity-0 group-hover:opacity-100 group-hover:w-auto group-hover:overflow-visible'}`}>{mod.label}</span>
            </button>
            {mod.id === 'bom' && (
              // Nested child — the full genealogy page has no asset id of its own.
              <button
                type="button"
                className={`relative w-[calc(100%-8px)] mx-auto flex items-center gap-3 min-h-[40px] py-1.5 pl-10 pr-4 text-[#71717a] hover:bg-violet-600/10 hover:text-violet-400 cursor-pointer transition-all duration-200 rounded-lg text-left ${
                  activeModule === 'asset-genealogy' ? 'bg-violet-600/20 text-violet-400 shadow-[0_0_12px_rgba(139,92,246,0.15)]' : ''
                }`}
                onClick={() => goTo('asset-genealogy')}
              >
                {/* L-shaped tree link: drops from the BOM icon, elbows into this child's icon */}
                <span aria-hidden className="absolute -top-[22px] left-[26px] h-[42px] w-3.5 rounded-bl border-b border-l border-[#3f3f46]" />
                <span className="w-4 h-4 shrink-0 flex items-center justify-center"><ChartNetwork className="w-4 h-4 text-white" /></span>
                <span className={`text-sm font-medium text-[#a1a1aa] whitespace-nowrap transition-all duration-300 delay-150 ${pinned ? 'opacity-100' : 'w-0 overflow-hidden opacity-0 group-hover:opacity-100 group-hover:w-auto group-hover:overflow-visible'}`}>Genealogy</span>
              </button>
            )}
          </React.Fragment>
        ))}
      </nav>
    </aside>
  );
};

export default Sidebar;
