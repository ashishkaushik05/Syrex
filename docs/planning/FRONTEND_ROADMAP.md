# Syrex Frontend Phased Roadmap (Freeze-Aligned)

**Goal:** Production-grade SaaS dashboard
**Style:** YC execution roadmap
**Phases:** 14 phases (lean but complete) + Polish + Optional

---

## Phase 1 — Project Bootstrap (Foundation)
**Goal:** Create a rock-solid base so nothing needs rewriting later.
- [x] Initialize Vite + React + TS (Strict)
- [x] Configure Tailwind CSS + PostCSS
- [x] Install & Configure shadcn/ui
- [x] Scaffold Directory Structure (Feature-based)
- [x] Configure ESLint + Prettier
- [x] Configure Absolute Imports (`@/`)

## Phase 2 — Core App Infrastructure
**Goal:** Install global plumbing once.
- [x] Setup `lib/api.ts` (Axios instance with interceptors)
- [x] Setup `app/providers.tsx` (QueryClient, Theme, Toasts)
- [x] Implement Error Interceptor (Auto-logout on 401)
- [x] Implement Toast System

## Phase 3 — Authentication System
**Goal:** Get login + session bootstrapping working.
- [x] Build Login Page
- [x] Implement Cookie Session Handling
- [x] Implement `/auth/me` Bootstrap Hook
- [x] Create Zustand Auth Store
- [x] Create `AuthGuard` Component
- [x] Implement Auto-logout

## Phase 4 — Layout System
**Goal:** Build the skeleton once.
- [x] Build `DashboardLayout`
- [x] Implement Sidebar (Collapsible, Mobile-friendly)
- [x] Implement Header & User Dropdown
- [x] Implement Org Switcher
- [x] Implement Breadcrumbs

## Phase 5 — Permissions Layer (RBAC UI)
**Goal:** Prevent UI bugs early.
- [x] Create `<Can permission="x" />` Component
- [x] Create `usePermissions()` Hook
- [x] Implement Route-level Permission Guards
- [x] audit all protected routes

## Phase 6 — Shared UI System
**Goal:** Build reusable primitives before features.
- [x] Build `PageHeader` Component
- [x] Build `<DataTable />` Abstraction (TanStack Table)
- [x] Build Form Wrapper (React Hook Form + Zod)
- [x] Build Confirmation Dialogs
- [x] Build Empty States & Error States
- [x] Build Skeleton Loaders

## Phase 7 — Organization & User Management
**Admin-first module**
- [x] Org List & Hierarchy View
- [x] Org Create/Edit Forms
- [x] Users Table (with Role Management)
- [x] Assign Users to Orgs
- [x] Integrate `/iam/*` endpoints

## Phase 8 — Catalog + Inventory Foundation
**Core business backbone**
- [x] Product CRUD
- [x] Asset List (with Filters)
- [x] Asset Detail Page
- [x] Batch Asset Creation
- [x] Status Chips (Sold, In Stock, Scrapped)

## Phase 8.5 — Architecture Scale & Hardening (Intermission)
**Preparing for scale (Year 2 Refactors)**
- [x] Strict Query Keys System (Refactor)
- [x] Centralized Route Config & Splitting
- [x] Data Table URL State Sync (useDataTableParams)
- [x] Route-level Suspense & Prefetching
- [x] Sidebar Dynamic Generation

## Phase 9 — Outlets Module
**Important for real-world ops**
- [x] Outlet List
- [x] Outlet Create/Edit
- [x] Outlet Detail Page
- [x] Org-scoped Validation

## Phase 10 — Complaints System
**First real workflow UI**
- [x] Complaint List (Filters + Search)
- [x] Complaint Detail Page
- [x] Create Complaint Form (`customer` role focus)
- [x] Assign Engineer UI
- [x] State Transitions (Resolve, Reject, Close)

## Phase 11 — Warranty Workflow UI
**Killer feature: State machine visualization**
- [ ] Warranty List
- [ ] Warranty Detail with Timeline/Visualizer
- [ ] Test Report Editor
- [ ] State Transition Controls

## Phase 12 — Replacement Flow UX
**Critical Product Quality Phase**
- [ ] Replacement Execution Screen
- [ ] Asset Picker (In-stock filtering)
- [ ] Replacement Preview/Diff
- [ ] Confirmation Modal & Receipt
- [ ] Atomic Update Handling

## Phase 13 — Attachments System
- [ ] Upload Flow (Presign -> Upload -> Finalize)
- [ ] Image Previews
- [ ] File Gallery Component
- [ ] Drag & Drop Uploader

## Phase 14 — Reporting & Dashboard
**Executive Value**
- [ ] Dashboard Overview Cards
- [ ] KPI Charts (Recharts/Tremor)
- [ ] Failure Rate & Trend Reports
- [ ] CSV Export Actions

## Phase 15 — Polish & Production Hardening
- [ ] Full Skeleton Loading Pass
- [ ] Optimistic Updates
- [ ] Error Boundary Implementation
- [ ] Keyboard Navigation & Accessibility Audit
- [ ] Mobile Responsiveness QA
- [ ] Performance Audit

## Phase 16 — Power Features (Optional)
- [ ] Bulk Actions UX
- [ ] Advanced Filter Builder
- [ ] Command Palette (`cmd+k`)
- [ ] Global Search
