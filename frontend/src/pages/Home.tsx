import React from 'react';
import { moduleNavigator } from '../services/api';

const MODULES = [
  { id: 'assets', label: 'Assets', icon: '/circuit-board.png', desc: 'Equipment & assets' },
  { id: 'bom', label: 'BOM Mgmt', icon: '\u{1F4CB}', desc: 'Bill of materials' },
  { id: 'non-conformances', label: 'Non Conformances', icon: '⚠️', desc: 'Quality deviations' },
  { id: 'work-orders', label: 'Work Orders', icon: '\u{1F4DD}', desc: 'Production orders' },
  { id: 'purchase-orders', label: 'Purchase Orders', icon: '\u{1F6D2}', desc: 'Procurement' },
  { id: 'production-runs', label: 'Production Runs', icon: '⚙️', desc: 'Active runs' },
  { id: 'test-data', label: 'Test Data', icon: '\u{1F4CA}', desc: 'Testing & validation' },
  { id: 'work-instructions', label: 'Work Instructions', icon: '\u{1F4D6}', desc: 'SOPs' },
  { id: 'user-management', label: 'User Mgmt', icon: '\u{1F465}', desc: 'Users & roles' },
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

  const stats = Object.entries(MODULE_STAT_DATA).map(([key, data]) => ({
    key,
    value: data.statValue,
    label: data.statLabel,
    navigateId: key,
  }));

  return (
    <div className="min-h-screen flex flex-col bg-gradient-to-b from-[#09090b] via-[#18181b]/30 to-[#09090b] animate-fadeIn">
      {/* Hero section */}
      <div className="flex flex-col items-center justify-center flex-1 px-6 pb-8">
        {/* Stats bar — top row */}
        <div className="grid grid-cols-2 sm:grid-cols-4 gap-4 w-full max-w-3xl mb-10">
          {stats.map((stat) => (
            <button
              key={stat.key}
              className="glass-card p-4 text-center hover:border-violet-600/50 hover:shadow-[0_0_16px_rgba(139,92,246,0.1)] transition-all duration-300 cursor-pointer group"
              onClick={() => handleModuleClick(stat.navigateId)}
            >
              <span className="block text-2xl font-bold text-gradient-blue">{stat.value}</span>
              <span className="block text-xs text-[#a1a1aa] mt-1">{stat.label}</span>
            </button>
          ))}
        </div>

        {/* Title — hero size */}
        <h1 className="text-7xl sm:text-8xl font-extralight tracking-tight mb-6 select-none">
          <span className="bg-gradient-to-r from-violet-400 to-fuchsia-400 bg-clip-text text-transparent">Crucible</span><span className="text-[#a1a1aa]">MES</span>
        </h1>

        {/* AI Prompt input */}
        <div className="w-full max-w-2xl">
          <div className="relative">
            <input
              type="text"
              placeholder="Ask anything — e.g. 'Show me all open non-conformances' or 'Create a production run for Batch 42'"
              className="w-full glass-card px-5 py-4 text-[#fafafa] text-base placeholder:text-[#52525b] border border-[#27272a] rounded-xl focus:outline-none focus:border-violet-500/60 focus:ring-2 focus:ring-violet-500/20 transition-all duration-200"
            />
          </div>
        </div>
      </div>

      {/* Module Cards */}
      <div className="pb-10 px-6">
        <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-5 gap-4 max-w-6xl mx-auto">
          {MODULES.map((mod) => (
            <button
              key={mod.id}
              className="glass-card p-5 text-center hover:border-violet-600/40 hover:shadow-[0_0_20px_rgba(139,92,246,0.12)] hover:-translate-y-1 transition-all duration-300 cursor-pointer group"
              onClick={() => handleModuleClick(mod.id)}
            >
              {mod.icon.startsWith('/') ? (
                <img src={mod.icon} alt={mod.label} className="block text-2xl mb-3 h-8 w-auto mx-auto group-hover:scale-110 transition-transform duration-300" />
              ) : (
                <span className="block text-2xl mb-3 group-hover:scale-110 transition-transform duration-300">{mod.icon}</span>
              )}
              <h3 className="font-semibold text-[#fafafa]">{mod.label}</h3>
              <p className="text-xs text-[#71717a] mt-1">{mod.desc}</p>
            </button>
          ))}
        </div>
      </div>

      <p className="text-center text-[10px] text-[#71717a] pb-6 pt-0"><span className="bg-gradient-to-r from-violet-400 to-fuchsia-400 bg-clip-text text-transparent">Crucible</span>MES &copy; 2026</p>
    </div>
  );
};

export default Home;
