import { useRouteError, isRouteErrorResponse } from "react-router-dom"
import { Button } from "@/components/ui/button"
import { AlertTriangle } from "lucide-react"
import { logger } from "@/lib/logger"

export function GlobalError() {
    const error = useRouteError()
    let errorMessage: string

    if (isRouteErrorResponse(error)) {
        // error is type `ErrorResponse`
        errorMessage = error.statusText || error.data?.message || "Unknown error"
    } else if (error instanceof Error) {
        errorMessage = error.message
    } else if (typeof error === 'string') {
        errorMessage = error
    } else {
        logger.error("Unknown global error caught", { error })
        errorMessage = "Unknown error"
    }

    return (
        <div className="flex h-screen w-full flex-col items-center justify-center gap-4 text-center">
            <div className="rounded-full bg-destructive/10 p-4">
                <AlertTriangle className="size-8 text-destructive" />
            </div>
            <h1 className="text-2xl font-bold tracking-tight">Something went wrong!</h1>
            <p className="max-w-[500px] text-muted-foreground">
                {errorMessage}
            </p>
            <div className="flex gap-2">
                <Button onClick={() => window.location.reload()}>
                    Try again
                </Button>
                <Button variant="outline" onClick={() => window.location.href = '/'}>
                    Go Home
                </Button>
            </div>
        </div>
    )
}
