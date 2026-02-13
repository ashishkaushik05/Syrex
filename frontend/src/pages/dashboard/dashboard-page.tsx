import { useAuth } from '@/hooks/use-auth'
import { Button } from '@/components/ui/button'

export default function DashboardPage() {
    const { logout, user } = useAuth()

    return (
        <div className="flex h-screen w-full flex-col items-center justify-center bg-background text-foreground">
            <h1 className="text-4xl font-bold">Syrex Dashboard</h1>
            <p className="ml-4 text-muted-foreground">
                Welcome back, {user?.name || 'User'}!
            </p>
            <p className="text-sm text-muted-foreground mt-2">
                You are authenticated.
            </p>

            <Button
                variant="destructive"
                onClick={() => logout()}
                className="mt-4"
            >
                Logout
            </Button>
        </div>
    )
}
