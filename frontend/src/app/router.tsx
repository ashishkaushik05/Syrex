import { createBrowserRouter } from 'react-router-dom'


export const router = createBrowserRouter([
    {
        path: '/',
        element: (
            <div className="flex h-screen w-full items-center justify-center bg-background text-foreground">
                <h1 className="text-4xl font-bold">Syrex Frontend</h1>
                <p className="ml-4 text-muted-foreground">Core Infrastructure Ready</p>
            </div>
        ),
    },
    {
        path: '/login',
        element: <div>Login Placeholder</div>,
    },
])
