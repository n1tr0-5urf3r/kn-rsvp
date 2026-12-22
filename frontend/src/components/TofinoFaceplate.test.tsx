import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { describe, expect, it, vi } from 'vitest'
import type { TofinoPort } from '../api/types'
import { TofinoFaceplate } from './TofinoFaceplate'

function port(
  fpPort: string,
  overrides: Partial<TofinoPort> = {},
): TofinoPort {
  return {
    id: `port-${fpPort}`,
    tofino_id: 'carrie',
    tofino_name: 'Carrie',
    fp_port: fpPort,
    dev_port: 132,
    pipe: '2/4',
    speed_gbps: 100,
    cable_label: '',
    peer_port_id: null,
    peer_port_tofino_id: null,
    peer_nic_id: null,
    peer_nic_server_id: null,
    peer_text: '',
    peer_label: '',
    comment: '',
    sort_order: 0,
    updated_by_display_name: null,
    updated_at: 0,
    ...overrides,
  }
}

describe('TofinoFaceplate', () => {
  it('maps documented ports to cages with connection details', () => {
    const { container } = render(
      <TofinoFaceplate
        tofinoName="Carrie"
        ports={[
          port('1/0', {
            peer_port_id: 'donnie-2',
            peer_port_tofino_id: 'donnie',
            peer_label: 'Donnie 2/0',
            cable_label: 'A22',
            comment: 'Fabric uplink',
          }),
          port('2/0', { comment: 'Fabric uplink' }),
          port('3/0', { comment: 'Packet generator' }),
        ]}
      />,
    )

    const first = screen.getByRole('button', {
      name: 'Carrie port 1/0: connected to Donnie 2/0',
    })
    const sameComment = screen.getByRole('button', {
      name: 'Carrie port 2/0: not connected',
    })
    const otherComment = screen.getByRole('button', {
      name: 'Carrie port 3/0: not connected',
    })
    expect(first).toHaveStyle({
      borderColor: '#c2284a',
      backgroundColor: '#c2284a33',
    })
    expect(first.style.borderColor).toBe(sameComment.style.borderColor)
    expect(first.style.borderColor).not.toBe(otherComment.style.borderColor)
    expect(first).toHaveAttribute('data-comment-group', 'Fabric uplink')
    expect(screen.getByText('Donnie 2/0')).toBeInTheDocument()
    expect(screen.getByText('A22')).toBeInTheDocument()
    expect(screen.getAllByText('Peer')).not.toHaveLength(0)
    expect(screen.getAllByText('Usage')).not.toHaveLength(0)
    expect(
      document.querySelector('[data-comment-legend="Fabric uplink"]'),
    ).toBeInTheDocument()
    expect(screen.getByTitle('Port 32/0 is not documented')).toBeInTheDocument()

    const cage = (number: number) =>
      container.querySelector<HTMLElement>(`[data-cage-number="${number}"]`)
    expect(cage(1)).toHaveStyle({ gridColumn: '1', gridRow: '1' })
    expect(cage(2)).toHaveStyle({ gridColumn: '1', gridRow: '2' })
    expect(cage(3)).toHaveStyle({ gridColumn: '2', gridRow: '1' })
    expect(cage(4)).toHaveStyle({ gridColumn: '2', gridRow: '2' })
  })

  it('combines comments on a standalone panel and narrows them with a plain click', async () => {
    const user = userEvent.setup()
    render(
      <TofinoFaceplate
        tofinoName="Carrie"
        ports={[
          port('1/0', { comment: 'Fabric' }),
          port('2/0'),
          port('3/0', { comment: 'Storage' }),
        ]}
      />,
    )
    const fabric = screen.getByRole('button', { name: 'Comment group: Fabric' })
    const unlabelled = screen.getByRole('button', { name: 'Comment group: Unlabelled' })
    const cage = (number: number) =>
      screen.getByRole('button', { name: `Carrie port ${number}/0: not connected` })

    await user.click(fabric)
    await user.keyboard('{Shift>}')
    await user.click(unlabelled)
    await user.keyboard('{/Shift}')
    await user.unhover(unlabelled)
    expect(cage(1)).toHaveAttribute('data-comment-highlighted', 'true')
    expect(cage(2)).toHaveAttribute('data-comment-highlighted', 'true')
    expect(cage(3)).toHaveAttribute('data-comment-highlighted', 'false')

    await user.click(fabric)
    expect(cage(1)).toHaveAttribute('data-comment-highlighted', 'true')
    expect(cage(2)).toHaveAttribute('data-comment-highlighted', 'false')
    expect(unlabelled).toHaveAttribute('aria-pressed', 'false')
  })

  it('supports filtered highlighting and admin click-to-edit', async () => {
    const user = userEvent.setup()
    const onPortClick = vi.fn()
    const first = port('1/0')
    const second = port('2/0')
    render(
      <TofinoFaceplate
        tofinoName="Carrie"
        ports={[first, second]}
        visiblePortIds={new Set([first.id])}
        onPortClick={onPortClick}
      />,
    )

    const dimmed = screen.getByRole('button', {
      name: /Carrie port 2\/0: not connected/,
    })
    expect(dimmed).toHaveClass('opacity-25')
    await user.click(dimmed)
    expect(onPortClick).toHaveBeenCalledWith(second)
  })

  it('renders the X2 as 16 OSFP cages with breakout lanes', () => {
    const x2Port = (fpPort: string, overrides: Partial<TofinoPort> = {}) =>
      port(fpPort, {
        tofino_id: 'x2',
        tofino_name: 'x2-unnamed',
        dev_port: -1,
        pipe: '',
        speed_gbps: 800,
        ...overrides,
      })
    const { container } = render(
      <TofinoFaceplate
        tofinoName="x2-unnamed"
        chip="x2"
        ports={[
          x2Port('1/0', { peer_label: 'Pennywise 65.0' }),
          x2Port('2/0'),
          x2Port('9/0'),
          x2Port('9/1', { speed_gbps: 400 }),
          x2Port('17/0'),
        ]}
      />,
    )

    const cages = container.querySelectorAll('[data-cage-number]')
    expect(cages).toHaveLength(16)
    expect(screen.getByTitle('Port 16/0 is not documented')).toBeInTheDocument()
    expect(screen.queryByTitle('Port 17/0 is not documented')).toBeNull()

    // Two banks of 2 × 4 cages, odd ports on top.
    const cage = (number: number) =>
      container.querySelector<HTMLElement>(`[data-cage-number="${number}"]`)
    expect(cage(1)).toHaveStyle({ gridColumn: '1', gridRow: '1' })
    expect(cage(2)).toHaveStyle({ gridColumn: '1', gridRow: '2' })
    expect(cage(7)).toHaveStyle({ gridColumn: '4', gridRow: '1' })
    expect(cage(9)).toHaveStyle({ gridColumn: '1', gridRow: '1' })

    expect(
      screen.getByRole('button', {
        name: 'x2-unnamed port 1/0: connected to Pennywise 65.0',
      }),
    ).toBeInTheDocument()
    expect(screen.getAllByText('800G')).not.toHaveLength(0)
    // Undocumented dev ports read as a dash rather than -1.
    expect(screen.queryByText('-1')).toBeNull()
    expect(
      cage(9)?.querySelector('[data-breakout-lanes]'),
    ).toHaveAttribute('data-breakout-lanes', '2')
    // 9/1 (a breakout lane) and 17/0 (no such cage) stay in the table.
    expect(
      screen.getByText(/2 non-standard or breakout lanes remain available/),
    ).toBeInTheDocument()
  })
})
