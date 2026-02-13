import { useRouteError, isRouteErrorResponse, Link } from "react-router-dom"
import { Button } from "@/components/ui/button"
import { AlertTriangle } from "lucide-react"
import { logger } from "@/lib/logger"

export function AuthError() {
    const error = useRouteError()
    let errorMessage: string

    if (isRouteErrorResponse(error)) {
        errorMessage = error.statusText || error.data?.message || "Unknown error"
    } else if (error instanceof Error) {
        errorMessage = error.message
    } else if (typeof error === 'string') {
        errorMessage = error
    } else {
        logger.error("Unknown auth error caught", { error })
        errorMessage = "Unknown error"
    }

    return (
        <div className="flex min-h-screen flex-col items-center justify-center bg-muted/50 p-4">
            <div className="flex w-full max-w-sm flex-col items-center gap-6 rounded-lg border bg-background p-6 shadow-sm">
                <div className="flex flex-col items-center gap-2 text-center">
                    <div className="rounded-full bg-destructive/10 p-3">
                        <AlertTriangle className="size-6 text-destructive" />
                    </div>
                    <h1 className="text-xl font-bold">Authentication Error</h1>
                    <p className="text-sm text-muted-foreground">
                        {errorMessage}
                    </p>
                </div>
                <Button asChild className="w-full">
                    <Link to="/login">Back to Login</Link>
                </Button>
            </div>
        </div>
    )
}
