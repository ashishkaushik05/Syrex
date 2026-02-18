import { create } from 'zustand'
import { devtools, persist } from 'zustand/middleware'
import { User, Organization, Session, LoginPayload } from './types'
import { auth } from '@/api/sdk/auth'
import { toast } from 'sonner'
import { AuthMeResponse } from '@/api/types'

interface AuthState {
  user: User | null
  sessions: Session[]
  organizations: Organization[]
  activeOrgId: string | null

  status: 'idle' | 'loading' | 'authenticated' | 'unauthenticated'

  login: (payload: LoginPayload) => Promise<void>
  logout: () => Promise<void>
  checkAuth: () => Promise<void>
  setActiveOrg: (orgId: string) => void
}

export const useAuthStore = create<AuthState>()(
  devtools(
    persist(
      (set, get) => ({
        user: null,
        sessions: [],
        organizations: [],
        activeOrgId: null,
        status: 'idle',

        login: async (payload) => {
          set({ status: 'loading' })
          try {
            // 1. Login to get session cookie/token
            await auth.login(payload)

            // 2. Fetch user profile and context
            const data: AuthMeResponse = await auth.getMe()

            set({
              user: data.user,
              sessions: [], // Backend AuthMeResponse doesn't include sessions currently
              organizations: data.organizations,
              // Default to first org if available
              activeOrgId: data.organizations?.[0]?.id ?? null,
              status: 'authenticated',
            })
            toast.success('Welcome back!')
          } catch (error) {
            set({ status: 'unauthenticated', user: null })
            toast.error('Login failed. Please check your credentials.')
            throw error
          }
        },

        logout: async () => {
          try {
            await auth.logout()
          } catch (error) {
            console.error('Logout failed', error)
          } finally {
            set({
              user: null,
              sessions: [],
              organizations: [],
              activeOrgId: null,
              status: 'unauthenticated',
            })
          }
        },

        checkAuth: async () => {
          set({ status: 'loading' })
          try {
            const data: AuthMeResponse = await auth.getMe()
            set({
              user: data.user,
              sessions: [],
              organizations: data.organizations,
              // Keep existing activeOrgId if valid, otherwise default
              activeOrgId: get().activeOrgId || (data.organizations?.[0]?.id ?? null),
              status: 'authenticated',
            })
          } catch (error) {
            set({ status: 'unauthenticated', user: null })
          }
        },

        setActiveOrg: (orgId) => {
          set({ activeOrgId: orgId })
        },
      }),
      {
        name: 'syrex-store-auth', // Renamed to slightly different key to force refresh if needed, or keep same? Kept similar but clearer
        partialize: (state) => ({
          user: state.user,
          organizations: state.organizations,
          activeOrgId: state.activeOrgId,
          sessions: state.sessions,
        }),
      },
    ),
  ),
)
