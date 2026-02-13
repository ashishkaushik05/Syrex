import { useAuth } from './use-auth'
import { useMemo } from 'react'

export function usePermissions() {
  const { user, activeOrgId, organizations } = useAuth()

  const activeOrg = useMemo(() => {
    return organizations.find((org) => org.id === activeOrgId)
  }, [organizations, activeOrgId])

  const permissions = activeOrg?.permissions || []
  const role = activeOrg?.role || null

  const hasPermission = (permission: string) => {
    return permissions.includes(permission)
  }

  const hasRole = (targetRole: string) => {
    return role === targetRole
  }

  return {
    permissions,
    role,
    hasPermission,
    hasRole,
    isLoading: !user, // or use auth status
  }
}
