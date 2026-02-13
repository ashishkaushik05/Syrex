import { Button } from "@/components/ui/button"
import { ShieldAlert } from "lucide-react"
import { useNavigate } from "react-router-dom"

export default function ForbiddenPage() {
    const navigate = useNavigate()

    return (
        <div className="flex h-screen w-full flex-col items-center justify-center gap-4 text-center">
            <div className="rounded-full bg-destructive/10 p-4">
                <ShieldAlert className="size-12 text-destructive" />
            </div>
            <h1 className="text-2xl font-bold tracking-tight">Access Denied</h1>
            <p className="max-w-[500px] text-muted-foreground">
                You don't have permission to access this resource. If you believe this is an error, please contact your administrator.
            </p>
            <div className="flex gap-2">
                <Button variant="outline" onClick={() => navigate(-1)}>
                    Go Back
                </Button>
                <Button onClick={() => navigate('/')}>
                    Go Home
                </Button>
            </div>
        </div>
    )
}
