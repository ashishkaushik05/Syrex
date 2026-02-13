# Syrex Frontend Architecture Specification

## 1. Overview
The Syrex frontend is a Single Page Application (SPA) designed to serve two primary user groups:
1.  **Administrators**: Managing organizations, users, roles, and system configuration.
2.  **Field Operators**: Managing complaints, warranties, and assets on the ground.

## 2. Technology Stack

### Core Framework
-   **Build Tool**: [Vite](https://vitejs.dev/) (React + TypeScript template)
-   **UI Library**: [React 18+](https://react.dev/)
-   **Language**: [TypeScript 5+](https://www.typescriptlang.org/) (Strict Mode enabled)

### Styling & Design System
-   **CSS Framework**: [Tailwind CSS v3](https://tailwindcss.com/)
-   **Component Primitives**: [Radix UI](https://www.radix-ui.com/)
-   **Component Library**: [shadcn/ui](https://ui.shadcn.com/) (Copy-paste components for maximum control)
-   **Icons**: [Lucide React](https://lucide.dev/)

### State Management
-   **Client State**: [Zustand](https://github.com/pmndrs/zustand) (Simple, unopinionated global state)
    -   Used for: User session, UI themes, Sidebar toggles, Toast notifications.
-   **Server State**: [TanStack Query (React Query) v5](https://tanstack.com/query/latest)
    -   Used for: API data fetching, caching, synchronization, and optimistic updates.

### Routing
-   **Router**: [React Router v6](https://reactrouter.com/en/main)
    -   Data Routers (`createBrowserRouter`) for loader/action support.

### Forms & Validation
-   **Form Management**: [React Hook Form](https://react-hook-form.com/)
-   **Schema Validation**: [Zod](https://zod.dev/)

### HTTP Client
-   **Client**: [Axios](https://axios-http.com/)
    -    configured with interceptors for Auth (Bearer token injection) and error handling (401 auto-logout).

## 3. Directory Structure

The project follows a **Feature-Based Architecture** to ensure scalability and maintainability.

```
src/
├── app/                    # Global app configuration
├── assets/                 # Static assets (images, fonts)
├── components/             # Shared UI components
│   ├── ui/                 # Shadcn UI primitives
│   ├── shared/             # Custom shared components
│   │   ├── DataTable/      # <DataTable /> abstraction (TanStack Table)
│   │   └── PageHeader/     # Standard page headers
├── design/                 # Design System Tokens
│   ├── colors.ts           # Semantic color palette
│   ├── typography.ts       # Font families and sizes
│   └── spacing.ts          # Spacing constants
├── features/               # Feature modules
...
```

## 4. Key Design Patterns

### 4.1. Authentication & Protected Routes
-   **AuthGuard Component**: Wraps protected routes. Checks for a valid session/token in the Zustand store. If missing, redirects to `/login`.
-   **Permissions**: RBAC is enforced in the UI. Components checked against `user.permissions` (e.g., `<Can permission="org:manage">`).

### 4.2. Data Fetching
-   Custom hooks wrap React Query `useQuery` and `useMutation`.
-   **Keys**: Standardized query keys (e.g., `['complaints', 'list', { filter }]`).

### 4.3. Table Strategy (Data Tables)
-   **Library**: [TanStack Table v8](https://tanstack.com/table/v8) (Headless).
-   **Abstraction**: A shared `<DataTable />` component that handles:
    -   Pagination (Server-side via API metadata).
    -   Sorting (Server-side).
    -   Filtering (Debounced inputs).
    -   Selection (Row checkboxes).
-   **Usage**: Feature modules pass column definitions and data hooks to `<DataTable />`.

### 4.4. Form Handling
-   All forms use `react-hook-form` controlled by `zod` schemas.
-   Re-usable `Form` components from Shadcn to ensure accessible, consistent error handling.

### 4.4. Error Handling
-   **Global**: Axios interceptor catches 500s and network errors, displaying a generic Toast.
-   **Form**: Field-level validation errors displayed inline.
-   **Boundary**: `ErrorBoundary` components isolate crashes to specific route segments.

## 5. UI/UX Standards

-   **Theme**: Dark/Light mode support (defaulting to system preference).
-   **Responsiveness**: Mobile-first design for all field-operator views (Complaints, Warranties). Desktop-optimized for Admin views (Tables, Charts).
-   **Accessibility**: All components must be keyboard navigable and screen-reader friendly (Radix UI guarantees this).
-   **Feedback**: Immediate visual feedback for all actions (Loading spinners, Success toasts, Error alerts).

## 6. Development Workflow

1.  **Linting**: ESLint + Prettier for code style enforcement.
2.  **Types**: Strict TypeScript usage. No `any` unless absolutely necessary.
3.  **Commits**: Conventional Commits (feat, fix, chore, docs).
