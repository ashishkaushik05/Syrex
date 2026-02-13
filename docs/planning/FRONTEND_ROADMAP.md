# Syrex Frontend Phased Roadmap (Freeze-Aligned)

**Goal:** Production-grade SaaS dashboard
**Style:** YC execution roadmap
**Phases:** 14 phases (lean but complete) + Polish + Optional

---

## Phase 1 — Project Bootstrap (Foundation)
**Goal:** Create a rock-solid base so nothing needs rewriting later.
- [ ] Initialize Vite + React + TS (Strict)
- [ ] Configure Tailwind CSS + PostCSS
- [ ] Install & Configure shadcn/ui
- [ ] Scaffold Directory Structure (Feature-based)
- [ ] Configure ESLint + Prettier
- [ ] Configure Absolute Imports (`@/`)

## Phase 2 — Core App Infrastructure
**Goal:** Install global plumbing once.
- [ ] Setup `lib/api.ts` (Axios instance with interceptors)
- [ ] Setup `app/providers.tsx` (QueryClient, Theme, Toasts)
- [ ] Implement Error Interceptor (Auto-logout on 401)
- [ ] Implement Toast System

## Phase 3 — Authentication System
**Goal:** Get login + session bootstrapping working.
- [ ] Build Login Page
- [ ] Implement Cookie Session Handling
- [ ] Implement `/auth/me` Bootstrap Hook
- [ ] Create Zustand Auth Store
- [ ] Create `AuthGuard` Component
- [ ] Implement Auto-logout

## Phase 4 — Layout System
**Goal:** Build the skeleton once.
- [ ] Build `DashboardLayout`
- [ ] Implement Sidebar (Collapsible, Mobile-friendly)
- [ ] Implement Header & User Dropdown
- [ ] Implement Org Switcher
- [ ] Implement Breadcrumbs

## Phase 5 — Permissions Layer (RBAC UI)
**Goal:** Prevent UI bugs early.
- [ ] Create `<Can permission="x" />` Component
- [ ] Create `usePermissions()` Hook
- [ ] Implement Route-level Permission Guards
- [ ] audit all protected routes

## Phase 6 — Shared UI System
**Goal:** Build reusable primitives before features.
- [ ] Build `PageHeader` Component
- [ ] Build `<DataTable />` Abstraction (TanStack Table)
- [ ] Build Form Wrapper (React Hook Form + Zod)
- [ ] Build Confirmation Dialogs
- [ ] Build Empty States & Error States
- [ ] Build Skeleton Loaders

## Phase 7 — Organization & User Management
**Admin-first module**
- [ ] Org List & Hierarchy View
- [ ] Org Create/Edit Forms
- [ ] Users Table (with Role Management)
- [ ] Assign Users to Orgs
- [ ] Integrate `/iam/*` endpoints

## Phase 8 — Catalog + Inventory Foundation
**Core business backbone**
- [ ] Product CRUD
- [ ] Asset List (with Filters)
- [ ] Asset Detail Page
- [ ] Batch Asset Creation
- [ ] Status Chips (Sold, In Stock, Scrapped)

## Phase 9 — Outlets Module
**Important for real-world ops**
- [ ] Outlet List
- [ ] Outlet Create/Edit
- [ ] Outlet Detail Page
- [ ] Org-scoped Validation

## Phase 10 — Complaints System
**First real workflow UI**
- [ ] Complaint List (Filters + Search)
- [ ] Complaint Detail Page
- [ ] Create Complaint Form (`customer` role focus)
- [ ] Assign Engineer UI
- [ ] State Transitions (Resolve, Reject, Close)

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
