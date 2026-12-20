import React, { Suspense, useEffect, useState } from 'react';
import SideDrawer, { PanelField } from './SideDrawer';
import LabelBubble from './LabelBubble';
import LowerBoundArrow from './LowerBoundArrow';
import { api, moduleNavigator } from '../services/api';
import {
  ASSET_CATEGORIES,
  ASSET_STATUSES,
  PROCUREMENT_COLORS,
  PROCUREMENT_TYPES,
} from '../constants/assetOptions';
import { CATEGORY_MAP, EQUIPMENT_TAG } from '../constants/categoryMap';
import { STATUS_COLORS } from '../constants/statusColors';
import { formatMoney } from '../utils/money';
import { categoryKeyOf } from '../utils/swimlanes';
import type { AssetFull } from '../types';

const CadViewer = React.lazy(() => import('./CadViewer'));

/**
 * The asset detail drawer — the Development board's short read-only panel,
 * shared with the Work-Orders page (fetch-on-open, spinner, failure message
 * and the "Open full asset page →" footer all unchanged). showCadBom adds
 * the two links the Work-Orders spec asked for: the CAD drawing (opens the
 * CadViewer modal on top of the drawer) and the asset's BOM list
 * (/boms?asset_id=N — the same route the violet BOM icon uses).
 */
interface AssetDetailPanelProps {
  assetId: number;
  onClose: () => void;
  showCadBom?: boolean;
}

const PanelBody: React.FC<{ asset: AssetFull }> = ({ asset }) => {
  const cat = CATEGORY_MAP[categoryKeyOf(asset.category)];
  // Legacy post-queue statuses are no longer in ASSET_STATUSES — show the raw key.
  const statusLabel = ASSET_STATUSES.find((s) => s.key === asset.statusKey)?.label ?? asset.statusKey ?? '';
  const ptLabel =
    PROCUREMENT_TYPES.find((pt) => pt.key === asset.procurementType)?.label ?? asset.procurementType ?? '';

  return (
    <div className="flex flex-col gap-4">
      <PanelField label="Name">{asset.name || '—'}</PanelField>
      <div className="flex flex-wrap items-center gap-2">
        {cat && <LabelBubble label={cat.label} color={cat} />}
        {asset.isEquipment && <LabelBubble label={EQUIPMENT_TAG.label} color={EQUIPMENT_TAG} />}
        {asset.statusKey && <LabelBubble label={statusLabel} color={STATUS_COLORS[asset.statusKey]} />}
        {asset.procurementType && <LabelBubble label={ptLabel} color={PROCUREMENT_COLORS[asset.procurementType]} />}
      </div>
      <PanelField label="Description">{asset.description || '—'}</PanelField>
      <PanelField label="Rolled-up cost">
        <span className="inline-flex items-center gap-1 text-[#34d399]">
          {formatMoney(asset.rolledUpCost)}
          {(asset.unpricedCount ?? 0) > 0 && <LowerBoundArrow small />}
        </span>
      </PanelField>
      {asset.dimensions && <PanelField label="Dimensions">{asset.dimensions}</PanelField>}
      {asset.weight != null && <PanelField label="Weight">{String(asset.weight)}</PanelField>}
      {asset.productUrl && (
        <PanelField label="Product URL">
          <a
            href={asset.productUrl}
            target="_blank"
            rel="noreferrer"
            className="break-all text-violet-400 hover:text-violet-300"
          >
            {asset.productUrl}
          </a>
        </PanelField>
      )}
    </div>
  );
};

const AssetDetailPanel: React.FC<AssetDetailPanelProps> = ({ assetId, onClose, showCadBom = false }) => {
  const [asset, setAsset] = useState<AssetFull | null>(null);
  const [failed, setFailed] = useState(false);
  const [showCadViewer, setShowCadViewer] = useState(false);

  // The panel is a short version of the asset page: fetch details on open.
  useEffect(() => {
    setAsset(null);
    setFailed(false);
    let cancelled = false;
    api.assets
      .getById(assetId)
      .then((data) => {
        if (!cancelled) setAsset(data as AssetFull);
      })
      .catch(() => {
        if (!cancelled) setFailed(true);
      });
    return () => {
      cancelled = true;
    };
  }, [assetId]);

  return (
    <>
      <SideDrawer
        title={asset?.assetCode ?? `Asset #${assetId}`}
        onClose={onClose}
        footer={
          <button
            type="button"
            onClick={() => {
              onClose();
              moduleNavigator.navigateTo(`/asset/${assetId}`);
            }}
            className="w-full rounded-md bg-violet-600 px-3 py-2 text-sm font-medium text-white transition-colors hover:bg-violet-500"
          >
            Open full asset page →
          </button>
        }
      >
        {failed ? (
          <p className="text-sm text-[#f87171]">Could not load this asset.</p>
        ) : !asset ? (
          <div className="flex justify-center py-10">
            <div className="h-6 w-6 animate-spin rounded-full border-2 border-[#334155] border-t-violet-500" />
          </div>
        ) : (
          <>
            <PanelBody asset={asset} />
            {showCadBom && (
              <div className="mt-4 flex flex-col gap-4">
                {asset.cadDrawingFilename && (
                  <PanelField label="CAD Drawing">
                    <span className="inline-flex min-w-0 items-baseline gap-2">
                      <span className="truncate">{asset.cadDrawingFilename}</span>
                      <button
                        type="button"
                        onClick={() => setShowCadViewer(true)}
                        className="shrink-0 text-xs text-violet-400 hover:text-violet-300"
                      >
                        View 3D
                      </button>
                    </span>
                  </PanelField>
                )}
                <PanelField label="BOM">
                  <button
                    type="button"
                    onClick={() => {
                      // No onClose: keeps the drawer id persisted so Back reopens it.
                      moduleNavigator.navigateTo(`/boms?asset_id=${asset.id}`);
                    }}
                    className="text-left text-xs text-violet-400 hover:text-violet-300"
                  >
                    View BOM →
                  </button>
                </PanelField>
              </div>
            )}
          </>
        )}
      </SideDrawer>
      {/* CAD Viewer modal — lazy-loaded, renders on top of the drawer. */}
      {showCadViewer && asset && (
        <Suspense
          fallback={
            <div className="fixed inset-0 z-50 flex items-center justify-center bg-black bg-opacity-75">
              <div className="text-white">Loading viewer...</div>
            </div>
          }
        >
          <CadViewer
            assetId={asset.id}
            assetCode={asset.assetCode}
            assetName={asset.name}
            assetDescription={asset.description}
            assetCategory={asset.category}
            onClose={() => setShowCadViewer(false)}
          />
        </Suspense>
      )}
    </>
  );
};

export default AssetDetailPanel;