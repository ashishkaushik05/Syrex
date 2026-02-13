import { useAuthStore } from '@/features/auth/store'


export function useAuth() {
  const store = useAuthStore()
  
  // Optional: Auto-check auth on mount if status is idle?
  // Usually better handled by a top-level provider or guard.
  
  return {
    user: store.user,
    isAuthenticated: store.status === 'authenticated',
    isLoading: store.status === 'loading',
    login: store.login,
    logout: store.logout,
    checkAuth: store.checkAuth,
    organizations: store.organizations,
    activeOrgId: store.activeOrgId,
    setActiveOrg: store.setActiveOrg,
    status: store.status
  }
}
