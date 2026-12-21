import { describe, expect, it } from 'vitest'
import {
  formatDevPort,
  SWITCH_MODEL_OPTIONS,
  switchHardwareLabel,
  switchModelFromKey,
  switchModelKey,
  switchModelLabel,
} from './switchModel'

describe('switch models', () => {
  it('labels Tofinos by generation and the X2 by chip', () => {
    expect(switchModelLabel({ chip: 'tofino', version: 1 })).toBe('Tofino 1')
    expect(switchModelLabel({ chip: 'tofino', version: 2 })).toBe('Tofino 2')
    expect(switchModelLabel({ chip: 'x2', version: null })).toBe('X2')
    expect(switchHardwareLabel({ chip: 'x2', version: null })).toBe(
      'Edgecore EXP800-16O',
    )
    expect(switchHardwareLabel({ chip: 'tofino', version: 2 })).toBeNull()
  })

  it('round-trips every selectable model through its key', () => {
    for (const option of SWITCH_MODEL_OPTIONS) {
      expect(switchModelKey(switchModelFromKey(option.key))).toBe(option.key)
    }
  })

  it('shows undocumented dev ports as a dash', () => {
    expect(formatDevPort(-1)).toBe('—')
    expect(formatDevPort(0)).toBe('0')
    expect(formatDevPort(132)).toBe('132')
  })
})
