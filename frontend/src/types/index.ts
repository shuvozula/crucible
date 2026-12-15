export interface MESModule {
  id: string;
  label: string;
  icon: string;
  path: string;
}

export interface Asset {
  id: number;
  assetCode: string;
  name: string;
  category?: string;
  status: string;
  statusKey?: string;
  description?: string;
  procurementType?: 'buy' | 'make' | 'outsource';
  vendorId?: number;
  vendorName?: string;
  versionId?: number;
}

export interface AssetFull extends Asset {
  unitOfMeasureId?: number;
  weight?: number;
  dimensions?: string;
  productId?: number;
  /** Purchased item cost captured by the Add-Asset wizard (Buy assets). */
  unitCost?: number;
  /** Vendor product link pasted into the wizard (Buy assets). */
  productUrl?: string;
  /** Original filename of the uploaded CAD drawing (Make assets). */
  cadDrawingFilename?: string;
  /** Rolled-up BOM cost, or the purchased unit cost; absent when the asset has neither. */
  rolledUpCost?: number | string | null;
  /** Unpriced lines behind the cost — the figure is then a lower bound. */
  unpricedCount?: number | null;
}

export interface BOMItem {
  id: number;
  xbomId: number;
  componentAssetId?: number;
  quantity: number;
  unitOfMeasureId?: number;
  bomLevel: 'FinalProduct' | 'SubAssembly' | 'Part';
  sequenceNumber?: number;
  notes?: string;
  referenceDesignatorId?: number;
  // Relations (optional, loaded on demand):
  unitOfMeasure?: { id: number; code: string; name: string };
  componentAsset?: { id: number; assetCode: string; name: string; procurementType?: string; vendorName?: string };
  referenceDesignator?: { id: number; designatorCode: string; category: string };
  bomLevelLabel?: string;
}

export interface Vendor {
  id: number;
  vendorName: string;
  description?: string;
  approvedVendor: boolean;
}

export interface ReferenceDesignator {
  id: number;
  designatorCode: string;
  category: string;
}

export interface AssetVersion {
  id: number;
  versionString: string;
  formatType: string;
  description?: string;
}

export interface NonConformance {
  id: number;
  code: string;
  title: string;
  severity: string;
  status: string;
  reportedBy?: string;
  createdAt: string;
}

export interface WorkOrder {
  id: number;
  workOrderNumber: string;
  productName: string;
  quantity: number;
  status: string;
  priority: string;
}

export interface PurchaseOrder {
  id: number;
  poNumber: string;
  supplier?: string;
  totalAmount?: number;
  status: string;
  orderDate?: string;
}

export interface ProductionRun {
  id: number;
  runNumber: string;
  workOrderId?: number;
  quantity: number;
  completedQuantity: number;
  status: string;
  startDate?: string;
}

export interface WorkInstruction {
  id: number;
  title: string;
  description?: string;
  version?: string;
  status: string;
  createdAt?: string;
}

export interface User {
  id: number;
  username: string;
  email: string;
  firstName?: string;
  lastName?: string;
  role: string;
  department?: string;
  isActive: boolean;
}

export interface UnitOfMeasure {
  id: number;
  code: string;
  name: string;
  description?: string;
  created_at: string;
  updated_at: string;
}

export interface CreateUomRequest {
  code: string;
  name: string;
  description?: string;
}

/** A physical storage cage — the catalog the Edit-Lot dropdown draws from. */
export interface Cage {
  id: number;
  code: string;
  name: string;
  /** Floor-plan canvas position; null falls back to auto-layout. */
  pos_x: number | null;
  pos_y: number | null;
  created_at: string;
  updated_at: string;
}

/** One row of `GET /api/inventory-lots`: a cage lot — physical identity +
 *  location, no quantity. List/detail rows carry the cage's code and name. */
export interface InventoryLot {
  id: number;
  cage_id: number;
  cage_code?: string;
  cage_name?: string;
  lot_number: string;
  /** Position relative to the parent cage; null falls back to auto-layout. */
  pos_x: number | null;
  pos_y: number | null;
  created_at: string;
  updated_at: string;
}

/** One row of `GET /api/inventory-lots/{id}/items`: a lot record stored in a
 *  cage lot, enriched with the asset identity its popover row navigates by. */
export interface LotItemRow {
  id: number;
  asset_id: number;
  asset_code?: string;
  asset_name?: string;
  quantity: number;
}
