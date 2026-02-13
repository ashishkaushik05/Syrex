import { ReactNode } from "react"
import { usePermissions } from "@/hooks/use-permissions"
import { Navigate } from "react-router-dom"

interface PermissionGuardProps {
    children: ReactNode
    permissions?: string[]
    roles?: string[]
    requireAll?: boolean
    fallback?: ReactNode
}

export function PermissionGuard({
    children,
    permissions = [],
    roles = [],
    requireAll = false,
    fallback
}: PermissionGuardProps) {
    const { hasPermission, hasRole, isLoading } = usePermissions()

    if (isLoading) {
        // Or return a spinner
        return null
    }

    const hasRequiredPermissions = permissions.length === 0 || (
        requireAll
            ? permissions.every(hasPermission)
            : permissions.some(hasPermission)
    )

    const hasRequiredRoles = roles.length === 0 || (
        requireAll
            ? roles.every(hasRole)
            : roles.some(hasRole)
    )

    if (hasRequiredPermissions && hasRequiredRoles) {
        return <>{children}</>
    }

    if (fallback) {
        return <>{fallback}</>
    }

    return <Navigate to="/forbidden" replace />
}
