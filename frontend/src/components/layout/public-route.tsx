import { useEffect } from 'react'
import { useNavigate } from 'react-router-dom'
import { useAuth } from '@/hooks/use-auth'

interface PublicRouteProps {
    children: React.ReactNode
}

export function PublicRoute({ children }: PublicRouteProps) {
    const navigate = useNavigate()
    const { status, checkAuth } = useAuth()

    useEffect(() => {
        if (status === 'idle') {
            checkAuth()
        }
    }, [status, checkAuth])

    useEffect(() => {
        if (status === 'authenticated') {
            navigate('/', { replace: true })
        }
    }, [status, navigate])

    if (status === 'loading') {
        return (
            <div className="flex h-screen w-full items-center justify-center bg-background">
                <div className="text-muted-foreground animate-pulse">Checking session...</div>
            </div>
        )
    }

    return <>{children}</>
}
