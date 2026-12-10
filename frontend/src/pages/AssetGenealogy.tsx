import React, { useEffect, useState } from 'react';
import { moduleNavigator } from '../services/api';
import { backButtonClass, backArrow } from './XBomItem';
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

  return (
    <div className="p-6">
      <div className="mb-4 flex items-center gap-4">
        <button
          onClick={() => moduleNavigator.navigateTo(entryId != null ? `/asset/${entryId}` : '/asset')}
          className={backButtonClass}
        >
          {backArrow}
          Back to Asset
        </button>
        <h2 className="text-xl font-semibold text-[#fafafa]">Asset Genealogy</h2>
      </div>
      <AssetGenealogyTree highlightId={entryId} heightClass="h-[calc(100vh-13rem)]" />
    </div>
  );
};

export default AssetGenealogy;