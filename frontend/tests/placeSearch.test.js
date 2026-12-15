import { test } from 'node:test'
import assert from 'node:assert/strict'
import { normalizePlaces, searchPlaces } from '../src/placeSearch.js'

test('turns Photon results into readable, bounded points using longitude then latitude', () => {
  const places = normalizePlaces({ features: [
    { geometry: { type: 'Point', coordinates: [-4.89, 39.95] }, properties: { name: 'Talavera de la Reina', city: 'Talavera de la Reina', county: 'Toledo', country: 'España', countrycode: 'ES', type: 'city' } },
    { geometry: { type: 'Point', coordinates: [500, 39] }, properties: { name: 'Fuera de rango' } },
    { geometry: { type: 'Polygon', coordinates: [] }, properties: { name: 'Sin punto' } }
  ] })
  assert.deepEqual(places, [{ latitude: 39.95, longitude: -4.89, label: 'Talavera de la Reina, Toledo, España', locationLabel: 'Talavera de la Reina, Toledo', countryCode: 'ES', type: 'city' }])
})

test('sends only the requested query without credentials and handles provider throttling', async () => {
  let requested
  const fetcher = async (url, options) => { requested = { url, options }; return { ok: true, json: async () => ({ features: [] }) } }
  assert.deepEqual(await searchPlaces('Calle Mayor, Toledo', { endpoint: 'https://example.org/api/', fetcher }), [])
  assert.equal(requested.url.searchParams.get('q'), 'Calle Mayor, Toledo')
  assert.equal(requested.options.credentials, 'omit')
  assert.equal(requested.options.referrerPolicy, 'no-referrer')
  await assert.rejects(searchPlaces('Toledo', { endpoint: 'https://example.org/api/', fetcher: async () => ({ status: 429, ok: false }) }), /demasiadas consultas/)
  await assert.rejects(searchPlaces('Toledo', { endpoint: 'http://example.org/api/', fetcher }), /HTTPS/)
})
