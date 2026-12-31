import { afterEach, expect, test, vi } from 'vitest'
import { apiGet } from './client'

function mockResponse(body: string, status = 200) {
  vi.stubGlobal('fetch', vi.fn().mockResolvedValue(new Response(body, { status })))
}

afterEach(() => vi.unstubAllGlobals())

test('unwraps the response envelope', async () => {
  mockResponse('{"response": {"unit": "pages"}}')
  await expect(apiGet('/users/ada/books')).resolves.toEqual({ unit: 'pages' })
  expect(fetch).toHaveBeenCalledWith('/api/users/ada/books', expect.anything())
})

test('maps a JSON error', async () => {
  mockResponse('{"error": "User not found", "retryable": false}', 404)
  await expect(apiGet('/')).rejects.toMatchObject({
    name: 'ApiError',
    message: 'User not found',
    status: 404,
    retryable: false,
  })
})

test('maps a plain text error', async () => {
  mockResponse('Invalid URL', 400)
  await expect(apiGet('/')).rejects.toMatchObject({
    name: 'ApiError',
    message: 'Invalid URL',
    status: 400,
    retryable: false,
  })
})

test('rejects a success without the envelope', async () => {
  mockResponse('<!doctype html>')
  await expect(apiGet('/')).rejects.toMatchObject({ name: 'ApiError', status: 200 })
})

test('maps a network failure to a retryable error', async () => {
  vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('Failed to fetch')))
  await expect(apiGet('/')).rejects.toMatchObject({
    name: 'ApiError',
    status: null,
    retryable: true,
  })
})
