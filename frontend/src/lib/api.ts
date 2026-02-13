import axios from 'axios'
import { toast } from 'sonner'

// Create Axios instance
export const api = axios.create({
  baseURL: import.meta.env.VITE_API_URL || 'http://localhost:8000/api/v1',
  withCredentials: true, // Send cookies with requests
  headers: {
    'Content-Type': 'application/json',
  },
})

// Request Interceptor
api.interceptors.request.use(
  (config) => {
    // If we have a token in local storage (for hybrid apps), we could attach it here.
    // For now, we rely on cookies.
    return config
  },
  (error) => {
    return Promise.reject(error)
  },
)

// Response Interceptor
api.interceptors.response.use(
  (response) => {
    return response
  },
  async (error) => {
    const originalRequest = error.config

    // Handle 401 Unauthorized (Session Expired)
    if (error.response?.status === 401 && !originalRequest._retry) {
      originalRequest._retry = true

      // Redirect to login if not already there
      if (window.location.pathname !== '/login') {
        toast.error('Session expired. Please login again.')
        // We might want to clear any client-side auth state here
        window.location.href = '/login'
      }
    }

    // Handle 500 Server Errors
    if (error.response?.status >= 500) {
      toast.error('Server error. Please try again later.')
    }

    return Promise.reject(error)
  },
)
