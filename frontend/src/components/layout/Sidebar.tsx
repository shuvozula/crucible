import React, { useState } from 'react';
import { Factory, ListTree, Package, Warehouse, ClipboardList, ShoppingCart, Kanban, Settings as SettingsIcon, TestTube, Users, Ruler, Cog, Pin, PinOff, Map, BookOpen, Wrench, Hammer } from 'lucide-react';
import { moduleNavigator } from '../../services/api';

export interface MESModule {
  id: string;
  label: string;
  icon: string;
}

const MODULES: Array<{ id: string; label: string; icon: JSX.Element }> = [
  { id: 'asset', label: 'Assets', icon: <Factory className="w-5 h-5" /> },
  { id: 'bom', label: 'BOM', icon: <ListTree className="w-5 h-5" /> },
  { id: 'inventory', label: 'Inventory', icon: <Package className="w-5 h-5" /> },
  { id: 'development', label: 'Development', icon: <Kanban className="w-5 h-5" /> },
  { id: 'production-runs', label: 'Production', icon: <SettingsIcon className="w-5 h-5" /> },
  { id: 'test-data', label: 'Test Data', icon: <TestTube className="w-5 h-5" /> },
  { id: 'user-management', label: 'Users', icon: <Users className="w-5 h-5" /> },
  { id: 'settings', label: 'Settings', icon: <Cog className="w-5 h-5" /> },
];

