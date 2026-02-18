import { useAuth } from '@/hooks/use-auth'
import { Navigate, useLocation } from 'react-router-dom'
import { useEffect, useState } from 'react'

interface AuthGuardProps {
  children: React.ReactNode
}

import { AppLoader } from '@/components/layout/app-loader'

export function AuthGuard({ children }: AuthGuardProps) {
  const { status, checkAuth } = useAuth()
  const location = useLocation()
  const [isChecking, setIsChecking] = useState(false)

  useEffect(() => {
    if (status === 'idle' && !isChecking) {
      setIsChecking(true)
      checkAuth().finally(() => setIsChecking(false))
    }
  }, [status, checkAuth, isChecking])

  if (status === 'idle' || status === 'loading') {
    return <AppLoader />
  }

  if (status === 'unauthenticated') {
    return <Navigate to="/login" state={{ from: location }} replace />
  }

  return <>{children}</>
}
