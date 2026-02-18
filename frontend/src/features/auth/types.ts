import { UserProfile, UserOrgSummary, Session as ApiSession, LoginRequest } from '@/api/types'

export type User = UserProfile

export interface Organization extends UserOrgSummary {
  // Frontend might use 'role' but backend sends 'roles'.
  // We should migrate to 'roles'.
  // Keeping 'role' for backward compatibility if needed, but optimally we should remove it.
  // For now, let's just use UserOrgSummary structure.
}

export interface Session extends ApiSession {
  // Augmenting if frontend adds these client-side, otherwise optional
  user_agent?: string
  ip_address?: string
  is_current?: boolean
}

export type AuthResponse = {
  user: User
  sessions: Session[]
  organizations: Organization[]
  active_org_id?: string
}

export type LoginPayload = LoginRequest
