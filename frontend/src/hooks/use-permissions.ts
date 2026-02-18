import { useAuth } from './use-auth'
import { useMemo } from 'react'
import { PermissionKey } from '@/api/types'

export function usePermissions() {
  const { user, activeOrgId, organizations } = useAuth()

  const activeOrg = useMemo(() => {
    return organizations.find((org) => org.id === activeOrgId)
  }, [organizations, activeOrgId])

  const permissions = (activeOrg?.permissions as PermissionKey[]) || []
  const roles = activeOrg?.roles || []

  const hasPermission = (permission: PermissionKey) => {
    return permissions.includes(permission)
  }

  const hasRole = (targetRole: string) => {
    return roles.includes(targetRole)
  }

  return {
    permissions,
    roles,
    hasPermission,
    hasRole,
    isLoading: !user, // or use auth status
  }
}
