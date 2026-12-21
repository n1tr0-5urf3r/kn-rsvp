import { useState } from 'react'
import { Check, Copy, KeyRound, Plus, Trash2, TriangleAlert } from 'lucide-react'
import {
  useApiTokens,
  useCreateApiTokenMutation,
  useDeleteApiTokenMutation,
  useMe,
} from '../api/queries'
import type { ApiToken } from '../api/client'
import { Button } from '../components/Button'
import { Card, Skeleton } from '../components/Card'
import { Modal } from '../components/Modal'
import { FieldLabel, Select, TextInput } from '../components/Select'
import { formatDateTime } from '../lib/format'
import { useToast } from '../lib/toast'
import { useNow } from '../lib/useNow'

const EXPIRY_OPTIONS = [
  { label: '30 days', days: 30 },
  { label: '90 days', days: 90 },
  { label: '1 year', days: 365 },
  { label: 'Never', days: null },
] as const

const DEFAULT_EXPIRY = '90'

function CopyButton({ text, label }: { text: string; label: string }) {
  const { toast } = useToast()
  const [copied, setCopied] = useState(false)
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(text)
      setCopied(true)
      toast('Copied to clipboard.', 'success')
      window.setTimeout(() => setCopied(false), 2000)
    } catch {
      toast('Copying failed. Select the text and copy it manually.', 'error')
    }
  }
  return (
    <Button
      type="button"
      variant="secondary"
      className="min-h-10 shrink-0 px-3 text-xs"
      onClick={copy}
      aria-label={label}
    >
      {copied ? (
        <Check className="size-4" aria-hidden="true" />
      ) : (
        <Copy className="size-4" aria-hidden="true" />
      )}
      {copied ? 'Copied' : 'Copy'}
    </Button>
  )
}

function CreateTokenModal({ onClose }: { onClose: () => void }) {
  const create = useCreateApiTokenMutation()
  const [name, setName] = useState('')
  const [expiry, setExpiry] = useState<string>(DEFAULT_EXPIRY)
  const [error, setError] = useState<string | null>(null)
  const [secret, setSecret] = useState<string | null>(null)

  const submit = async (event: React.FormEvent) => {
    event.preventDefault()
    setError(null)
    try {
      const created = await create.mutateAsync({
        name,
        expires_in_days: expiry === 'never' ? null : Number(expiry),
      })
      setSecret(created.secret)
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Creating the token failed.')
    }
  }

  if (secret) {
    return (
      <Modal title="Token created" onClose={onClose}>
        <div className="space-y-4">
          <div className="flex gap-3 rounded-2xl bg-sun/25 px-4 py-3 text-sm font-bold dark:bg-sun/10">
            <TriangleAlert className="mt-0.5 size-5 shrink-0" aria-hidden="true" />
            <p>
              Copy this token now. It is shown only once; RSVP stores just a
              fingerprint of it.
            </p>
          </div>
          <div className="flex items-center gap-2">
            <code
              data-testid="api-token-secret"
              className="min-w-0 flex-1 break-all rounded-2xl border-2 border-berry-100 bg-white px-3 py-2 font-mono text-xs dark:border-white/10 dark:bg-berry-950"
            >
              {secret}
            </code>
            <CopyButton text={secret} label="Copy token" />
          </div>
          <div className="flex justify-end">
            <Button type="button" onClick={onClose}>
              Done
            </Button>
          </div>
        </div>
      </Modal>
    )
  }

  return (
    <Modal title="New API token" onClose={onClose}>
      <form onSubmit={submit} className="space-y-4">
        <FieldLabel label="Name">
          <TextInput
            value={name}
            onChange={(event) => setName(event.target.value)}
            placeholder="e.g. eval pipeline"
            maxLength={100}
            required
            autoFocus
          />
        </FieldLabel>
        <FieldLabel label="Expires after">
          <Select value={expiry} onChange={(event) => setExpiry(event.target.value)}>
            {EXPIRY_OPTIONS.map((option) => (
              <option key={option.label} value={option.days ?? 'never'}>
                {option.label}
              </option>
            ))}
          </Select>
        </FieldLabel>
        <p className="text-xs font-bold text-berry-700/70 dark:text-rose-100/70">
          The token acts as you on bookings and inventory reads, never with
          admin rights, and cannot manage tokens.
        </p>
        {error ? (
          <p role="alert" className="text-sm font-bold text-primary dark:text-blush">
            {error}
          </p>
        ) : null}
        <div className="flex justify-end gap-2">
          <Button type="button" variant="ghost" onClick={onClose}>
            Cancel
          </Button>
          <Button type="submit" disabled={create.isPending}>
            Create token
          </Button>
        </div>
      </form>
    </Modal>
  )
}

function expiryLabel(token: ApiToken, now: number) {
  if (token.expires_at === null) {
    return 'never'
  }
  const text = formatDateTime(token.expires_at)
  return token.expires_at <= now ? `expired ${text}` : text
}

