/**
 * Programmable-switch models. The API still calls every programmable switch a
 * "tofino" (table, routes and field names predate other chips); `chip` tells
 * an Intel Tofino 1/2 apart from the X2 in the Edgecore EXP800-16O.
 */
import type { SwitchChip, TofinoVersion } from '../api/types'

export type SwitchModelFields = {
  chip: SwitchChip
  version: TofinoVersion | null
}

/** One value per selectable model, as used by model pickers and filters. */
export type SwitchModelKey = 'tofino1' | 'tofino2' | 'x2'

export const SWITCH_MODEL_OPTIONS: {
  key: SwitchModelKey
  label: string
  model: SwitchModelFields
}[] = [
  { key: 'tofino1', label: 'Tofino 1', model: { chip: 'tofino', version: 1 } },
  { key: 'tofino2', label: 'Tofino 2', model: { chip: 'tofino', version: 2 } },
  { key: 'x2', label: 'X2 · Edgecore EXP800-16O', model: { chip: 'x2', version: null } },
]

/** Front-panel geometry of the X2 switch: 16 OSFP cages at 800G. */
export const X2_PORT_COUNT = 16
/** Name a new X2 starts with until the lab settles on a real one. */
export const X2_PLACEHOLDER_NAME = 'x2-unnamed'

export function switchModelKey(model: SwitchModelFields): SwitchModelKey {
  if (model.chip === 'x2') {
    return 'x2'
  }
  return model.version === 2 ? 'tofino2' : 'tofino1'
}

export function switchModelFromKey(key: SwitchModelKey): SwitchModelFields {
  return SWITCH_MODEL_OPTIONS.find((option) => option.key === key)!.model
}

/** Short chip label for badges: "Tofino 1", "Tofino 2", "X2". */
export function switchModelLabel(model: SwitchModelFields): string {
  return model.chip === 'x2' ? 'X2' : `Tofino ${model.version ?? '?'}`
}

/** Switch hardware for a model, when the chip pins it down. */
export function switchHardwareLabel(model: SwitchModelFields): string | null {
  return model.chip === 'x2' ? 'Edgecore EXP800-16O' : null
}

/** Device ports seeded without SDK numbering are stored as -1. */
export function formatDevPort(devPort: number): string {
  return devPort < 0 ? '—' : String(devPort)
}
