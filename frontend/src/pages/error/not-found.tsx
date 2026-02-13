import { Button } from "@/components/ui/button"
import { FileQuestion } from "lucide-react"
import { useNavigate } from "react-router-dom"

export default function NotFoundPage() {
    const navigate = useNavigate()

    return (
        <div className="flex h-screen w-full flex-col items-center justify-center gap-4 text-center">
            <div className="rounded-full bg-muted p-4">
                <FileQuestion className="size-12 text-muted-foreground" />
            </div>
            <h1 className="text-2xl font-bold tracking-tight">Page Not Found</h1>
            <p className="max-w-[500px] text-muted-foreground">
                The page you are looking for doesn't exist or has been moved.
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
