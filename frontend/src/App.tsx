import { Suspense } from 'react'
import { RouterProvider } from 'react-router-dom'
import { router } from './app/router'
import { AppLoader } from './components/layout/app-loader'

function App() {
  return (
    <Suspense fallback={<AppLoader />}>
      <RouterProvider router={router} />
    </Suspense>
  )
}

export default App
