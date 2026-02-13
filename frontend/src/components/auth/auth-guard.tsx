import { useAuth } from "@/hooks/use-auth"
import { Navigate, useLocation } from "react-router-dom"

interface AuthGuardProps {
    children: React.ReactNode
}

export function AuthGuard({ children }: AuthGuardProps) {
    const { status } = useAuth()
    const location = useLocation()

    // Wait for auth verification to complete
    // Assuming 'idle' or 'loading' status might exist, but based on store it seemed simpler.
    // If user is null but status is authenticated, it's an inconsistency, but let's rely on user object or status.
    // Checking previous store code (from memory/context):
    // status: 'idle' | 'authenticated' | 'unauthenticated'

    if (status === 'idle') {
        return null // Or a loading spinner
    }

    if (status === 'unauthenticated') {
        return <Navigate to="/login" state={{ from: location }} replace />
    }

    return <>{children}</>
}
