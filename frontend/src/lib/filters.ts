/** Upcoming resource bookings shown on the overview page. */
import type { BookingView } from '../api/types'
import {
  switchModelKey,
  switchModelLabel,
  type SwitchModelKey,
} from './switchModel'

export type ReservationRow = {
  kind: 'tofino' | 'server'
  key: string
  deviceName: string
  detail: string
  userId: string
  userName: string
  /** Switch model of a switch booking; null for servers. */
  switchModel: SwitchModelKey | null
  startTs: number
  endTs: number
  /** Booking comment shown in the extra info column. */
  info: string
  searchText: string
}

export function buildReservationRows(
  bookings: BookingView[],
): ReservationRow[] {
  return bookings.map((booking) => {
    const model =
      booking.resource_type === 'tofino'
        ? {
            chip: booking.tofino_chip ?? 'tofino',
            version: booking.tofino_version,
          }
        : null
    return {
    kind: booking.resource_type,
    key: `booking-${booking.id}`,
    deviceName: booking.resource_name,
    detail: model ? switchModelLabel(model) : 'Bare-metal server',
    userId: booking.user_id,
    userName: booking.user_display_name,
    switchModel: model ? switchModelKey(model) : null,
    startTs: booking.start_ts,
    endTs: booking.end_ts,
    info: booking.comment ?? '',
    searchText: [
      booking.resource_name,
      booking.user_display_name,
      booking.comment,
    ]
      .filter(Boolean)
      .join(' ')
      .toLowerCase(),
    }
  })
}

export type ReservationFilters = {
  deviceType: 'all' | 'tofino' | 'server'
  switchModel: SwitchModelKey | 'all'
  userId: string | 'all'
  query: string
}

export const defaultReservationFilters: ReservationFilters = {
  deviceType: 'all',
  switchModel: 'all',
  userId: 'all',
  query: '',
}

export function filterReservations(
  rows: ReservationRow[],
  filters: ReservationFilters,
): ReservationRow[] {
  const query = filters.query.trim().toLowerCase()
  return rows.filter((row) => {
    if (filters.deviceType !== 'all' && row.kind !== filters.deviceType) {
      return false
    }
    if (filters.switchModel !== 'all' && row.switchModel !== filters.switchModel) {
      return false
    }
    if (filters.userId !== 'all' && row.userId !== filters.userId) {
      return false
    }
    if (query && !row.searchText.includes(query)) {
      return false
    }
    return true
  })
}
