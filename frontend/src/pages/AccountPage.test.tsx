import { afterEach, describe, expect, it, vi } from 'vitest'
import { render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { MemoryRouter } from 'react-router-dom'
import type { ApiToken } from '../api/types'
import { ToastProvider } from '../lib/toast'
import { AccountPage } from './AccountPage'

const existing: ApiToken = {
  id: 'token-1',
  name: 'nightly evals',
  prefix: 'rsvp_AbCd12',
  created_at: 1_750_000_000,
  expires_at: null,
  last_used_at: null,
}

function jsonResponse(body: unknown, status = 200) {
  return Promise.resolve({
    ok: status < 400,
    status,
    text: () => Promise.resolve(JSON.stringify(body)),
    json: () => Promise.resolve(body),
  } as Response)
}

function mockApi() {
  const tokens: ApiToken[] = [existing]
  const fetchMock = vi
    .spyOn(globalThis, 'fetch')
    .mockImplementation((input, init) => {
      const url = String(input)
      const method = init?.method ?? 'GET'
      if (url.endsWith('/api/v1/tokens') && method === 'POST') {
        const created: ApiToken = {
          ...existing,
          id: 'token-2',
          name: 'ci',
          prefix: 'rsvp_Secret',
          expires_at: 1_760_000_000,
        }
        tokens.push(created)
        return jsonResponse(
          { token: created, secret: 'rsvp_SecretValue123' },
          201,
        )
      }
      if (url.endsWith('/api/v1/tokens')) {
        return jsonResponse({ tokens: [...tokens] })
      }
      return jsonResponse({
        user: {
          id: 'user-1',
          username: 'alice',
          display_name: 'Alice',
          email: null,
          is_admin: false,
        },
      })
    })
  return fetchMock
}

function renderPage() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  render(
    <QueryClientProvider client={queryClient}>
      <ToastProvider>
        <MemoryRouter>
          <AccountPage />
        </MemoryRouter>
      </ToastProvider>
    </QueryClientProvider>,
  )
}

afterEach(() => {
  vi.restoreAllMocks()
})

describe('AccountPage', () => {
  it('lists tokens without secrets and reveals a new secret once', async () => {
    const fetchMock = mockApi()
    const user = userEvent.setup()
    renderPage()

    expect(await screen.findByText('nightly evals')).toBeInTheDocument()
    expect(screen.getByText('rsvp_AbCd12…')).toBeInTheDocument()

    await user.click(screen.getByRole('button', { name: 'New token' }))
    const dialog = screen.getByRole('dialog', { name: 'New API token' })
    await user.type(within(dialog).getByRole('textbox'), 'ci')
    await user.selectOptions(within(dialog).getByRole('combobox'), '30')
    await user.click(within(dialog).getByRole('button', { name: 'Create token' }))

    expect(await screen.findByTestId('api-token-secret')).toHaveTextContent(
      'rsvp_SecretValue123',
    )
    const post = fetchMock.mock.calls.find(
      ([, init]) => init?.method === 'POST',
    )
    expect(JSON.parse(String(post?.[1]?.body))).toEqual({
      name: 'ci',
      expires_in_days: 30,
    })

    await user.click(screen.getByRole('button', { name: 'Done' }))
    expect(screen.queryByTestId('api-token-secret')).not.toBeInTheDocument()
    expect(screen.queryByText('rsvp_SecretValue123')).not.toBeInTheDocument()
    expect(await screen.findByText('ci')).toBeInTheDocument()
  })
})
