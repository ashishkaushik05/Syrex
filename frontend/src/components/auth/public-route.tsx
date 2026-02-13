import { useAuth } from "@/hooks/use-auth"
import { Navigate } from "react-router-dom"

interface PublicRouteProps {
    children: React.ReactNode
}

export function PublicRoute({ children }: PublicRouteProps) {
    const { status } = useAuth()

    if (status === 'authenticated') {
        return <Navigate to="/" replace />
    }

    return <>{children}</>
}
