import { computed, type ComputedRef } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import type { DataTableSortEvent } from 'primevue/datatable'
import { OrderByDirection } from '@/services/api-schema'

type SortQuery<SortColumn> = {
  sortColumn: ComputedRef<SortColumn>
  sortDirection: ComputedRef<OrderByDirection>
  sortField: ComputedRef<Exclude<SortColumn, null> | undefined>
  sortOrder: ComputedRef<1 | -1>
  onSort: (event: DataTableSortEvent) => void
}

// sort state of a table, stored in the url query so that a copied link keeps the sorting.
// `prefix` keeps the query keys of several tables shown on the same page apart.
// a null `defaultColumn` leaves the rows in the order they were received until a header is clicked
export function useSortQuery<SortColumn extends string>(
  columns: readonly SortColumn[],
  defaultColumn: SortColumn,
  defaultDirection: OrderByDirection,
  prefix?: string,
): SortQuery<SortColumn>
export function useSortQuery<SortColumn extends string>(
  columns: readonly SortColumn[],
  defaultColumn: null,
  defaultDirection: OrderByDirection,
  prefix?: string,
): SortQuery<SortColumn | null>
export function useSortQuery<SortColumn extends string>(
  columns: readonly SortColumn[],
  defaultColumn: SortColumn | null,
  defaultDirection: OrderByDirection,
  prefix = '',
): SortQuery<SortColumn | null> {
  const route = useRoute()
  const router = useRouter()
  const columnKey = `${prefix}order_by_column`
  const directionKey = `${prefix}order_by_direction`

  const sortColumn = computed(() => columns.find((column) => column === route.query[columnKey]) ?? defaultColumn)
  const sortDirection = computed<OrderByDirection>(
    () => Object.values(OrderByDirection).find((direction) => direction === route.query[directionKey]) ?? defaultDirection,
  )
  // values expected by the DataTable's sortField and sortOrder props
  const sortField = computed(() => sortColumn.value ?? undefined)
  const sortOrder = computed(() => (sortDirection.value === OrderByDirection.Asc ? 1 : -1))

  const onSort = (event: DataTableSortEvent) => {
    const column = columns.find((column) => column === event.sortField)
    if (!column) return
    // an unprefixed table owns the `page` query key, its results start over from the first page when the sorting changes
    const { page: _page, ...queryWithoutPage } = route.query
    const query = prefix ? route.query : queryWithoutPage
    router.push({
      query: { ...query, [columnKey]: column, [directionKey]: event.sortOrder === 1 ? OrderByDirection.Asc : OrderByDirection.Desc },
    })
  }

  return { sortColumn, sortDirection, sortField, sortOrder, onSort }
}
