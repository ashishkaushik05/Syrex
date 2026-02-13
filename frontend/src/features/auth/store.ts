import { create } from 'zustand'
import { devtools, persist } from 'zustand/middleware'
import { User, Organization, Session, LoginPayload } from './types'
import { authApi } from './api'
import { toast } from 'sonner'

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
            const response = await authApi.login(payload)
            const data = response.data
            
            // Assuming the backend returns the same structure on login as /me
            // If not, we might need a separate call to /me or adjust types.
            // Based on standard practices, login usually returns tokens or user data.
            // If login only sets cookie, we should call checkAuth immediately after.
            
            // For now, let's assume we need to fetch /me after login if response is empty/basic
            // But spec says /me returns the bootstrap data. 
            // Let's assume login returns similar data or we chain getMe.
            // If login returns { success: true }, we must call getMe.
            
            // Let's try to interpret the response. If it has user, use it.
            if (data.user) {
               set({
                user: data.user,
                sessions: data.sessions || [],
                organizations: data.organizations || [],
                activeOrgId: data.active_org_id || (data.organizations?.[0]?.id ?? null),
                status: 'authenticated',
              })
            } else {
                // Determine if we need to call checkAuth
                 await get().checkAuth()
            }
            toast.success('Welcome back!')
          } catch (error) {
            set({ status: 'unauthenticated', user: null })
            toast.error('Login failed. Please check your credentials.')
            throw error
          }
        },

        logout: async () => {
          try {
            await authApi.logout()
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
            // Clear any local storage if needed (though we use cookies)
          }
        },

        checkAuth: async () => {
          set({ status: 'loading' })
          try {
            const response = await authApi.getMe()
            const data = response.data
            set({
              user: data.user,
              sessions: data.sessions,
              organizations: data.organizations,
              activeOrgId: data.active_org_id || (data.organizations?.[0]?.id ?? null),
              status: 'authenticated',
            })
          } catch (error) {
            set({ status: 'unauthenticated', user: null })
            // Don't throw here, just set unauthenticated. 
            // Guards will handle redirection.
          }
        },
        
        setActiveOrg: (orgId) => {
            set({ activeOrgId: orgId })
        }
      }),
      {
        name: 'syrex-auth-storage',
        partialize: (state) => ({ 
            activeOrgId: state.activeOrgId,
            // We can resolve user from cookie/checkAuth, but caching activeOrg is nice.
            // Maybe don't persist user to ensure fresh data on reload?
            // Actually, for "offline" feel or instant load, persisting user is okay 
            // as long as we validate in background.
            // Let's persist basic user info for UI optimism.
            user: state.user,
            organizations: state.organizations
        }),
      }
    )
  )
)
