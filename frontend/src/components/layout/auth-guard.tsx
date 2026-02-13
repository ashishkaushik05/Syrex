import { useEffect } from 'react'
import { useNavigate, useLocation } from 'react-router-dom'
import { useAuth } from '@/hooks/use-auth'

interface AuthGuardProps {
    children: React.ReactNode
}

export function AuthGuard({ children }: AuthGuardProps) {
    const navigate = useNavigate()
    const location = useLocation()
    const { status, checkAuth } = useAuth()

    useEffect(() => {
        if (status === 'idle') {
            checkAuth()
        }
    }, [status, checkAuth])

    useEffect(() => {
        if (status === 'unauthenticated') {
            navigate('/login', { state: { from: location }, replace: true })
        }
    }, [status, navigate, location])

    if (status === 'idle' || status === 'loading') {
        return (
            <div className="flex h-screen w-full items-center justify-center bg-background">
                <div className="text-muted-foreground animate-pulse">Loading Syrex...</div>
            </div>
        )
    }

    if (status === 'authenticated') {
        return <>{children}</>
    }

    return null
}
