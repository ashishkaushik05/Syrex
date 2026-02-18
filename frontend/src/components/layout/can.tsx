import { ReactNode } from 'react'
import { usePermissions } from '@/hooks/use-permissions'

import { PermissionKey } from '@/api/types'

interface CanProps {
  I: PermissionKey
  a?: string // resource (optional context) -> not using fully yet, keeping for Casl-like syntax future proofing if needed
  children: ReactNode
  fallback?: ReactNode
}

export function Can({ I, children, fallback = null }: CanProps) {
  const { hasPermission } = usePermissions()

  if (hasPermission(I)) {
    return <>{children}</>
  }

  return <>{fallback}</>
}
