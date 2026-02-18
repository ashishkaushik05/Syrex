export enum ComplaintStatus {
  OPEN = 'OPEN',
  ASSIGNED = 'ASSIGNED',
  IN_PROGRESS = 'IN_PROGRESS',
  RESOLVED = 'RESOLVED',
  REJECTED = 'REJECTED',
  CLOSED = 'CLOSED',
}

export enum ComplaintPriority {
  LOW = 'LOW',
  MEDIUM = 'MEDIUM',
  HIGH = 'HIGH',
  CRITICAL = 'CRITICAL',
}

export interface Complaint {
  id: string
  title: string
  description: string
  status: ComplaintStatus
  priority: ComplaintPriority
  customer_id: string
  customer_name?: string // Joined/enriched
  outlet_id?: string
  outlet_name?: string // Joined/enriched
  assigned_to?: string // User ID
  assigned_engineer_name?: string // Joined/enriched
  resolution_notes?: string
  created_at: string
  updated_at: string
}

export interface CreateComplaintDto {
  title: string
  description: string
  priority: ComplaintPriority
  customer_id: string
  outlet_id?: string
}

export interface UpdateComplaintDto {
  title?: string
  description?: string
  priority?: ComplaintPriority
}

export interface AssignComplaintDto {
  engineer_id: string
}

export interface ResolveComplaintDto {
  resolution_notes: string
}

export interface RejectComplaintDto {
  reason: string
}

export interface ComplaintListParams {
  page?: number
  limit?: number
  status?: ComplaintStatus
  priority?: ComplaintPriority
  assigned_to?: string
  customer_id?: string
  outlet_id?: string
  search?: string
}