// Hub-and-spoke glyph for Genealogy: one hub, five spokes at scattered angles.
const GENEALOGY_ICON = (
  <svg xmlns="http://www.w3.org/2000/svg" className="w-5 h-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
    <circle cx="12" cy="12" r="2.5" />
    <path d="M12 12l8.7 2.3M12 12l.8 9M12 12l-7.8 4.5M12 12l-6.9-5.8M12 12l3.1-8.5" />
    <circle cx="20.7" cy="14.3" r="1.6" fill="currentColor" />
    <circle cx="12.8" cy="21" r="1.6" fill="currentColor" />
    <circle cx="4.2" cy="16.5" r="1.6" fill="currentColor" />
    <circle cx="5.1" cy="6.2" r="1.6" fill="currentColor" />
    <circle cx="15.1" cy="3.5" r="1.6" fill="currentColor" />
  </svg>
);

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
      <nav className="flex min-h-0 flex-1 flex-col items-center overflow-y-auto w-full">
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
            {mod.id === 'asset' && (
              // Nested child — the full genealogy page has no asset id of its own.
              <button
                type="button"
                className={`relative w-[calc(100%-8px)] mx-auto flex items-center gap-3 min-h-[40px] py-1.5 pr-4 text-[#71717a] hover:bg-violet-600/10 hover:text-violet-400 cursor-pointer transition-all duration-200 rounded-lg text-left ${pinned ? 'pl-10' : 'pl-4 group-hover:pl-10'} ${
                  activeModule === 'asset-genealogy' ? 'bg-violet-600/20 text-violet-400 shadow-[0_0_12px_rgba(139,92,246,0.15)]' : ''
                }`}
                onClick={() => goTo('asset-genealogy')}
              >
                <span className="w-5 h-5 shrink-0 flex items-center justify-center">{GENEALOGY_ICON}</span>
                <span className={`text-sm font-medium text-[#a1a1aa] whitespace-nowrap transition-all duration-300 delay-150 ${pinned ? 'opacity-100' : 'w-0 overflow-hidden opacity-0 group-hover:opacity-100 group-hover:w-auto group-hover:overflow-visible'}`}>Genealogy</span>
              </button>
            )}
            {mod.id === 'inventory' && (
              // Nested child — the cage catalog the Edit-Lot dropdown draws from.
              <button
                type="button"
                className={`relative w-[calc(100%-8px)] mx-auto flex items-center gap-3 min-h-[40px] py-1.5 pr-4 text-[#71717a] hover:bg-violet-600/10 hover:text-violet-400 cursor-pointer transition-all duration-200 rounded-lg text-left ${pinned ? 'pl-10' : 'pl-4 group-hover:pl-10'} ${
                  activeModule === 'cages' ? 'bg-violet-600/20 text-violet-400 shadow-[0_0_12px_rgba(139,92,246,0.15)]' : ''
                }`}
                onClick={() => goTo('cages')}
              >
                <span className="w-5 h-5 shrink-0 flex items-center justify-center"><Warehouse className="w-5 h-5" /></span>
                <span className={`text-sm font-medium text-[#a1a1aa] whitespace-nowrap transition-all duration-300 delay-150 ${pinned ? 'opacity-100' : 'w-0 overflow-hidden opacity-0 group-hover:opacity-100 group-hover:w-auto group-hover:overflow-visible'}`}>Cages</span>
              </button>
            )}
            {mod.id === 'production-runs' && (
              // Nested children — buying the parts, running the job, the recipes
              // it follows, and the floor it runs on.
              <>
                <button
                  type="button"
                  className={`relative w-[calc(100%-8px)] mx-auto flex items-center gap-3 min-h-[40px] py-1.5 pr-4 text-[#71717a] hover:bg-violet-600/10 hover:text-violet-400 cursor-pointer transition-all duration-200 rounded-lg text-left ${pinned ? 'pl-10' : 'pl-4 group-hover:pl-10'} ${
                    activeModule === 'purchase-orders' ? 'bg-violet-600/20 text-violet-400 shadow-[0_0_12px_rgba(139,92,246,0.15)]' : ''
                  }`}
                  onClick={() => goTo('purchase-orders')}
                >
                  <span className="w-5 h-5 shrink-0 flex items-center justify-center"><ShoppingCart className="w-5 h-5" /></span>
                  <span className={`text-sm font-medium text-[#a1a1aa] whitespace-nowrap transition-all duration-300 delay-150 ${pinned ? 'opacity-100' : 'w-0 overflow-hidden opacity-0 group-hover:opacity-100 group-hover:w-auto group-hover:overflow-visible'}`}>Purchase</span>
                </button>
                <button
                  type="button"
                  className={`relative w-[calc(100%-8px)] mx-auto flex items-center gap-3 min-h-[40px] py-1.5 pr-4 text-[#71717a] hover:bg-violet-600/10 hover:text-violet-400 cursor-pointer transition-all duration-200 rounded-lg text-left ${pinned ? 'pl-10' : 'pl-4 group-hover:pl-10'} ${
                    activeModule === 'work-orders' ? 'bg-violet-600/20 text-violet-400 shadow-[0_0_12px_rgba(139,92,246,0.15)]' : ''
                  }`}
                  onClick={() => goTo('work-orders')}
                >
                  <span className="w-5 h-5 shrink-0 flex items-center justify-center"><ClipboardList className="w-5 h-5" /></span>
                  <span className={`text-sm font-medium text-[#a1a1aa] whitespace-nowrap transition-all duration-300 delay-150 ${pinned ? 'opacity-100' : 'w-0 overflow-hidden opacity-0 group-hover:opacity-100 group-hover:w-auto group-hover:overflow-visible'}`}>Work Orders</span>
                </button>
                <button
                  type="button"
                  className={`relative w-[calc(100%-8px)] mx-auto flex items-center gap-3 min-h-[40px] py-1.5 pr-4 text-[#71717a] hover:bg-violet-600/10 hover:text-violet-400 cursor-pointer transition-all duration-200 rounded-lg text-left ${pinned ? 'pl-10' : 'pl-4 group-hover:pl-10'} ${
                    activeModule === 'work-instructions' ? 'bg-violet-600/20 text-violet-400 shadow-[0_0_12px_rgba(139,92,246,0.15)]' : ''
                  }`}
                  onClick={() => goTo('work-instructions')}
                >
                  <span className="w-5 h-5 shrink-0 flex items-center justify-center"><BookOpen className="w-5 h-5" /></span>
                  <span className={`text-sm font-medium text-[#a1a1aa] whitespace-nowrap transition-all duration-300 delay-150 ${pinned ? 'opacity-100' : 'w-0 overflow-hidden opacity-0 group-hover:opacity-100 group-hover:w-auto group-hover:overflow-visible'}`}>Work Instructions</span>
                </button>
                <button
                  type="button"
                  className={`relative w-[calc(100%-8px)] mx-auto flex items-center gap-3 min-h-[40px] py-1.5 pr-4 text-[#71717a] hover:bg-violet-600/10 hover:text-violet-400 cursor-pointer transition-all duration-200 rounded-lg text-left ${pinned ? 'pl-10' : 'pl-4 group-hover:pl-10'} ${
                    activeModule === 'work-centers' ? 'bg-violet-600/20 text-violet-400 shadow-[0_0_12px_rgba(139,92,246,0.15)]' : ''
                  }`}
                  onClick={() => goTo('work-centers')}
                >
                  <span className="w-5 h-5 shrink-0 flex items-center justify-center"><Map className="w-5 h-5" /></span>
                  <span className={`text-sm font-medium text-[#a1a1aa] whitespace-nowrap transition-all duration-300 delay-150 ${pinned ? 'opacity-100' : 'w-0 overflow-hidden opacity-0 group-hover:opacity-100 group-hover:w-auto group-hover:overflow-visible'}`}>Work Centers</span>
                </button>
              </>
            )}
            {mod.id === 'settings' && (
              // Nested children — configuration registries, not modules of their own.
              <>
                <button
                  type="button"
                  className={`relative w-[calc(100%-8px)] mx-auto flex items-center gap-3 min-h-[40px] py-1.5 pr-4 text-[#71717a] hover:bg-violet-600/10 hover:text-violet-400 cursor-pointer transition-all duration-200 rounded-lg text-left ${pinned ? 'pl-10' : 'pl-4 group-hover:pl-10'} ${
                    activeModule === 'unit-of-measures' ? 'bg-violet-600/20 text-violet-400 shadow-[0_0_12px_rgba(139,92,246,0.15)]' : ''
                  }`}
                  onClick={() => goTo('unit-of-measures')}
                >
                  <span className="w-5 h-5 shrink-0 flex items-center justify-center"><Ruler className="w-5 h-5" /></span>
                  <span className={`text-sm font-medium text-[#a1a1aa] whitespace-nowrap transition-all duration-300 delay-150 ${pinned ? 'opacity-100' : 'w-0 overflow-hidden opacity-0 group-hover:opacity-100 group-hover:w-auto group-hover:overflow-visible'}`}>Units of Measure</span>
                </button>
                <button
                  type="button"
                  className={`relative w-[calc(100%-8px)] mx-auto flex items-center gap-3 min-h-[40px] py-1.5 pr-4 text-[#71717a] hover:bg-violet-600/10 hover:text-violet-400 cursor-pointer transition-all duration-200 rounded-lg text-left ${pinned ? 'pl-10' : 'pl-4 group-hover:pl-10'} ${
                    activeModule === 'tools' ? 'bg-violet-600/20 text-violet-400 shadow-[0_0_12px_rgba(139,92,246,0.15)]' : ''
                  }`}
                  onClick={() => goTo('tools')}
                >
                  <span className="w-5 h-5 shrink-0 flex items-center justify-center"><Wrench className="w-5 h-5" /></span>
                  <span className={`text-sm font-medium text-[#a1a1aa] whitespace-nowrap transition-all duration-300 delay-150 ${pinned ? 'opacity-100' : 'w-0 overflow-hidden opacity-0 group-hover:opacity-100 group-hover:w-auto group-hover:overflow-visible'}`}>Tools</span>
                </button>
                <button
                  type="button"
                  className={`relative w-[calc(100%-8px)] mx-auto flex items-center gap-3 min-h-[40px] py-1.5 pr-4 text-[#71717a] hover:bg-violet-600/10 hover:text-violet-400 cursor-pointer transition-all duration-200 rounded-lg text-left ${pinned ? 'pl-10' : 'pl-4 group-hover:pl-10'} ${
                    activeModule === 'equipment' ? 'bg-violet-600/20 text-violet-400 shadow-[0_0_12px_rgba(139,92,246,0.15)]' : ''
                  }`}
                  onClick={() => goTo('equipment')}
                >
                  <span className="w-5 h-5 shrink-0 flex items-center justify-center"><Hammer className="w-5 h-5" /></span>
                  <span className={`text-sm font-medium text-[#a1a1aa] whitespace-nowrap transition-all duration-300 delay-150 ${pinned ? 'opacity-100' : 'w-0 overflow-hidden opacity-0 group-hover:opacity-100 group-hover:w-auto group-hover:overflow-visible'}`}>Equipment</span>
                </button>
              </>
            )}
          </React.Fragment>
        ))}
      </nav>
    </aside>
  );
};

export default Sidebar;