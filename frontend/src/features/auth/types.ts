export interface User {
  id: string
  email: string
  name: string
  phone: string
}

export interface Organization {
  id: string
  name: string
  role: string
  permissions: string[]
}

export interface Session {
  id: string
  user_agent: string
  ip_address: string
  created_at: string
  expires_at: string
  is_current: boolean
}

export interface AuthResponse {
  user: User
  sessions: Session[]
  organizations: Organization[]
  active_org_id?: string
}

export interface LoginPayload {
  email: string
  password?: string
  phone?: string
  otp?: string
  // method: 'password' | 'otp' // Assuming we might need this, but sticking to standard fields for now.
}
