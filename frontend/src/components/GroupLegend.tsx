import { cn } from '../lib/cn'
import { sortedUsageKeys, usageName } from '../lib/usageColors'
import type { GroupSelection } from '../lib/useGroupSelection'

export function CommentLegend({
  comments,
  colors,
  selection,
}: {
  comments: string[]
  colors: ReadonlyMap<string, string>
  selection: GroupSelection
}) {
  return (
    <GroupLegend
      kind="Comment"
      groups={sortedUsageKeys(comments).map((key) => ({
        key,
        label: usageName(key),
        color: colors.get(key),
      }))}
      selection={selection}
    />
  )
}

export function GroupLegend({
  kind,
  groups,
  selection,
}: {
  kind: 'Comment' | 'VLAN'
  groups: { key: string; label: string; color: string | undefined }[]
  selection: GroupSelection
}) {
  if (groups.length === 0) {
    return null
  }

  const { activeKeys, selectedKeys, setHoveredKey, toggle } = selection
  return (
    <div className="flex max-w-3xl select-none flex-wrap items-center justify-end gap-x-4 gap-y-1 text-xs font-black">
      <span className="opacity-60">{kind}</span>
      {groups.map(({ key, label, color }) => {
        const isActive = activeKeys.has(key)
        return (
          <button
            key={key}
            type="button"
            className={cn(
              'inline-flex items-center gap-1.5 rounded-full border-2 border-transparent px-2.5 py-1 transition',
              isActive && 'bg-white text-berry-950 shadow-soft ring-2 ring-white/60',
              activeKeys.size > 0 && !isActive && 'opacity-35 grayscale',
              !isActive && 'hover:bg-white/10',
            )}
            style={{ borderColor: isActive ? color : undefined }}
            data-comment-legend={kind === 'Comment' ? key : undefined}
            aria-label={kind === 'Comment' ? `Comment group: ${label}` : `VLAN filter: ${label}`}
            aria-pressed={selectedKeys.has(key)}
            onMouseEnter={() => setHoveredKey(key)}
            onMouseLeave={() => setHoveredKey(null)}
            onFocus={() => setHoveredKey(key)}
            onBlur={() => setHoveredKey(null)}
            onClick={(event) => toggle(key, event.shiftKey)}
          >
            <span
              className="size-2.5 rounded-full"
              style={{ backgroundColor: color }}
            />
            {label}
          </button>
        )
      })}
      {groups.length > 1 && (
        <span className="font-bold opacity-70">Shift-click to add or remove groups</span>
      )}
    </div>
  )
}
