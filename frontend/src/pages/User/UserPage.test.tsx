// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from '@testing-library/react'
import { MemoryRouter } from 'react-router'
import { afterEach, expect, test, vi } from 'vitest'
import { App } from '../../App'

const ada = {
  username: 'ada',
  displayName: 'Ada Lovelace',
  goals: [{ idName: 'books', displayName: 'Read more', unit: 'pages' }],
}

function respond(status: number, body: unknown) {
  return new Response(JSON.stringify(body), { status })
}

function renderAda() {
  render(
    <MemoryRouter initialEntries={['/users/ada']}>
      <App />
    </MemoryRouter>,
  )
}

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
})

test('recovers from a retryable error and shows the profile', async () => {
  const fetchMock = vi
    .fn()
    .mockResolvedValueOnce(respond(500, { error: 'Database is busy', retryable: true }))
    .mockResolvedValueOnce(respond(200, { response: ada }))
  vi.stubGlobal('fetch', fetchMock)
  renderAda()

  expect(screen.getByText('Loading…')).toBeTruthy()
  await screen.findByText('Database is busy')
  fireEvent.click(screen.getByRole('button', { name: 'Try again' }))

  await screen.findByRole('heading', { name: 'Ada Lovelace' })
  expect(screen.getByText('Read more')).toBeTruthy()
  expect(fetchMock).toHaveBeenLastCalledWith('/api/users/ada', expect.anything())
})

test('tells when the user does not exist', async () => {
  const body = { error: 'User not found', retryable: false }
  vi.stubGlobal('fetch', vi.fn().mockResolvedValue(respond(404, body)))
  renderAda()

  await screen.findByRole('heading', { name: 'User not found' })
  expect(screen.queryByRole('button')).toBeNull()
})
