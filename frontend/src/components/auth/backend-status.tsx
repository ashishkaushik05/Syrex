import { useState, useEffect } from 'react'
import { Badge } from '@/components/ui/badge'
import { Wifi, WifiOff, Loader2 } from 'lucide-react'
import { api } from '@/lib/api'

export function BackendStatus() {
  const [status, setStatus] = useState<'checking' | 'connected' | 'error'>('checking')
  const [latency, setLatency] = useState<number | null>(null)

  const checkConnection = async () => {
    setStatus('checking')
    const start = Date.now()
    try {
      // Attempt to hit a health endpoint or a simple public endpoint
      // Assuming /health exists or generic root of api
      await api.get('/health').catch(() => {
        // Fallback if /health doesn't exist, try just root or ignore 404 as "connected" if reachable
        // For now, let's assume if it fails it might be 404 which means reachable,
        // but typically axios throws Network Error if unreachable.
        return api.get('/')
      })
      setLatency(Date.now() - start)
      setStatus('connected')
    } catch (error: any) {
      console.error('Backend connection check failed', error)
      // Axios 'ERR_NETWORK' or similar
      setStatus('error')
      setLatency(null)
    }
  }

  useEffect(() => {
    checkConnection()
    const interval = setInterval(checkConnection, 30000) // Check every 30s
    return () => clearInterval(interval)
  }, [])

  if (status === 'checking') {
    return (
      <Badge variant="outline" className="flex gap-1 items-center text-muted-foreground">
        <Loader2 className="h-3 w-3 animate-spin" />
        Connecting...
      </Badge>
    )
  }

  if (status === 'error') {
    return (
      <Badge
        variant="destructive"
        className="flex gap-1 items-center cursor-pointer"
        onClick={checkConnection}
      >
        <WifiOff className="h-3 w-3" />
        Offline
      </Badge>
    )
  }

  return (
    <Badge
      variant="secondary"
      className="flex gap-1 items-center text-green-600 bg-green-50 hover:bg-green-100 border-green-200 cursor-pointer"
      onClick={checkConnection}
    >
      <Wifi className="h-3 w-3" />
      Connected ({latency}ms)
    </Badge>
  )
}
