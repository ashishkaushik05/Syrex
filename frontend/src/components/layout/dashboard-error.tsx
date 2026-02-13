import { useRouteError, isRouteErrorResponse } from "react-router-dom"
import { Button } from "@/components/ui/button"
import { AlertCircle } from "lucide-react"
import { logger } from "@/lib/logger"
import { Card, CardContent, CardFooter, CardHeader, CardTitle } from "@/components/ui/card"

export function DashboardError() {
    const error = useRouteError()
    let errorMessage: string

    if (isRouteErrorResponse(error)) {
        errorMessage = error.statusText || error.data?.message || "Unknown error"
    } else if (error instanceof Error) {
        errorMessage = error.message
    } else if (typeof error === 'string') {
        errorMessage = error
    } else {
        logger.error("Unknown dashboard error caught", { error })
        errorMessage = "Unknown error"
    }

    return (
        <div className="flex h-full w-full items-center justify-center p-4">
            <Card className="w-full max-w-md border-destructive/50">
                <CardHeader>
                    <div className="flex items-center gap-2 text-destructive">
                        <AlertCircle className="size-5" />
                        <CardTitle>Dashboard Error</CardTitle>
                    </div>
                </CardHeader>
                <CardContent>
                    <p className="text-sm text-muted-foreground">
                        {errorMessage}
                    </p>
                </CardContent>
                <CardFooter className="flex justify-end gap-2">
                    <Button variant="ghost" onClick={() => window.location.reload()}>
                        Reload
                    </Button>
                    <Button variant="default" onClick={() => window.history.back()}>
                        Go Back
                    </Button>
                </CardFooter>
            </Card>
        </div>
    )
}
