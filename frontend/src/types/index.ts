export interface ProductionData {
  id: string;
  timestamp: Date;
  product_type: string;
  quantity: number;
  status: string;
}

export interface QualityData {
  id: string;
  timestamp: Date;
  product_type: string;
  defect_rate: number;
  pass_rate: number;
}

export interface MaintenanceData {
  id: string;
  equipment_id: string;
  last_maintenance: Date;
  next_maintenance: Date | null;
  status: string;
}