function TokenList() {
  const { data, isLoading } = useApiTokens()
  const remove = useDeleteApiTokenMutation()
  const { toast } = useToast()
  const tokens = data?.tokens ?? []
  const now = Math.floor(useNow().getTime() / 1000)

  const revoke = async (token: ApiToken) => {
    if (
      !window.confirm(
        `Revoke "${token.name}"? Scripts using it will stop working immediately.`,
      )
    ) {
      return
    }
    try {
      await remove.mutateAsync(token.id)
      toast('Token revoked.', 'success')
    } catch (err) {
      toast(err instanceof Error ? err.message : 'Revoking failed.', 'error')
    }
  }

  if (isLoading) {
    return <Skeleton className="h-24" />
  }
  if (tokens.length === 0) {
    return (
      <p className="font-bold text-berry-700/70 dark:text-rose-100/70">
        No API tokens yet.
      </p>
    )
  }
  return (
    <div className="overflow-x-auto">
      <table className="w-full min-w-[40rem] border-separate border-spacing-y-1 text-left text-sm">
        <thead>
          <tr className="text-xs font-black uppercase tracking-wide text-berry-700/70 dark:text-rose-100/70">
            <th className="px-3 py-1">Name</th>
            <th className="px-3 py-1">Token</th>
            <th className="px-3 py-1">Created</th>
            <th className="px-3 py-1">Expires</th>
            <th className="px-3 py-1">Last used</th>
            <th className="px-3 py-1">
              <span className="sr-only">Actions</span>
            </th>
          </tr>
        </thead>
        <tbody>
          {tokens.map((token) => {
            const expired = token.expires_at !== null && token.expires_at <= now
            return (
              <tr key={token.id} className="bg-primary/5 font-bold dark:bg-white/5">
                <td className="rounded-l-2xl px-3 py-2">{token.name}</td>
                <td className="px-3 py-2 font-mono text-xs">{token.prefix}…</td>
                <td className="px-3 py-2">{formatDateTime(token.created_at)}</td>
                <td
                  className={
                    expired ? 'px-3 py-2 text-primary dark:text-blush' : 'px-3 py-2'
                  }
                >
                  {expiryLabel(token, now)}
                </td>
                <td className="px-3 py-2">
                  {token.last_used_at === null
                    ? 'never'
                    : formatDateTime(token.last_used_at)}
                </td>
                <td className="rounded-r-2xl px-3 py-2 text-right">
                  <Button
                    variant="ghost"
                    className="min-h-9 px-3 text-xs"
                    onClick={() => revoke(token)}
                    disabled={remove.isPending}
                    aria-label={`Revoke ${token.name}`}
                  >
                    <Trash2 className="size-4" aria-hidden="true" />
                    Revoke
                  </Button>
                </td>
              </tr>
            )
          })}
        </tbody>
      </table>
    </div>
  )
}

function Quickstart() {
  const base = window.location.origin
  const snippet = `export RSVP=${base}/api/v1
export H="Authorization: Bearer $RSVP_TOKEN"
start=$(( $(date +%s) / 3600 * 3600 ))   # bookings start on a full hour
end=$(( start + 2 * 3600 ))

# Which switches / servers are free right now?
curl -sH "$H" "$RSVP/availability?from=$start&to=$end"

# Reserve one by name (409 if someone else got it first)
curl -sH "$H" -H 'Content-Type: application/json' -X POST "$RSVP/bookings" \\
  -d "{\\"resource\\":\\"tofino-1\\",\\"start_ts\\":$start,\\"end_ts\\":$end,\\"comment\\":\\"eval\\"}"

# My bookings, and releasing one when the eval is done
curl -sH "$H" "$RSVP/bookings?mine=true&from=$start"
curl -sH "$H" -X DELETE "$RSVP/bookings/<booking-id>"`

  return (
    <Card className="space-y-3">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <h2 className="font-display text-lg font-black">Quickstart</h2>
        <CopyButton text={snippet} label="Copy quickstart" />
      </div>
      <p className="text-sm font-bold text-berry-700/70 dark:text-rose-100/70">
        Send the token as <code>Authorization: Bearer …</code>. Timestamps are
        unix seconds. The full API is documented in the{' '}
        <a
          href="/swagger-ui/"
          target="_blank"
          rel="noreferrer"
          className="text-primary underline dark:text-blush"
        >
          Swagger UI
        </a>
        ; use its <em>Authorize</em> button to try requests with a token.
      </p>
      <pre className="overflow-x-auto rounded-2xl bg-berry-950 p-4 font-mono text-xs leading-relaxed text-rose-50">
        {snippet}
      </pre>
    </Card>
  )
}

export function AccountPage() {
  const { data } = useMe()
  const [creating, setCreating] = useState(false)
  const user = data?.user

  return (
    <div className="space-y-6">
      <div>
        <h1 className="font-display text-2xl font-black">Account</h1>
        {user ? (
          <p className="text-sm font-bold text-berry-700/70 dark:text-rose-100/70">
            {user.display_name} ({user.username})
            {user.email ? ` · ${user.email}` : ''}
          </p>
        ) : null}
      </div>

      <Card className="space-y-4">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <h2 className="flex items-center gap-2 font-display text-lg font-black">
            <KeyRound className="size-5" aria-hidden="true" />
            API tokens
          </h2>
          <Button onClick={() => setCreating(true)}>
            <Plus className="size-4" aria-hidden="true" />
            New token
          </Button>
        </div>
        <p className="text-sm font-bold text-berry-700/70 dark:text-rose-100/70">
          Tokens let scripts and eval pipelines check availability and book
          resources on your behalf.
        </p>
        <TokenList />
      </Card>

      <Quickstart />

      {creating ? <CreateTokenModal onClose={() => setCreating(false)} /> : null}
    </div>
  )
}
