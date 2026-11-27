import React, { useState } from 'react';
import { Search, Command } from 'lucide-react';
import { moduleNavigator } from '../../services/api';

const Header: React.FC = () => {
  const [aiQuery, setAiQuery] = useState('');
  const [isFocused, setIsFocused] = useState(false);

  const handleLogoClick = () => {
    moduleNavigator.navigate('home');
  };

  const handleAISubmit = () => {
    if (aiQuery.trim()) {
      console.log('AI query:', aiQuery);
      setAiQuery('');
    }
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if ((e.metaKey || e.ctrlKey) && e.key === 'k') {
      e.preventDefault();
      (document.querySelector('.search-input') as HTMLInputElement)?.focus();
    }
  };

  return (
    <header
      className="h-16 bg-gradient-to-r from-[#0c0c0f] to-[#0f1525] border-b border-[#27272a] flex items-center justify-between px-6 shadow-sm z-50"
      onKeyDown={handleKeyDown}
    >
      {/* Left: Logo */}
      <div className="flex items-center gap-2 cursor-pointer" onClick={handleLogoClick}>
        <span className="text-2xl font-extralight tracking-tight"><span className="bg-gradient-to-r from-violet-400 to-fuchsia-400 bg-clip-text text-transparent">Crucible</span><span className="text-[#a1a1aa]">OS</span></span>
      </div>

      {/* Center: AI Search */}
      <div className="w-full max-w-[520px] relative py-[12px]">
        <Search className="absolute left-3.5 top-1/2 -translate-y-1/2 text-[#71717a] w-[18px] h-[18px] pointer-events-none" />
        <input
          type="text"
          placeholder='Ask AI — e.g., "Show me all work orders for this week"'
          value={aiQuery}
          onChange={(e) => setAiQuery(e.target.value)}
          onFocus={() => setIsFocused(true)}
          onBlur={() => setIsFocused(false)}
          onKeyDown={(e) => {
            if (e.key === 'Enter') handleAISubmit();
          }}
          className={`search-input w-full pl-10 pr-20 py-[10px] bg-[#09090b] border border-[#27272a] rounded-lg text-sm text-[#fafafa] placeholder-[#71717a] transition-all duration-300 ${
            isFocused
              ? 'border-violet-600/60 shadow-[0_0_24px_rgba(139,92,246,0.25)] ring-1 ring-violet-600/40 bg-[#09090b]'
              : 'border-[#27272a] hover:border-[#3f3f46] bg-[#09090b]'
          } focus:outline-none`}
        />
        <span className="absolute right-3 top-1/2 -translate-y-1/2 flex items-center gap-1 text-[10px] px-1.5 py-0.5 bg-zinc-700/50 text-[#a1a1aa] rounded font-mono">
          <Command className="inline w-3 h-3 -translate-y-[1px]" />K
        </span>
      </div>

      {/* Right: spacer (reserved for future user avatar) */}
      <div className="w-10" />
    </header>
  );
};

export default Header;
