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

const TABS = [
  {key: 'tree', label: 'BOM TREE'},
  {key: 'product', label: 'PRODUCT'},
];

const AssetGenealogy: React.FC = () => {
  // The route is authoritative — back/forward and moduleNavigator re-read it.
  const [entryId, setEntryId] = useState<number | null>(readGenealogyId);
  const [tab, setTab] = useState('tree');
  useEffect(() => {
    const sync = () => setEntryId(readGenealogyId());
    window.addEventListener('popstate', sync);
    const unsub = moduleNavigator.subscribe(sync);
    return () => { window.removeEventListener('popstate', sync); unsub(); };
  }, []);

  return (
    <div className="p-6">
      <div className="mb-4 flex items-center gap-4">
        <h2 className="text-xl font-semibold text-[#fafafa]">Genealogy</h2>
        <div className="flex gap-1 rounded-md border border-[#27272a] bg-[#1c1c1f] p-1">
          {TABS.map((t) => (
            <button
              key={t.key}
              type="button"
              onClick={() => setTab(t.key)}
              className={`rounded px-3 py-1 text-xs font-semibold tracking-wide transition-colors ${
                tab === t.key ? 'bg-violet-500/20 text-violet-300' : 'text-[#71717a] hover:text-[#a1a1aa]'
              }`}
            >
              {t.label}
            </button>
          ))}
        </div>
      </div>
      {tab === 'tree' ? (
        <AssetGenealogyTree highlightId={entryId} heightClass="h-[calc(100vh-13rem)]" />
      ) : (
        // The teardown sim is a self-contained offline page; the iframe keeps its
        // WebGL context and console out of the app bundle. Mounted only on the tab.
        <iframe
          src="/sim/astra4-live.html"
          title="Rocket 058 — interactive product view"
          className="w-full rounded-lg border border-[#27272a] bg-[#ece7dd]"
          style={{height: 'calc(100vh - 13rem)'}}
          allow="fullscreen"
        />
      )}
    </div>
  );
};

export default AssetGenealogy;