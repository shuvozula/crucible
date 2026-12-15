import React, { useEffect, useState } from 'react';
import { moduleNavigator } from '../services/api';
import AssetGenealogyTree from '../components/AssetGenealogyTree';

// /asset-genealogy/{id} — mirrors readAssetId in Assets.tsx: the first
// segment has to BE the module, or the id never parses.
const readGenealogyId = (): number | null => {
  const segs = window.location.pathname.split('/').filter(Boolean);
  if (segs[0] !== 'asset-genealogy') return null;
  const id = segs[1] ? Number(segs[1]) : NaN;
  return Number.isInteger(id) && id > 0 ? id : null;
};

const AssetGenealogy: React.FC = () => {
  // The route is authoritative — back/forward and moduleNavigator re-read it.
  const [entryId, setEntryId] = useState<number | null>(readGenealogyId);
  useEffect(() => {
    const sync = () => setEntryId(readGenealogyId());
    window.addEventListener('popstate', sync);
    const unsub = moduleNavigator.subscribe(sync);
    return () => { window.removeEventListener('popstate', sync); unsub(); };
  }, []);

  // "BOM Tree" keeps the genealogy forest; "Product Sim" embeds the rocket
  // blow-up that sim/build.mjs copies into public/sim (Vite serves public/ at root).
  const [tab, setTab] = useState<'tree' | 'sim'>('tree');

  return (
    <div className="p-6">
      <div className="mb-4 flex items-center gap-4">
        <h2 className="text-xl font-semibold text-[#fafafa]">Genealogy</h2>
      </div>
      <div className="mb-4 flex gap-1 border-b border-[#27272a]">
        {([['tree', 'BOM Tree'], ['sim', 'Product Sim']] as const).map(([key, label]) => (
          <button
            key={key}
            type="button"
            onClick={() => setTab(key)}
            className={
              'px-4 py-2 text-sm transition-colors duration-150 ' +
              (tab === key
                ? 'border-b-2 border-violet-400 text-[#fafafa]'
                : 'text-[#a1a1aa] hover:text-[#fafafa]')
            }
          >
            {label}
          </button>
        ))}
      </div>
      {tab === 'tree' ? (
        <AssetGenealogyTree highlightId={entryId} heightClass="h-[calc(100vh-17rem)]" />
      ) : (
        <iframe
          src="/sim/rocket.html"
          title="Product Sim — Starship-class rocket blow-up"
          className="w-full h-[calc(100vh-17rem)] rounded-lg border border-[#27272a]"
        />
      )}
    </div>
  );
};

export default AssetGenealogy;