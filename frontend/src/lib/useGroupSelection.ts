import { useState } from 'react'

export function useGroupSelection() {
  const [selectedKeys, setSelectedKeys] = useState<ReadonlySet<string>>(new Set())
  const [hoveredKey, setHoveredKey] = useState<string | null>(null)

  function selectOnly(key: string | null) {
    setHoveredKey(null)
    setSelectedKeys(new Set(key === null ? [] : [key]))
  }

  function toggle(key: string, additive: boolean) {
    setHoveredKey(null)
    setSelectedKeys((current) => {
      if (!additive) {
        return new Set(current.size === 1 && current.has(key) ? [] : [key])
      }
      const next = new Set(current)
      if (next.has(key)) {
        next.delete(key)
      } else {
        next.add(key)
      }
      return next
    })
  }

  const activeKeys = hoveredKey === null
    ? selectedKeys
    : new Set(selectedKeys).add(hoveredKey)
  return { selectedKeys, activeKeys, setHoveredKey, toggle, selectOnly }
}

export type GroupSelection = ReturnType<typeof useGroupSelection>
