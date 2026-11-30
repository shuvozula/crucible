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
}

export interface AssetFull extends Asset {
  unitOfMeasure?: string;
  weight?: number;
  dimensions?: string;
  productId?: number;
}

export interface BOMItem {
  id: number;
  parentId?: number;
  name: string;
  quantity: number;
  unitOfMeasure?: string;
  notes?: string;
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

export interface InventoryItem {
  id: number;
  name: string;
  sku: string;
  quantity: number;
  unitOfMeasure?: string;
  location?: string;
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
