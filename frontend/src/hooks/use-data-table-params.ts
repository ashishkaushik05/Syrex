import { useSearchParams } from 'react-router-dom'
import { useCallback, useMemo } from 'react'
import {
  PaginationState,
  SortingState,
  ColumnFiltersState,
  OnChangeFn,
} from '@tanstack/react-table'

export function useDataTableParams(
  config: {
    defaultPageSize?: number
    searchKey?: string
  } = {},
) {
  const [searchParams, setSearchParams] = useSearchParams()

  // Pagination
  const pageIndex = Number(searchParams.get('page') ?? 1) - 1
  const pageSize = Number(searchParams.get('limit') ?? (config.defaultPageSize || 10))

  // Sorting
  const sortParam = searchParams.get('sort')
  const sorting: SortingState = sortParam
    ? [
        {
          id: sortParam.split('.')[0],
          desc: sortParam.split('.')[1] === 'desc',
        },
      ]
    : []

  // Search (mapped to a column filter or generic q)
  const search = searchParams.get('q') || ''

  // We construct columnFilters based on search if searchKey is provided
  const columnFilters: ColumnFiltersState = useMemo(() => {
    if (config.searchKey && search) {
      return [{ id: config.searchKey, value: search }]
    }
    return []
  }, [search, config.searchKey])

  // Handlers
  const onPaginationChange: OnChangeFn<PaginationState> = useCallback(
    (updater) => {
      setSearchParams((prev) => {
        const next = typeof updater === 'function' ? updater({ pageIndex, pageSize }) : updater

        prev.set('page', String(next.pageIndex + 1))
        prev.set('limit', String(next.pageSize))
        return prev
      })
    },
    [pageIndex, pageSize, setSearchParams],
  )

  const onSortingChange: OnChangeFn<SortingState> = useCallback(
    (updater) => {
      setSearchParams((prev) => {
        const next = typeof updater === 'function' ? updater(sorting) : updater

        if (next.length === 0) {
          prev.delete('sort')
        } else {
          const { id, desc } = next[0]
          prev.set('sort', `${id}.${desc ? 'desc' : 'asc'}`)
        }
        return prev
      })
    },
    [sorting, setSearchParams],
  )

  const onColumnFiltersChange: OnChangeFn<ColumnFiltersState> = useCallback(
    (updater) => {
      // We handle only the searchKey filter specially for now to sync with 'q'
      // If more filters are needed, we need to map them to URL params
      setSearchParams((prev) => {
        const next = typeof updater === 'function' ? updater(columnFilters) : updater

        const searchFilter = next.find((f) => f.id === config.searchKey)
        if (searchFilter && searchFilter.value) {
          prev.set('q', String(searchFilter.value))
        } else {
          prev.delete('q')
        }

        // Allow resetting page on filter change
        prev.set('page', '1')

        return prev
      })
    },
    [columnFilters, config.searchKey, setSearchParams],
  )

  return {
    pagination: { pageIndex, pageSize },
    sorting,
    columnFilters,
    onPaginationChange,
    onSortingChange,
    onColumnFiltersChange,
    // Helper for API
    apiParams: {
      offset: pageIndex * pageSize,
      limit: pageSize,
      search,
    },
  }
}
